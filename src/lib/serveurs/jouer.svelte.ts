// 🕹 SV4 : jouer au jeu d'un serveur d'après sa RECETTE (contrat 1.56 ; forme Palworld : Steam installe, Steam lance).
// L'état du jeu sur ce PC (Steam absent, pas installé, en téléchargement, mise à jour, prêt, déjà ouvert) est gardé
// ici, par clé de serveur, et relu par la carte (à chaque relevé de la liste, au retour sur la fenêtre, toutes les 5 s
// pendant que Steam installe). Le numéro Steam ne quitte jamais le cœur : l'interface ne passe que la clé du serveur.
// Le mot de passe vient de la liste EN MÉMOIRE et n'est montré que dans la fenêtre « Comment rejoindre » : jamais passé
// à une commande, jamais écrit.
import { api, estErreurCoeur } from '$lib/api';
import { confirmer, informer, rejoindre, toast } from '$lib/dialogues/fenetres.svelte';
import { motifDuRefus } from '$lib/dialogues/messages';
import { messageInstallationCanape } from '$lib/boutiques/jeu-boutique';
import { jouer, lancementImpossible } from '$lib/ludotheque/jeu.svelte';
import { rechargerJeuxDuPc } from '$lib/ludotheque/telechargements.svelte';
import { aideSteam, avecMajuscule, confirmationInstallation, copier, fenetreRejoindre, type EtatJeu, type Serveur } from './serveurs';

/** L'état du jeu de chaque serveur sur ce PC, par clé (et le profil qui l'a lu). */
export const etatsJeu = $state<Record<string, { profil: string; etat: EtatJeu }>>({});

/** Un geste du bloc est en cours (installer, préparer, lancer), par clé : garde contre le double appui. */
export const gestesJeu = $state<Record<string, true>>({});

/** L'état lu pour ce serveur et ce profil, sinon `null` (jamais l'état lu pour un autre profil). */
export function etatJeu(cle: string, profil: string | null): EtatJeu | null {
  const e = etatsJeu[cle];
  return e && profil && e.profil === profil ? e.etat : null;
}

/** Relit l'état du jeu de ce serveur (lecture seule). Un échec n'efface rien de ce qui était lu, sauf un refus du cœur
 * (le serveur n'a plus de jeu préparable, un autre profil est ouvert) : l'état part, le bloc aussi. */
export async function relireEtatJeu(profil: string, cle: string): Promise<void> {
  // Plusieurs relectures peuvent se croiser (relevé, retour sur la fenêtre, fin d'un geste) : seule la DERNIÈRE
  // demandée compte (une réponse plus ancienne n'écrase jamais une plus récente).
  const n = (numeros[cle] ?? 0) + 1;
  numeros[cle] = n;
  try {
    const etat = await api.serveurEtatJeu(profil, cle);
    if (numeros[cle] === n) etatsJeu[cle] = { profil, etat };
  } catch (e) {
    if (numeros[cle] === n && estErreurCoeur(e) && (e.sorte === 'refus' || e.sorte === 'perimee')) delete etatsJeu[cle];
  }
}

/** Le numéro de la dernière relecture demandée, par clé (pas un état affiché). */
const numeros: Record<string, number> = {};

/** « Comment faire » quand Steam manque : une explication, rien ne se télécharge (✅ Seb 30/11). */
export async function expliquerSteam(jeu: string): Promise<void> {
  const a = aideSteam(jeu);
  await informer(a.titre, a.message);
}

/** « ⬇ Installer » : la confirmation maison, puis Steam s'ouvre sur l'installation (il dit la taille et demande de
 * confirmer). Rend vrai si Steam a été ouvert. */
export async function installerJeu(profil: string, s: Pick<Serveur, 'cle' | 'jeu_nom' | 'jouer'>, canape: boolean): Promise<boolean> {
  const j = s.jouer;
  if (!j || gestesJeu[s.cle]) return false;
  const jeu = j.jeu || s.jeu_nom;
  // La boutique vient de la recette (« steam », la seule de SV4), jamais écrite en dur.
  const c = confirmationInstallation(jeu, canape, messageInstallationCanape(j.boutique));
  gestesJeu[s.cle] = true;
  try {
    if (!(await confirmer(c.titre, { message: c.message, libelleValider: c.libelleValider }))) return false;
    await api.serveurInstallerJeu(profil, s.cle);
    toast(canape ? messageInstallationCanape(j.boutique) : `Steam s’ouvre : confirme l’installation de ${jeu} dans sa fenêtre.`, 'neutre');
    return true;
  } catch (e) {
    // Le profil a changé entre-temps : rien à dire (la liste se relit pour le nouveau profil).
    if (!(estErreurCoeur(e) && e.sorte === 'perimee')) toast(`⚠ ${avecMajuscule(motifDuRefus(e))}`, 'alerte');
    return false;
  } finally {
    delete gestesJeu[s.cle];
    void relireEtatJeu(profil, s.cle);
  }
}

/** « ▶ Reprendre la partie » (attente des boutiques, 30/11) : le jeu est déjà ouvert mais Frogtend ne le suit pas — le
 * même chemin que « ▶ Jouer », SANS la fenêtre « Comment rejoindre » (la personne est déjà dans le jeu) : le cœur
 * accepte le jeu ouvert (`reprise`), puis `jouer` le rattrape (suivi, session Firehouse, menu en jeu). */
export async function reprendreAuServeur(profil: string, s: Pick<Serveur, 'cle' | 'jouer'>): Promise<'parti' | 'annule' | 'refus'> {
  if (!s.jouer || gestesJeu[s.cle] || lancementImpossible()) return 'annule';
  gestesJeu[s.cle] = true;
  try {
    const id = await api.serveurPreparerPartie(profil, s.cle, true);
    await rechargerJeuxDuPc();
    await jouer(id);
    return 'parti';
  } catch (e) {
    if (estErreurCoeur(e) && e.sorte === 'perimee') return 'annule';
    toast(`⚠ ${avecMajuscule(motifDuRefus(e))}`, 'alerte');
    return 'refus';
  } finally {
    delete gestesJeu[s.cle];
    void relireEtatJeu(profil, s.cle);
  }
}

/** « ▶ Jouer » : la fenêtre « Comment rejoindre » d'abord (au canapé, le jeu cachera la carte), puis le jeu est préparé
 * par le cœur (Steam relu sur ce PC) et lancé par le chemin NORMAL d'un jeu Steam (`jouer` : suivi, session Firehouse,
 * menu en jeu, temps de jeu). Rend `parti` (le lancement est confié à `jouer`, qui dit lui-même un échec), `annule`
 * (rien n'est fait) ou `refus` (le cœur a refusé : le serveur ou le jeu a changé, la liste est à relire). */
export async function jouerAuServeur(
  profil: string,
  s: Pick<Serveur, 'cle' | 'nom' | 'statut' | 'mot_de_passe' | 'jeu_nom' | 'jouer'>,
  canape: boolean,
  miseAJour: boolean,
): Promise<'parti' | 'annule' | 'refus'> {
  const j = s.jouer;
  if (!j || gestesJeu[s.cle] || lancementImpossible()) return 'annule';
  const f = fenetreRejoindre(s, j, { canape, miseAJour });
  gestesJeu[s.cle] = true;
  try {
    const oui = await rejoindre(f.titre, {
      message: f.message,
      etapes: f.etapes,
      libelleValider: f.libelleValider,
      // Au canapé, rien à copier (pas de souris) : l'adresse se lit en grand.
      copier: canape
        ? undefined
        : {
            libelle: '📋 Copier l’adresse',
            action: () => void copier(j.adresse).then((ok) => toast(ok ? '✅ Copié' : '⚠ Copie impossible : sélectionne l’adresse et copie-la à la main.', ok ? 'ok' : 'alerte')),
          },
    });
    // Pendant la fenêtre : une partie a pu partir ailleurs.
    if (!oui || lancementImpossible()) return 'annule';
    const id = await api.serveurPreparerPartie(profil, s.cle);
    await rechargerJeuxDuPc();
    await jouer(id);
    return 'parti';
  } catch (e) {
    // Le profil a changé entre-temps : rien à dire (la liste se relit pour le nouveau profil).
    if (estErreurCoeur(e) && e.sorte === 'perimee') return 'annule';
    toast(`⚠ ${avecMajuscule(motifDuRefus(e))}`, 'alerte');
    return 'refus';
  } finally {
    delete gestesJeu[s.cle];
    void relireEtatJeu(profil, s.cle);
  }
}
