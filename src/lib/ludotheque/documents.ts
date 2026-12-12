// Les documents d'un jeu (contrat 1.7) : ce qui se montre sur la fiche et dans le menu en jeu, et comment on le dit.
import { api, estErreurCoeur, taille, type Annexe, type DocumentAnnexe, type DocumentJeu } from '$lib/api';
import { attente, choisir, informer, type OptionChoix } from '$lib/dialogues/fenetres.svelte';
import { avecSuiviDocument } from './documentsProgres.svelte';

/** Un document ouvert : le livret (ses pages), ou une musique ou une vidéo. */
export type DocumentOuvert = { doc: number; livret: true; pages: number } | { doc: number; livret: false; video: boolean };

/** Ouvre un document (téléchargé d'abord s'il n'est pas sur le PC : sa taille est sur le bouton, le clic vaut accord). */
export async function ouvrirDocument(jeu: number, d: DocumentJeu): Promise<DocumentOuvert> {
  return avecSuiviDocument(jeu, d.id, async () => {
    if (d.type === 'livret') return { doc: d.id, livret: true, pages: await api.ouvrirLivret(jeu, d.id) };
    await api.preparerDocument(jeu, d.id);
    return { doc: d.id, livret: false, video: d.type !== 'musique' };
  });
}

/** Ce que dit le bouton pendant l'ouverture : « ⏳ 35 % (12 Mo sur 34 Mo) », ou « ⏳ chargement… » sans chiffres. */
export function texteChargement(p: { recus: number; total: number | null } | null): string {
  if (!p) return '⏳ chargement…';
  if (p.total && p.total > 0) return `⏳ ${Math.min(100, Math.floor((p.recus / p.total) * 100))} % (${taille(p.recus)} sur ${taille(p.total)})`;
  return `⏳ ${taille(p.recus)} reçus`;
}

/** Une durée lisible par tout le monde : « 2 min 32 », « 45 s ». */
export function duree(secondes: number): string {
  const s = Math.round(secondes);
  if (s < 60) return `${s} s`;
  const m = Math.floor(s / 60);
  const r = s % 60;
  return r ? `${m} min ${String(r).padStart(2, '0')}` : `${m} min`;
}

/** Les documents montrés : livret, musique, vidéo, dans cet ordre (la vidéo de thème est pour Taodbox, plus tard). */
export function documentsMontres(l: DocumentJeu[]): DocumentJeu[] {
  const ordre = ['livret', 'musique', 'video'];
  return l.filter((d) => ordre.includes(d.type)).sort((a, b) => ordre.indexOf(a.type) - ordre.indexOf(b.type));
}

/** Les documents du menu en jeu (décision de Seb, 16/10 : « mieux de couper musique et vidéo pendant le jeu ») : la
 * musique et la vidéo seulement si le jeu est vraiment en pause ; le livret toujours. */
export function documentsDuMenu(l: DocumentJeu[], enPause: boolean): DocumentJeu[] {
  return enPause ? l : l.filter((d) => d.type === 'livret');
}

/** Le libellé d'un document : sa sorte, puis ce qui aide à choisir (pages, durée), puis son poids s'il faut encore
 * le télécharger (le clic vaut alors accord : la taille est dite AVANT). */
export function libelleDocument(d: DocumentJeu): { titre: string; detail: string } {
  const titre = { livret: '📖 Livret (scan)', musique: '🎵 Musique', video: '🎬 Vidéo', video_theme: '🎬 Vidéo de thème' }[d.type] ?? '📎 Document';
  const parties: string[] = [];
  if (d.pages) parties.push(`${d.pages} page${d.pages > 1 ? 's' : ''}`);
  if (d.duree_s) parties.push(duree(d.duree_s));
  if (d.langue) parties.push(d.langue.toUpperCase());
  if (!d.garde && d.taille) parties.push(taille(d.taille));
  return { titre, detail: parties.join(' · ') };
}

// ─── Les annexes-FICHIERS (manuel, solution…) lues DANS Frogtend, jamais par un programme de Windows (✅ Seb 12/12) ───

/** Une annexe-fichier ouverte : un PDF (lu par le lecteur du livret) ou un texte (lu comme une annexe texte). */
export type AnnexeOuverte = { sorte: 'pdf'; i: number; n: number; pages: number; titre: string } | { sorte: 'texte'; titre: string; texte: string };

/** Le libellé d'un document d'une annexe, pour choisir : « Dune (Manuel CD-ROM) » et « 📖 PDF · 32 pages · 4,8 Mo ». */
export function libelleDocumentAnnexe(d: DocumentAnnexe): { libelle: string; detail: string } {
  const parties = [d.sorte === 'pdf' ? '📖 PDF' : '📄 Texte'];
  if (d.pages) parties.push(`${d.pages} page${d.pages > 1 ? 's' : ''}`);
  parties.push(taille(d.taille));
  return { libelle: d.titre, detail: parties.join(' · ') };
}

/** Ce qu'on fait des documents d'une annexe : un seul → l'ouvrir ; plusieurs → laisser choisir ; aucun → le dire. */
export function decisionAnnexe(
  l: DocumentAnnexe[],
): { sorte: 'ouvrir'; document: DocumentAnnexe } | { sorte: 'choisir'; options: OptionChoix<DocumentAnnexe>[] } | { sorte: 'aucun' } {
  if (l.length === 0) return { sorte: 'aucun' };
  if (l.length === 1) return { sorte: 'ouvrir', document: l[0] };
  // Les PDF d'abord (le manuel), puis les textes (le lisez-moi) ; l'ordre du nom dans chaque groupe.
  const ordonnes = [...l.filter((d) => d.sorte === 'pdf'), ...l.filter((d) => d.sorte !== 'pdf')];
  return { sorte: 'choisir', options: ordonnes.map((d) => ({ valeur: d, ...libelleDocumentAnnexe(d), premier: d === ordonnes[0] })) };
}

/** Ouvre une annexe-fichier gardée sur le PC : son archive est décompressée à côté d'elle la première fois (une
 * fenêtre d'attente si ça dure) ; plusieurs documents → la personne choisit ; aucun → elle le sait. Rend ce qu'il faut
 * montrer, ou `null` (annulé, ou déjà expliqué dans une fenêtre). Les autres erreurs remontent à l'appelant. */
export async function ouvrirAnnexeFichier(jeu: number, a: Annexe, encoreVoulu: () => boolean = () => true): Promise<AnnexeOuverte | null> {
  // Un deuxième appui pendant la préparation (ou le choix) ne relance rien.
  if (annexeEnCours) return null;
  annexeEnCours = true;
  try {
    return await preparerAnnexe(jeu, a, encoreVoulu);
  } finally {
    annexeEnCours = false;
  }
}

let annexeEnCours = false;

/** `encoreVoulu` : l'écran qui a demandé le document est-il toujours là (menu pas caché, même jeu, même fiche) ? Sinon
 * rien ne s'affiche : jamais une question dans un menu caché, qui reviendrait au menu de la partie suivante. */
async function preparerAnnexe(jeu: number, a: Annexe, encoreVoulu: () => boolean): Promise<AnnexeOuverte | null> {
  const titre = `📎 ${a.titre}`;
  const suivi = { fenetre: null as ReturnType<typeof attente> | null, abandon: false };
  const minuteur = setTimeout(() => {
    suivi.fenetre = attente(titre, {
      message: 'Frogtend prépare ce document ; la première fois, ça peut prendre un moment…',
      surAnnuler: () => (suivi.abandon = true),
      messageArret: 'Le document ne s’ouvrira pas ; la préparation se termine.',
    });
  }, 400);
  const fermerAttente = () => {
    clearTimeout(minuteur);
    suivi.fenetre?.fermer();
    suivi.fenetre = null;
  };
  let l: DocumentAnnexe[];
  try {
    l = await api.annexeDocuments(jeu, a.i);
  } catch (e) {
    fermerAttente();
    // Annulé, ou l'écran n'est plus là : rien à dire.
    if (suivi.abandon || !encoreVoulu()) return null;
    if (estErreurCoeur(e) && e.sorte === 'prevenir') {
      await informer(titre, e.motif);
      return null;
    }
    throw e;
  } finally {
    fermerAttente();
  }
  if (suivi.abandon || !encoreVoulu()) return null;
  const decision = decisionAnnexe(l);
  let d: DocumentAnnexe | null;
  if (decision.sorte === 'aucun') {
    await informer(titre, 'Frogtend ne sait pas encore afficher ce document.');
    return null;
  } else if (decision.sorte === 'choisir') {
    d = await choisir(titre, decision.options, 'Il y a plusieurs documents : lequel ouvrir ?');
  } else {
    d = decision.document;
  }
  if (!d || !encoreVoulu()) return null;
  if (d.sorte === 'texte') {
    const r = await api.annexeTexteExtrait(jeu, a.i, d.n);
    return { sorte: 'texte', titre: r.titre, texte: r.texte };
  }
  if (!d.pages) {
    await informer(titre, `« ${d.titre} » : ce document est abîmé ou illisible.`);
    return null;
  }
  return { sorte: 'pdf', i: a.i, n: d.n, pages: d.pages, titre: d.titre };
}
