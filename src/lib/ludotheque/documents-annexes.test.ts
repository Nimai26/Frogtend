// Les annexes-FICHIERS lues DANS Frogtend (✅ Seb 12/12) : un document → l'ouvrir ; plusieurs → choisir ; aucun → le dire.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { Annexe, DocumentAnnexe } from '$lib/api';

const appels = vi.hoisted(() => ({
  documents: [] as DocumentAnnexe[],
  erreur: null as unknown,
  texte: { titre: 'Lisez-Moi', texte: 'Bons rétro-jeux !' },
  choix: null as DocumentAnnexe | null,
  choisir: [] as { titre: string; options: { valeur: DocumentAnnexe; libelle: string; detail?: string; premier?: boolean }[] }[],
  informer: [] as { titre: string; message?: string }[],
  texteDemande: [] as number[],
  // Une préparation qu'on termine à la main (les tests aux minuteurs simulés).
  retenue: null as Promise<void> | null,
  ordre: [] as string[],
  annuler: null as (() => void) | null,
}));

vi.mock('$lib/api', () => ({
  api: {
    annexeDocuments: async () => {
      if (appels.retenue) await appels.retenue;
      if (appels.erreur) throw appels.erreur;
      return appels.documents;
    },
    annexeTexteExtrait: async (_jeu: number, _i: number, n: number) => {
      appels.texteDemande.push(n);
      return appels.texte;
    },
  },
  estErreurCoeur: (e: unknown) => typeof e === 'object' && e !== null && 'sorte' in e && 'motif' in e,
  taille: (o: number) => `${Math.round(o / 1048576)} Mo`,
}));
vi.mock('$lib/dialogues/fenetres.svelte', () => ({
  attente: (_titre: string, o: { surAnnuler?: () => void }) => {
    appels.ordre.push('attente');
    appels.annuler = o.surAnnuler ?? null;
    return { fermer: () => appels.ordre.push('fermee') };
  },
  choisir: async (titre: string, options: { valeur: DocumentAnnexe; libelle: string }[]) => {
    appels.ordre.push('choisir');
    appels.choisir.push({ titre, options });
    return appels.choix;
  },
  informer: async (titre: string, message?: string) => {
    appels.informer.push({ titre, message });
  },
}));
vi.mock('./documentsProgres.svelte', () => ({ avecSuiviDocument: async (_j: number, _d: number, f: () => unknown) => f() }));

import { decisionAnnexe, libelleDocumentAnnexe, ouvrirAnnexeFichier } from './documents';

// Le cas réel : « 0 - Manuel de Dune.7z » (relevé sur une copie, 12/12).
const cdrom: DocumentAnnexe = { n: 0, nom: 'Dune (Manuel CD-ROM).pdf', titre: 'Dune (Manuel CD-ROM)', sorte: 'pdf', taille: 5041733, pages: 42 };
const hitSquad: DocumentAnnexe = { n: 1, nom: 'Dune (Manuel Hit Squad).pdf', titre: 'Dune (Manuel Hit Squad)', sorte: 'pdf', taille: 5184541, pages: 35 };
const lisezMoi: DocumentAnnexe = { n: 2, nom: 'Lisez-Moi.txt', titre: 'Lisez-Moi', sorte: 'texte', taille: 6632, pages: null };
const manuel: Annexe = { i: 0, cle: 'abandonware_france:manuel:Manuel de Dune', type: 'manuel', titre: 'Manuel de Dune', taille: 10200711, texte: false };

beforeEach(() => {
  appels.documents = [];
  appels.erreur = null;
  appels.choix = null;
  appels.choisir = [];
  appels.informer = [];
  appels.texteDemande = [];
  appels.retenue = null;
  appels.ordre = [];
  appels.annuler = null;
});
afterEach(() => {
  vi.useRealTimers();
});

/** Une préparation retenue jusqu'à `finir()`. */
function retenir(): () => void {
  let finir = () => {};
  appels.retenue = new Promise<void>((r) => (finir = r));
  return finir;
}

describe('la décision devant les documents d’une annexe', () => {
  it('un seul : il s’ouvre ; aucun : rien ; plusieurs : les PDF d’abord, le premier choisi d’office', () => {
    expect(decisionAnnexe([cdrom])).toEqual({ sorte: 'ouvrir', document: cdrom });
    expect(decisionAnnexe([])).toEqual({ sorte: 'aucun' });
    const d = decisionAnnexe([lisezMoi, hitSquad, cdrom]);
    expect(d.sorte).toBe('choisir');
    if (d.sorte !== 'choisir') return;
    expect(d.options.map((o) => o.valeur)).toEqual([hitSquad, cdrom, lisezMoi]);
    expect(d.options.map((o) => !!o.premier)).toEqual([true, false, false]);
  });

  it('dit le nom, la sorte, les pages et le poids', () => {
    expect(libelleDocumentAnnexe(cdrom)).toEqual({ libelle: 'Dune (Manuel CD-ROM)', detail: '📖 PDF · 42 pages · 5 Mo' });
    expect(libelleDocumentAnnexe(lisezMoi).detail).toBe('📄 Texte · 0 Mo');
    expect(libelleDocumentAnnexe({ ...cdrom, pages: 1 }).detail).toMatch(/· 1 page ·/);
  });
});

describe('ouvrir une annexe-fichier', () => {
  it('plusieurs documents : la personne choisit ; un PDF s’ouvre dans le lecteur, un texte se lit', async () => {
    appels.documents = [cdrom, hitSquad, lisezMoi];
    appels.choix = hitSquad;
    expect(await ouvrirAnnexeFichier(110, manuel)).toEqual({ sorte: 'pdf', i: 0, n: 1, pages: 35, titre: 'Dune (Manuel Hit Squad)' });
    expect(appels.choisir).toHaveLength(1);
    expect(appels.choisir[0].titre).toBe('📎 Manuel de Dune');
    appels.choix = lisezMoi;
    expect(await ouvrirAnnexeFichier(110, manuel)).toEqual({ sorte: 'texte', titre: 'Lisez-Moi', texte: 'Bons rétro-jeux !' });
    expect(appels.texteDemande).toEqual([2]);
    // « Annuler » : rien ne s'ouvre.
    appels.choix = null;
    expect(await ouvrirAnnexeFichier(110, manuel)).toBeNull();
  });

  it('un seul document s’ouvre sans question ; aucun, ou un PDF illisible : une fenêtre le dit', async () => {
    appels.documents = [cdrom];
    expect(await ouvrirAnnexeFichier(110, manuel)).toMatchObject({ sorte: 'pdf', n: 0, pages: 42 });
    expect(appels.choisir).toHaveLength(0);
    appels.documents = [];
    expect(await ouvrirAnnexeFichier(110, manuel)).toBeNull();
    expect(appels.informer.at(-1)?.message).toBe('Frogtend ne sait pas encore afficher ce document.');
    appels.documents = [{ ...cdrom, pages: null }];
    expect(await ouvrirAnnexeFichier(110, manuel)).toBeNull();
    expect(appels.informer.at(-1)?.message).toMatch(/abîmé ou illisible/);
  });

  it('un deuxième appui pendant la préparation ne relance rien', async () => {
    appels.documents = [cdrom];
    const premier = ouvrirAnnexeFichier(110, manuel);
    expect(await ouvrirAnnexeFichier(110, manuel)).toBeNull();
    expect(await premier).toMatchObject({ sorte: 'pdf', n: 0 });
    // Fini : un nouvel appui ouvre de nouveau.
    expect(await ouvrirAnnexeFichier(110, manuel)).toMatchObject({ sorte: 'pdf' });
  });

  it('un refus à expliquer (trop gros) passe par une fenêtre ; les autres erreurs remontent', async () => {
    appels.erreur = { sorte: 'prevenir', motif: 'Ce document est trop gros une fois décompressé.' };
    expect(await ouvrirAnnexeFichier(110, manuel)).toBeNull();
    expect(appels.informer.at(-1)).toEqual({ titre: '📎 Manuel de Dune', message: 'Ce document est trop gros une fois décompressé.' });
    appels.erreur = { sorte: 'disque', motif: 'archive abîmée' };
    await expect(ouvrirAnnexeFichier(110, manuel)).rejects.toMatchObject({ sorte: 'disque' });
  });
});

describe('la préparation d’une annexe, minute par minute', () => {
  it('la fenêtre d’attente ne vient qu’après 400 ms, et se ferme avant le choix', async () => {
    vi.useFakeTimers();
    appels.documents = [cdrom, hitSquad];
    appels.choix = cdrom;
    const finir = retenir();
    const r = ouvrirAnnexeFichier(110, manuel);
    await vi.advanceTimersByTimeAsync(399);
    expect(appels.ordre).toEqual([]);
    await vi.advanceTimersByTimeAsync(1);
    expect(appels.ordre).toEqual(['attente']);
    finir();
    expect(await r).toMatchObject({ sorte: 'pdf', n: 0 });
    expect(appels.ordre).toEqual(['attente', 'fermee', 'choisir']);
  });

  it('rapide : pas de fenêtre d’attente du tout', async () => {
    vi.useFakeTimers();
    appels.documents = [cdrom];
    expect(await ouvrirAnnexeFichier(110, manuel)).toMatchObject({ sorte: 'pdf' });
    await vi.advanceTimersByTimeAsync(1000);
    expect(appels.ordre).toEqual([]);
  });

  it('« Annuler » pendant l’attente : ni choix, ni fenêtre, ni erreur ensuite', async () => {
    vi.useFakeTimers();
    appels.documents = [cdrom, hitSquad];
    let finir = retenir();
    let r = ouvrirAnnexeFichier(110, manuel);
    await vi.advanceTimersByTimeAsync(400);
    appels.annuler?.();
    finir();
    expect(await r).toBeNull();
    expect(appels.choisir).toHaveLength(0);
    expect(appels.informer).toHaveLength(0);
    // Annulé puis une erreur du cœur : rien n'est montré, rien ne remonte.
    appels.erreur = { sorte: 'disque', motif: 'archive abîmée' };
    finir = retenir();
    r = ouvrirAnnexeFichier(110, manuel);
    await vi.advanceTimersByTimeAsync(400);
    appels.annuler?.();
    finir();
    expect(await r).toBeNull();
    expect(appels.informer).toHaveLength(0);
  });

  it('l’écran qui l’a demandé n’est plus là (menu caché, autre fiche) : aucune question, aucune fenêtre', async () => {
    let voulu = true;
    appels.documents = [cdrom, hitSquad];
    const finir = retenir();
    const r = ouvrirAnnexeFichier(110, manuel, () => voulu);
    voulu = false;
    finir();
    expect(await r).toBeNull();
    expect(appels.choisir).toHaveLength(0);
    // Pareil pour « rien à montrer » et pour un refus à expliquer.
    appels.retenue = null;
    appels.documents = [];
    expect(await ouvrirAnnexeFichier(110, manuel, () => false)).toBeNull();
    appels.erreur = { sorte: 'prevenir', motif: 'trop gros' };
    expect(await ouvrirAnnexeFichier(110, manuel, () => false)).toBeNull();
    expect(appels.informer).toHaveLength(0);
  });
});
