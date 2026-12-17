// 🎯 TM2 (16/12, cadrage validé par Seb) : l'onglet « 🎯 Triches » rangé — la VRAIE page Triches (et le vrai bloc du
// trainer), seule : l'ordre des sections d'un jeu PC (Trainer, Tables, outil Cheat Engine ; pas de « Codes de triche »
// vide), un jeu émulé sans aucun Cheat Engine, plus de section « Mods », un seul anti-triche, le trainer installé ici
// (focus sur « 🎯 Jouer avec le trainer »), la relecture à la fin d'une partie et au retour sur l'onglet. Aucune vraie
// requête (l'API est simulée), jamais Cheat Engine ni un trainer lancés.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import { tick } from 'svelte';
import type { TrainerVu, TrichesJeu } from '$lib/api';

const simu = vi.hoisted(() => ({
  tele: { charge: true, jeux: {} as Record<number, unknown> },
  pcSansEmulateur: true,
  modsPossibles: true,
  emulateurs: [] as unknown[],
  emulateursJeux: {} as Record<string, unknown>,
}));
const f = vi.hoisted(() => ({
  triches: vi.fn(async (..._a: unknown[]): Promise<unknown> => null),
  posees: vi.fn(async (..._a: unknown[]): Promise<unknown> => []),
  installes: vi.fn(async (..._a: unknown[]): Promise<unknown> => []),
  sansSauvegarde: vi.fn(async (..._a: unknown[]) => false),
  trainerEtat: vi.fn(async (..._a: unknown[]): Promise<unknown> => null),
  trainerInstaller: vi.fn(async (..._a: unknown[]) => {}),
  jeuNexus: vi.fn(async (..._a: unknown[]): Promise<unknown> => ({ etat: 'inconnu' })),
  copie: vi.fn(async (..._a: unknown[]) => true),
  openUrl: vi.fn(async (..._a: unknown[]) => {}),
  confirmer: vi.fn(async (..._a: unknown[]) => true),
  toast: vi.fn(),
  jouer: vi.fn(async (..._a: unknown[]) => {}),
}));
vi.mock('$lib/api', () => ({
  taille: (o: number) => `${o} o`,
  api: {
    jeuTriches: (...a: unknown[]) => f.triches(...a),
    cheatengineTablesPosees: (...a: unknown[]) => f.posees(...a),
    emulateursInstalles: (...a: unknown[]) => f.installes(...a),
    cheatengineSansSauvegardeLu: (...a: unknown[]) => f.sansSauvegarde(...a),
    trainerEtat: (...a: unknown[]) => f.trainerEtat(...a),
    trainerInstaller: (...a: unknown[]) => f.trainerInstaller(...a),
    modsPcJeuNexus: (...a: unknown[]) => f.jeuNexus(...a),
    outilPaquet: async () => null,
  },
}));
vi.mock('$lib/etat.svelte', () => ({
  etat: {
    profilOuvert: { id: 'seb' },
    profil: {},
    pc: {
      get emulateurs() {
        return simu.emulateurs;
      },
      get emulateursJeux() {
        return simu.emulateursJeux;
      },
    },
  },
}));
vi.mock('$lib/emulateurs/choix', () => ({
  pourLeJeu: () => (simu.pcSansEmulateur ? null : { nom: 'Snes9x', programme: 'C:/emu/snes9x.exe', ligne: '' }),
}));
vi.mock('$lib/ludotheque/jeu.svelte', async () => {
  // Une partie RÉACTIVE (une rune) : la fin d'une partie se voit comme dans l'application.
  const { partieTriches } = await import('./essaisPartie.svelte');
  return {
    partie: partieTriches,
    modsPcPossibles: () => simu.modsPossibles,
    jeuPcSansEmulateur: () => simu.pcSansEmulateur,
    tablesCePossibles: () => simu.modsPossibles,
    lancementImpossible: () => partieTriches.enJeu !== null,
    jouer: (...a: unknown[]) => f.jouer(...a),
  };
});
vi.mock('$lib/ludotheque/telechargements.svelte', () => ({ tele: simu.tele }));
vi.mock('$lib/dialogues/fenetres.svelte', () => ({
  confirmer: (...a: unknown[]) => f.confirmer(...a),
  toast: (...a: unknown[]) => f.toast(...a),
  informer: vi.fn(async () => {}),
  choisir: vi.fn(async () => null),
  toastProgres: () => 1,
  fermerToast: () => {},
}));
vi.mock('$lib/emulateurs/outils.svelte', () => ({ proposerOutils: vi.fn(async () => {}) }));
vi.mock('$lib/emulateurs/assistant.svelte', () => ({ installerParFirehouse: vi.fn(async () => null) }));
vi.mock('./cheatengine', () => ({
  brancherCheatEngine: vi.fn(),
  messageBranchement: () => ({ texte: '', type: 'neutre' }),
  ouvrirTable: vi.fn(),
  poserTable: vi.fn(),
  redemanderSansSauvegarde: vi.fn(async () => false),
}));
vi.mock('./copieAvantMod', () => ({ proposerCopieAvantMod: (...a: unknown[]) => f.copie(...a) }));
vi.mock('@tauri-apps/plugin-opener', () => ({ openUrl: (...a: unknown[]) => f.openUrl(...a) }));
vi.mock('$lib/parties/abriAvant', () => ({ avecAbriAvant: async (_id: number, _op: string, faire: () => Promise<unknown>) => faire() }));
vi.mock('./progres.svelte', () => ({ avecProgres: async (_m: string, _a: boolean, travail: (s: number) => Promise<unknown>) => travail(1) }));
const adresse = vi.hoisted(() => ({ url: new URL('http://localhost/triches?jeu=12'), state: {} }));
vi.mock('$app/state', () => ({
  get page() {
    return adresse;
  },
}));

import PageTriches from './PageTriches.svelte';
import { CLE_ECHAP_TM, type GardeEchap } from './pageTriches';
import { partieTriches } from './essaisPartie.svelte';

Element.prototype.scrollIntoView = () => {};

async function attendre() {
  for (let i = 0; i < 12; i++) {
    await tick();
    await Promise.resolve();
  }
}

function triches(x: Partial<TrichesJeu> = {}): TrichesJeu {
  return {
    codes: [],
    cheat_engine: [{ titre: 'Table de la communauté', page: 'https://fearlessrevolution.com/x' }],
    mods: [{ nom: 'Un mod', fichiers: [] } as never],
    maj_le: null,
    page_mods: 'https://www.pcgamingwiki.com/wiki/Un_jeu',
    en_ligne: { online: 'false', anticheat: 'BattlEye', source: 'pcgamingwiki' },
    ...x,
  };
}

function trainer(etat: 'a_poser' | 'deja_pose' = 'a_poser'): TrainerVu {
  return {
    etat: 'pret',
    message: null,
    domaine: 'unjeu',
    outil: { cle: 'trainer_1', nom: 'Trainer FLiNG (12 options)', role: 'trainer', version: '1', revision: 1, taille: 1000, place: 1000, duree_min: 1, duree_max: 2, avertissements: [], etat, version_posee: etat === 'a_poser' ? null : '1' },
    verdict: 'confirme',
    verdict_mots: 'Essayé avec ta version du jeu',
    plage: null,
    options: 12,
    admin: false,
    hors_ligne: false,
    anti_triche: [],
    touches: [],
    avertissements: [],
    gestes: [],
    page: null,
    probleme_pc: null,
    refuse_au_canape: false,
    avec_le_jeu: false,
    sans_sauvegarde: false,
  } as unknown as TrainerVu;
}

const sections = () => [...document.querySelectorAll<HTMLElement>('[data-section]')].map((s) => s.dataset.section);
const titres = () => [...document.querySelectorAll('h2')].map((h) => h.textContent?.trim());

beforeEach(() => {
  partieTriches.enJeu = null;
  simu.pcSansEmulateur = true;
  simu.modsPossibles = true;
  simu.tele.jeux = { 12: { titre: 'Un jeu', plateforme: 'Windows', installation: { dossier: 'X' } } };
  adresse.url = new URL('http://localhost/triches?jeu=12');
  for (const x of Object.values(f)) x.mockClear();
  f.triches.mockImplementation(async () => triches());
  f.posees.mockImplementation(async () => []);
  f.installes.mockImplementation(async () => []);
  f.trainerEtat.mockImplementation(async () => trainer());
  f.confirmer.mockImplementation(async () => true);
  f.jeuNexus.mockImplementation(async () => ({ etat: 'inconnu' }));
  f.trainerInstaller.mockImplementation(async () => {});
  f.copie.mockImplementation(async () => true);
});
afterEach(() => {
  cleanup();
  document.documentElement.removeAttribute('data-taodbox');
});

describe('un jeu PC : Trainer, Tables, puis l’outil Cheat Engine', () => {
  it('dans cet ordre ; pas de « Codes de triche » vide ni de section « Mods » (ni son lien PCGamingWiki)', async () => {
    render(PageTriches);
    await attendre();
    expect(sections()).toEqual(['trainer', 'tables', 'cheatengine']);
    expect(titres()).toEqual(['🎯 Trainer', 'Tables Cheat Engine', 'Cheat Engine']);
    expect(document.body.textContent).not.toContain('Codes de triche');
    expect(document.body.textContent).not.toContain('pas de codes ici');
    expect(document.body.textContent).not.toMatch(/mod\(s\) connu/);
    expect(screen.queryByRole('button', { name: /PCGamingWiki/ })).toBeNull();
    expect(screen.queryByRole('button', { name: /Voir, installer ou retirer les mods/ })).toBeNull();
    // Le trainer est celui de CE jeu, et le focus d'arrivée va au premier bouton utile (le trainer).
    expect(f.trainerEtat).toHaveBeenCalledWith(12);
    expect(document.activeElement).toBe(screen.getByRole('button', { name: /Installer le trainer/ }));
  });

  it('sans tables servies : la section le dit ; là où Frogtend ne pose pas de mods : pas de trainer (ni de lecture)', async () => {
    simu.modsPossibles = false;
    f.triches.mockImplementation(async () => triches({ cheat_engine: [] }));
    render(PageTriches);
    await attendre();
    expect(sections()).toEqual(['tables', 'cheatengine', 'page-mods']);
    expect(screen.getByText('Firehouse ne connaît encore aucune table Cheat Engine pour ce jeu.')).toBeTruthy();
    expect(f.trainerEtat).not.toHaveBeenCalled();
  });

  it('au canapé aussi (la règle de Seb : tout réglage d’un jeu au canapé), sans « 🧰 Lancer Cheat Engine » seul', async () => {
    adresse.url = new URL('http://localhost/taodbox/triches?jeu=12');
    document.documentElement.setAttribute('data-taodbox', '');
    f.installes.mockImplementation(async () => [{ id: 'cheatengine', programme: 'C:/ce/cheatengine.exe', version: '7.5' }]);
    render(PageTriches, { barre: true });
    await attendre();
    expect(sections()).toEqual(['trainer', 'tables', 'cheatengine']);
    expect(screen.getByRole('button', { name: /Installer le trainer/ })).toBeTruthy();
    expect(screen.queryByRole('button', { name: '🧰 Lancer Cheat Engine' })).toBeNull();
    expect(screen.getByText(/LB \/ RB pour la barre du haut/)).toBeTruthy();
  });
});

describe('un jeu émulé : les codes de triche seuls', () => {
  it('aucun Cheat Engine (ni outil, ni tables, ni anti-triche) — même si Firehouse sert une table', async () => {
    simu.pcSansEmulateur = false;
    simu.modsPossibles = false;
    simu.tele.jeux = { 12: { titre: 'Mario', plateforme: 'Super Nintendo', installation: { dossier: 'X', fichier_du_jeu: 'mario.sfc' } } };
    f.installes.mockImplementation(async () => [{ id: 'snes9x', programme: 'C:/emu/snes9x.exe' }]);
    f.triches.mockImplementation(async () => triches({ codes: [{ cle: 'c1', emulateur: 'snes9x', format: 'cht', titre: 'Mario (codes)', nb_codes: 4, source: 'libretro' }] }));
    render(PageTriches);
    await attendre();
    expect(sections()).toEqual(['codes']);
    expect(document.body.textContent).not.toContain('Cheat Engine');
    expect(document.body.textContent).not.toContain('Anti-triche');
    expect(screen.getByRole('button', { name: '🎯 Ajouter' })).toBeTruthy();
    expect(f.trainerEtat).not.toHaveBeenCalled();
  });

  it('la note de Firehouse sur les tables est tue, et un nombre de codes inconnu ne s’écrit pas « ? » (essai de Seb, 17/12)', async () => {
    simu.pcSansEmulateur = false;
    simu.modsPossibles = false;
    simu.tele.jeux = { 12: { titre: 'Mario', plateforme: 'Super Nintendo', installation: { dossier: 'X', fichier_du_jeu: 'mario.sfc' } } };
    f.installes.mockImplementation(async () => [{ id: 'snes9x', programme: 'C:/emu/snes9x.exe' }]);
    f.triches.mockImplementation(async () =>
      triches({
        note: 'Les tables Cheat Engine arrivent quand un admin en dépose une pour ce jeu.',
        codes: [
          { cle: 'c1', emulateur: 'snes9x', format: 'cht', titre: 'Mario (USA)', nb_codes: null, source: 'retroarch' },
          { cle: 'c2', emulateur: 'snes9x', format: 'cht', titre: 'Mario (Europe)', nb_codes: 4, source: 'libretro' },
        ],
      } as never),
    );
    render(PageTriches);
    await attendre();
    const texte = document.body.textContent ?? '';
    expect(texte).not.toContain('Les tables Cheat Engine arrivent');
    expect(texte).not.toContain('?');
    expect(texte).not.toContain('code(s)');
    expect(texte).toContain('4 codes · libretro');
  });

  it('sans aucun code : la section le dit (jamais une page vide)', async () => {
    simu.pcSansEmulateur = false;
    simu.modsPossibles = false;
    simu.tele.jeux = { 12: { titre: 'Mario', plateforme: 'Super Nintendo', installation: { dossier: 'X', fichier_du_jeu: 'mario.sfc' } } };
    f.triches.mockImplementation(async () => triches({ cheat_engine: [] }));
    render(PageTriches);
    await attendre();
    expect(sections()).toEqual(['codes']);
    expect(screen.getByText('Firehouse ne connaît encore aucun code de triche pour ce jeu.')).toBeTruthy();
  });
});

describe('un seul anti-triche', () => {
  it('bandeau de la coquille : pas d’étiquette ; sans bandeau : l’étiquette ; lecture en cours : rien (pas de clignotement)', async () => {
    render(PageTriches, { antiTriche: 'bandeau' });
    await attendre();
    expect(document.querySelector('[data-anti-triche]')).toBeNull();
    expect(screen.getByText(/Jeu en ligne : non/)).toBeTruthy();
    cleanup();
    render(PageTriches, { antiTriche: 'attente' });
    await attendre();
    expect(document.querySelector('[data-anti-triche]')).toBeNull();
    cleanup();
    render(PageTriches, { antiTriche: 'libre' });
    await attendre();
    expect(document.querySelector('[data-anti-triche]')?.textContent).toContain('BattlEye');
  });

  it('le cœur a répondu « aucun » : jamais « Anti-triche : inconnu »', async () => {
    f.triches.mockImplementation(async () => triches({ en_ligne: { online: 'false', anticheat: null, source: 'pcgamingwiki' } }));
    render(PageTriches, { antiTriche: 'aucun' });
    await attendre();
    expect(document.body.textContent).not.toContain('Anti-triche : inconnu');
    cleanup();
    render(PageTriches, { antiTriche: 'libre' });
    await attendre();
    expect(document.body.textContent).toContain('Anti-triche : inconnu');
  });
});

describe('le trainer, dans Triches', () => {
  it('installé ici : relu, « 🎯 Jouer avec le trainer » prend le focus ; le trainer reste dans Triches', async () => {
    let pose = false;
    f.trainerEtat.mockImplementation(async () => trainer(pose ? 'deja_pose' : 'a_poser'));
    f.trainerInstaller.mockImplementation(async () => {
      pose = true;
    });
    render(PageTriches);
    await attendre();
    await fireEvent.click(screen.getByRole('button', { name: /Installer le trainer/ }));
    await attendre();
    expect(f.trainerInstaller).toHaveBeenCalledWith(12, 'trainer_1', 1, expect.anything(), 'seb');
    expect(f.trainerEtat).toHaveBeenCalledTimes(2);
    expect(document.activeElement).toBe(screen.getByRole('button', { name: '🎯 Jouer avec le trainer' }));
    expect(sections()[0]).toBe('trainer');
    expect(f.toast).toHaveBeenCalledWith('🎯 « Trainer FLiNG (12 options) » installé : lance-le avec « 🎯 Jouer avec le trainer ».', 'ok');
  });

  it('pendant l’installation : le bouton garde la sélection (aria-disabled, pas disabled), un 2e appui ne relance rien, Échap ne quitte pas ; un échec rend le focus au bloc', async () => {
    let finir: () => void = () => {};
    f.trainerInstaller.mockImplementation(() => new Promise<void>((_ok, ko) => (finir = () => ko({ sorte: 'reseau', motif: 'coupé' }))));
    const gardes: GardeEchap[] = [];
    render(PageTriches, { context: new Map([[CLE_ECHAP_TM, { brancher: (g: GardeEchap) => (gardes.push(g), () => {}) }]]) });
    await attendre();
    const b = screen.getByRole('button', { name: /Installer le trainer/ }) as HTMLButtonElement;
    b.focus();
    await fireEvent.click(b);
    await attendre();
    expect(b.disabled).toBe(false);
    expect(b.getAttribute('aria-disabled')).toBe('true');
    expect(document.activeElement).toBe(b);
    expect(gardes.some((g) => g.occupe?.())).toBe(true);
    await fireEvent.click(b);
    await attendre();
    expect(f.confirmer).toHaveBeenCalledTimes(1);
    // L'échec : le focus perdu (le bouton a pu le perdre pendant la fenêtre) revient dans le bloc.
    (document.activeElement as HTMLElement).blur();
    finir();
    await attendre();
    expect(gardes.some((g) => g.occupe?.())).toBe(false);
    expect(document.activeElement).toBe(screen.getByRole('button', { name: /Installer le trainer/ }));
  });

  it('le jeu de Nexus pas encore retenu : la page le demande au cœur ; retenu (pret) → le trainer est relu et proposé', async () => {
    let retenu = false;
    f.trainerEtat.mockImplementation(async () => (retenu ? trainer() : { ...trainer(), etat: 'sans_jeu_nexus', outil: null }));
    f.jeuNexus.mockImplementation(async () => {
      retenu = true;
      return { etat: 'pret', domaine: 'unjeu' };
    });
    render(PageTriches);
    await attendre();
    expect(f.jeuNexus).toHaveBeenCalledTimes(1);
    expect(f.jeuNexus).toHaveBeenCalledWith(12);
    expect(screen.getByRole('button', { name: /Installer le trainer/ })).toBeTruthy();
  });

  it('à choisir : « 📚 Choisir le jeu dans « Trouver des mods » » mène à l’onglet ; inconnu : une phrase finale', async () => {
    f.trainerEtat.mockImplementation(async () => ({ ...trainer(), etat: 'sans_jeu_nexus', outil: null }));
    f.jeuNexus.mockImplementation(async () => ({ etat: 'a_choisir', candidats: [] }));
    const versTrouver = vi.fn();
    render(PageTriches, { versTrouver });
    await attendre();
    expect(screen.getByText(/pas sûr du jeu de Nexus Mods/)).toBeTruthy();
    await fireEvent.click(screen.getByRole('button', { name: '📚 Choisir le jeu dans « Trouver des mods »' }));
    expect(versTrouver).toHaveBeenCalledTimes(1);
    cleanup();
    f.jeuNexus.mockImplementation(async () => ({ etat: 'inconnu' }));
    render(PageTriches, { versTrouver });
    await attendre();
    expect(screen.getByText('Firehouse ne connaît pas ce jeu sur Nexus Mods : pas de trainer pour l’instant.')).toBeTruthy();
    expect(screen.queryByRole('button', { name: /Choisir le jeu/ })).toBeNull();
  });

  it('relu au retour sur l’onglet (le jeu de Nexus a pu être choisi), jamais pendant qu’il est caché', async () => {
    f.trainerEtat.mockImplementation(async () => ({ ...trainer(), etat: 'sans_jeu_nexus', outil: null }));
    f.jeuNexus.mockImplementation(async () => ({ etat: 'a_choisir', candidats: [] }));
    const r = render(PageTriches, { actif: true });
    await attendre();
    await r.rerender({ actif: false });
    await attendre();
    expect(f.trainerEtat).toHaveBeenCalledTimes(1);
    f.trainerEtat.mockImplementation(async () => trainer());
    await r.rerender({ actif: true });
    await attendre();
    expect(f.trainerEtat).toHaveBeenCalledTimes(2);
    expect(screen.getByRole('button', { name: /Installer le trainer/ })).toBeTruthy();
  });

  it('une relecture ratée au retour sur l’onglet garde le trainer affiché (sans erreur)', async () => {
    f.trainerEtat.mockImplementation(async () => trainer('deja_pose'));
    const r = render(PageTriches, { actif: true });
    await attendre();
    await r.rerender({ actif: false });
    f.trainerEtat.mockImplementation(async () => Promise.reject({ sorte: 'reseau', motif: 'Firehouse ne répond pas.' }));
    await r.rerender({ actif: true });
    await attendre();
    expect(screen.getByRole('button', { name: '🎯 Jouer avec le trainer' })).toBeTruthy();
    expect(screen.queryByText(/Firehouse ne répond pas/)).toBeNull();
  });
});

describe('les autres jeux', () => {
  it('un jeu PC sans « Trouver des mods » garde le lien PCGamingWiki ici, au bureau (copie proposée d’abord) ; jamais au canapé', async () => {
    simu.modsPossibles = false;
    render(PageTriches);
    await attendre();
    expect(screen.getByText('Frogtend ne sait pas encore poser de mods dans les jeux de cette boutique.')).toBeTruthy();
    await fireEvent.click(screen.getByRole('button', { name: '🌐 Plus de mods et correctifs (PCGamingWiki)' }));
    await attendre();
    expect(f.copie).toHaveBeenCalledWith(12);
    expect(f.openUrl).toHaveBeenCalledWith('https://www.pcgamingwiki.com/wiki/Un_jeu');
    cleanup();
    adresse.url = new URL('http://localhost/taodbox/triches?jeu=12');
    render(PageTriches);
    await attendre();
    expect(screen.queryByRole('button', { name: /PCGamingWiki/ })).toBeNull();
  });

  it('un jeu inconnu de ce PC : les codes seulement, jamais Cheat Engine', async () => {
    simu.pcSansEmulateur = false;
    simu.modsPossibles = false;
    simu.tele.jeux = {};
    render(PageTriches);
    await attendre();
    expect(sections()).toEqual(['codes']);
    expect(document.body.textContent).not.toContain('Cheat Engine');
  });
});

describe('à la fin d’une partie de ce jeu', () => {
  it('les triches, les tables posées, la réponse « sans sauvegarde » et le trainer sont relus ; l’écran garde l’ancien en attendant', async () => {
    partieTriches.enJeu = 12;
    render(PageTriches);
    await attendre();
    for (const x of [f.triches, f.posees, f.sansSauvegarde, f.trainerEtat]) x.mockClear();
    let finir: (v: unknown) => void = () => {};
    f.triches.mockImplementation(() => new Promise((r) => (finir = r)));
    f.triches.mockClear();
    partieTriches.enJeu = null;
    await attendre();
    for (const x of [f.triches, f.posees, f.sansSauvegarde, f.trainerEtat]) expect(x).toHaveBeenCalledWith(12);
    // En attendant la réponse : les sections d'avant restent (jamais « Chargement… » à la place).
    expect(sections()).toEqual(['trainer', 'tables', 'cheatengine']);
    expect(screen.queryByText('Chargement…')).toBeNull();
    finir(triches({ cheat_engine: [] }));
    await attendre();
    expect(screen.getByText('Firehouse ne connaît encore aucune table Cheat Engine pour ce jeu.')).toBeTruthy();
  });

  it('une relecture en échec garde ce qui était affiché ; la partie d’un AUTRE jeu ne relit rien', async () => {
    partieTriches.enJeu = 12;
    render(PageTriches);
    await attendre();
    f.triches.mockImplementation(async () => Promise.reject({ sorte: 'reseau', motif: 'Firehouse ne répond pas.' }));
    f.trainerEtat.mockImplementation(async () => Promise.reject({ sorte: 'reseau', motif: 'Firehouse ne répond pas.' }));
    partieTriches.enJeu = null;
    await attendre();
    // Le trainer aussi est gardé (jamais effacé par une relecture ratée).
    expect(sections()).toEqual(['trainer', 'tables', 'cheatengine']);
    expect(screen.getByRole('button', { name: /Installer le trainer/ })).toBeTruthy();
    expect(screen.queryByText(/Firehouse ne répond pas/)).toBeNull();
    f.triches.mockClear();
    partieTriches.enJeu = 7;
    await attendre();
    partieTriches.enJeu = null;
    await attendre();
    expect(f.triches).not.toHaveBeenCalled();
  });
});
