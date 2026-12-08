// Les outils installés d'office (Seb, 08/12) : la fenêtre unique au démarrage, « Plus tard », le lot sans question,
// le canapé, et le mode silencieux de l'installation.
import { beforeEach, describe, expect, it, vi } from 'vitest';

const SHA = 'fcd8c009'.repeat(8);
let servi: Record<string, unknown> | null = { version: '7.7.0.10621', taille: 41956164, sha256: SHA, programme: 'cheatengine-x86_64.exe', par_firehouse: true };
let installes: Record<string, unknown>[] = [];
const dossierJeuxRefus = vi.fn(async (_d: string, _s?: string): Promise<string | null> => null);
vi.mock('$lib/api', () => ({
  taille: (o: number) => `${Math.round(o / 1048576)} Mo`,
  environDuree: () => 'environ 1 min',
  api: {
    emulateursInstalles: vi.fn(async () => installes),
    outilPaquet: vi.fn(async () => servi),
    dossierJeuxPropose: vi.fn(async () => ({ chemin: 'E:\\Frogtend\\Jeux', disque: 'E:\\', libre: 1, disques: ['E:\\'], externe: false })),
    dossierJeuxRefus: (d: string, s?: string) => dossierJeuxRefus(d, s),
  },
}));
const confirmer = vi.fn(async (..._a: unknown[]) => true);
const informer = vi.fn(async (..._a: unknown[]) => {});
const toast = vi.fn();
const pile = { dialogues: [] as unknown[], toasts: [] as unknown[] };
vi.mock('$lib/dialogues/fenetres.svelte', () => ({
  confirmer: (...a: unknown[]) => confirmer(...a),
  informer: (...a: unknown[]) => informer(...a),
  toast: (...a: unknown[]) => toast(...a),
  toastProgres: vi.fn(() => 7),
  fermerToast: vi.fn(),
  pile,
}));
const etat = {
  pc: {
    dossierOutils: '',
    dossierEmulateurs: 'E:\\Frogtend\\Emulateurs',
    emplacements: { defaut: [] as string[] },
    outilsPlusTard: { version: '', empreintes: {} as Record<string, string> },
    firehouse: { simule: false },
  },
  profilOuvert: { id: 'seb' } as { id: string } | null,
};
const reglerPc = vi.fn(async (cle: string, v: unknown) => {
  (etat.pc as Record<string, unknown>)[cle] = v;
});
vi.mock('$lib/etat.svelte', () => ({ etat, reglerPc: (c: string, v: unknown) => reglerPc(c, v) }));
let canape = false;
vi.mock('$lib/taodbox/canape', () => ({ auCanape: () => canape }));
let enPartie = false;
vi.mock('$lib/ludotheque/jeu.svelte', () => ({ lancementImpossible: () => enPartie }));
vi.mock('$lib/ludotheque/telechargements.svelte', () => ({ debitConnu: () => null }));
vi.mock('@tauri-apps/api/core', () => ({ isTauri: () => true }));
let versionFrogtend = '0.257.0';
vi.mock('@tauri-apps/api/app', () => ({ getVersion: async () => versionFrogtend }));
const installationEmulateur = { id: null as string | null };
const silencieux = vi.fn(async (id: string, ..._a: unknown[]): Promise<{ ok: true; emulateur: unknown } | { ok: false; motif: string }> => ({ ok: true, emulateur: { id } }));
vi.mock('./assistant.svelte', () => ({
  installationEmulateur,
  installerOutilSilencieux: (id: string, ...a: unknown[]) => silencieux(id, ...a),
}));

beforeEach(() => {
  vi.resetModules();
  confirmer.mockClear();
  confirmer.mockImplementation(async () => true);
  informer.mockClear();
  toast.mockClear();
  reglerPc.mockClear();
  reglerPc.mockImplementation(async (cle: string, v: unknown) => {
    (etat.pc as Record<string, unknown>)[cle] = v;
  });
  silencieux.mockClear();
  silencieux.mockImplementation(async (id: string) => ({ ok: true, emulateur: { id } }));
  dossierJeuxRefus.mockClear();
  dossierJeuxRefus.mockImplementation(async () => null);
  servi = { version: '7.7.0.10621', taille: 41956164, sha256: SHA, programme: 'cheatengine-x86_64.exe', par_firehouse: true };
  installes = [];
  etat.pc.dossierOutils = '';
  etat.pc.dossierEmulateurs = 'E:\\Frogtend\\Emulateurs';
  etat.pc.outilsPlusTard = { version: '', empreintes: {} };
  etat.pc.firehouse.simule = false;
  etat.profilOuvert = { id: 'seb' };
  canape = false;
  enPartie = false;
  versionFrogtend = '0.257.0';
  pile.dialogues = [];
});

describe('au démarrage', () => {
  it('UNE fenêtre ; un oui : le dossier réglé APRÈS le oui, puis tout s’installe sans autre question', async () => {
    const m = await import('./outils.svelte');
    reglerPc.mockImplementation(async (cle: string, v: unknown) => {
      // Le dossier n'est jamais réglé avant la réponse.
      if (cle === 'dossierOutils') expect(confirmer).toHaveBeenCalledTimes(1);
      (etat.pc as Record<string, unknown>)[cle] = v;
    });
    await m.outilsAuDemarrage();
    expect(confirmer).toHaveBeenCalledTimes(1);
    const [titre, o] = confirmer.mock.calls[0] as [string, { message: string; libelleValider: string; libelleAnnuler: string; focusAnnuler: boolean }];
    expect(titre).toBe('🧰 Des outils utiles pour tes jeux');
    expect(o.message).toContain('E:\\Frogtend\\Outils');
    expect(o.libelleValider).toBe('⬇ Tout installer (40 Mo)');
    expect(o.libelleAnnuler).toBe('Plus tard');
    expect(o.focusAnnuler).toBe(false);
    expect(dossierJeuxRefus).toHaveBeenCalledWith('E:\\Frogtend\\Outils', 'outils');
    expect(etat.pc.dossierOutils).toBe('E:\\Frogtend\\Outils');
    expect(silencieux).toHaveBeenCalledTimes(1);
    expect(silencieux.mock.calls[0].slice(0, 3)).toEqual(['cheatengine', 'Cheat Engine', 'E:\\Frogtend\\Outils']);
    expect(String(silencieux.mock.calls[0][3])).toContain('Outil 1 sur 1 : Cheat Engine');
    expect(informer).not.toHaveBeenCalled();
    expect(m.lotOutils.enCours).toBe(false);
    // Une fois par session.
    await m.outilsAuDemarrage();
    expect(confirmer).toHaveBeenCalledTimes(1);
  });

  it('rien du tout : hors ligne (rien de servi), mode simulé, au canapé, pendant une partie — et rien n’est noté', async () => {
    for (const cas of ['horsLigne', 'simule', 'canape', 'partie'] as const) {
      vi.resetModules();
      servi = cas === 'horsLigne' ? null : { version: '7.7', taille: 10, sha256: SHA, programme: 'x.exe', par_firehouse: true };
      etat.pc.firehouse.simule = cas === 'simule';
      canape = cas === 'canape';
      enPartie = cas === 'partie';
      const m = await import('./outils.svelte');
      await m.outilsAuDemarrage();
      expect(confirmer, cas).not.toHaveBeenCalled();
      expect(informer, cas).not.toHaveBeenCalled();
      expect(reglerPc, cas).not.toHaveBeenCalled();
    }
  });

  it('un dossier refusé (ex. dans le dossier du programme) : rien n’est proposé au démarrage, sans message', async () => {
    dossierJeuxRefus.mockImplementation(async () => '« … » est dans le dossier du programme Frogtend');
    const m = await import('./outils.svelte');
    await m.outilsAuDemarrage();
    expect(confirmer).not.toHaveBeenCalled();
    expect(informer).not.toHaveBeenCalled();
  });

  it('« Plus tard » : retenu avec la version de Frogtend ; reproposé seulement après une nouvelle version ET du nouveau', async () => {
    confirmer.mockImplementation(async () => false);
    let m = await import('./outils.svelte');
    await m.outilsAuDemarrage();
    expect(silencieux).not.toHaveBeenCalled();
    expect(etat.pc.dossierOutils).toBe('');
    expect(etat.pc.outilsPlusTard).toEqual({ version: '0.257.0', empreintes: { cheatengine: SHA } });
    // Session suivante, même version : rien.
    vi.resetModules();
    m = await import('./outils.svelte');
    await m.outilsAuDemarrage();
    expect(confirmer).toHaveBeenCalledTimes(1);
    // Nouvelle version de Frogtend, outil installé entre-temps avec ce même paquet : rien de nouveau.
    installes = [{ id: 'cheatengine', nom: 'Cheat Engine', version: '7.7.0.10621', par_frogtend: true, sha256: SHA, dossier: '', programme: '', installe_le: '' }];
    versionFrogtend = '0.258.0';
    vi.resetModules();
    m = await import('./outils.svelte');
    await m.outilsAuDemarrage();
    expect(confirmer).toHaveBeenCalledTimes(1);
    // Nouvelle version de Frogtend et paquet republié : reproposé.
    servi = { ...servi, sha256: 'b'.repeat(64) };
    vi.resetModules();
    m = await import('./outils.svelte');
    await m.outilsAuDemarrage();
    expect(confirmer).toHaveBeenCalledTimes(2);
    expect(String((confirmer.mock.calls[1][1] as { message: string }).message)).toContain('version corrigée par Firehouse');
  });

  it('un échec : UN seul compte rendu à la fin, en mots simples (outil ouvert : jamais fermé de force)', async () => {
    silencieux.mockImplementation(async () => ({ ok: false, motif: 'Cheat Engine est ouvert : ferme-le, puis recommence.' }));
    const m = await import('./outils.svelte');
    await m.outilsAuDemarrage();
    expect(informer).toHaveBeenCalledTimes(1);
    expect(String(informer.mock.calls[0][1])).toContain('ferme-le, puis réessaie');
    expect(toast).not.toHaveBeenCalled();
    expect(m.lotOutils.enCours).toBe(false);
  });

  it('pendant le lot, l’indicateur est levé (la mise à jour de Frogtend l’attend)', async () => {
    const m = await import('./outils.svelte');
    let pendant = false;
    silencieux.mockImplementation(async (id: string) => {
      pendant = m.lotOutils.enCours;
      return { ok: true, emulateur: { id } };
    });
    await m.outilsAuDemarrage();
    expect(pendant).toBe(true);
    expect(m.lotOutils.enCours).toBe(false);
  });
});

describe('à la demande (réglages, canapé, triches)', () => {
  it('au canapé : la même fenêtre, le focus d’office sur « Plus tard »', async () => {
    canape = true;
    confirmer.mockImplementation(async () => false);
    const m = await import('./outils.svelte');
    expect(await m.proposerOutils()).toBe(false);
    expect((confirmer.mock.calls[0][1] as { focusAnnuler: boolean }).focusAnnuler).toBe(true);
  });

  it('tout à jour, ou Firehouse injoignable : dit simplement', async () => {
    installes = [{ id: 'cheatengine', nom: 'Cheat Engine', version: '7.7.0.10621', par_frogtend: true, sha256: SHA, dossier: '', programme: '', installe_le: '' }];
    let m = await import('./outils.svelte');
    expect(await m.proposerOutils()).toBe(true);
    expect(String(informer.mock.calls[0][0])).toContain('à jour');
    servi = null;
    vi.resetModules();
    m = await import('./outils.svelte');
    expect(await m.proposerOutils()).toBe(false);
    expect(String(informer.mock.calls[1][0])).toContain('indisponibles');
    expect(confirmer).not.toHaveBeenCalled();
  });

  it('une mise à jour (installé sans empreinte) se fait à sa place, sans redemander de dossier', async () => {
    etat.pc.dossierOutils = 'F:\\Outils';
    installes = [{ id: 'cheatengine', nom: 'Cheat Engine', version: '7.7.0.10621', par_frogtend: true, dossier: '', programme: '', installe_le: '' }];
    const m = await import('./outils.svelte');
    expect(await m.proposerOutils()).toBe(true);
    expect(dossierJeuxRefus).not.toHaveBeenCalled();
    expect((confirmer.mock.calls[0][1] as { libelleValider: string }).libelleValider).toBe('⬆ Tout mettre à jour (40 Mo)');
    expect(silencieux.mock.calls[0][2]).toBe('F:\\Outils');
    // L'empreinte de l'accord est transmise au cœur.
    expect(silencieux.mock.calls[0][6]).toBe(SHA);
  });

  it('une mise à jour sans dossier des outils réglé : le dossier proposé d’office, réglé après le oui', async () => {
    installes = [{ id: 'cheatengine', nom: 'Cheat Engine', version: '7.7.0.10621', par_frogtend: true, dossier: '', programme: '', installe_le: '' }];
    const m = await import('./outils.svelte');
    expect(await m.proposerOutils()).toBe(true);
    expect(dossierJeuxRefus).toHaveBeenCalledWith('E:\\Frogtend\\Outils', 'outils');
    expect(silencieux.mock.calls[0][2]).toBe('E:\\Frogtend\\Outils');
    expect(etat.pc.dossierOutils).toBe('E:\\Frogtend\\Outils');
  });
});

describe('« Plus tard » (revue du 08/12)', () => {
  it('à la demande : rien n’est retenu', async () => {
    confirmer.mockImplementation(async () => false);
    const m = await import('./outils.svelte');
    await m.proposerOutils();
    expect(reglerPc).not.toHaveBeenCalledWith('outilsPlusTard', expect.anything());
  });

  it('version de Frogtend illisible : rien n’est retenu au démarrage', async () => {
    versionFrogtend = '';
    confirmer.mockImplementation(async () => false);
    const m = await import('./outils.svelte');
    await m.outilsAuDemarrage();
    expect(confirmer).toHaveBeenCalledTimes(1);
    expect(reglerPc).not.toHaveBeenCalledWith('outilsPlusTard', expect.anything());
  });

  it('un oui efface un ancien « Plus tard »', async () => {
    etat.pc.outilsPlusTard = { version: '0.200.0', empreintes: { cheatengine: 'a'.repeat(64) } };
    const m = await import('./outils.svelte');
    await m.proposerOutils();
    expect(etat.pc.outilsPlusTard).toEqual({ version: '', empreintes: {} });
  });
});

describe('le démarrage et le bouton en même temps (revue du 08/12)', () => {
  it('une réponse déjà donnée à la demande pendant l’attente : la fenêtre du démarrage ne s’ouvre pas', async () => {
    const m = await import('./outils.svelte');
    pile.dialogues = [{}];
    const demarrage = m.outilsAuDemarrage();
    await new Promise((r) => setTimeout(r, 20));
    confirmer.mockImplementation(async () => false);
    await m.proposerOutils();
    pile.dialogues = [];
    await demarrage;
    expect(confirmer).toHaveBeenCalledTimes(1);
  });

  it('un lot lancé, un autre profil ouvert, ou plus rien à proposer pendant l’attente : rien ne s’ouvre', async () => {
    for (const cas of ['lot', 'profil', 'installe'] as const) {
      vi.resetModules();
      confirmer.mockClear();
      const m = await import('./outils.svelte');
      pile.dialogues = [{}];
      const demarrage = m.outilsAuDemarrage();
      await new Promise((r) => setTimeout(r, 20));
      if (cas === 'lot') m.lotOutils.enCours = true;
      if (cas === 'profil') etat.profilOuvert = { id: 'autre' };
      if (cas === 'installe') installes = [{ id: 'cheatengine', nom: 'Cheat Engine', version: '7.7.0.10621', par_frogtend: true, sha256: SHA, dossier: '', programme: '', installe_le: '' }];
      pile.dialogues = [];
      await demarrage;
      expect(confirmer, cas).not.toHaveBeenCalled();
      m.lotOutils.enCours = false;
      etat.profilOuvert = { id: 'seb' };
      installes = [];
    }
  });

  it('un double clic sur « 🧰 Installer les outils » n’ouvre qu’une fenêtre', async () => {
    const m = await import('./outils.svelte');
    const [a, b] = await Promise.all([m.installerLesOutils(), m.installerLesOutils()]);
    expect(b).toBeNull();
    expect(a).toBe(true);
    expect(confirmer).toHaveBeenCalledTimes(1);
    expect(m.boutonOutils.occupe).toBe(false);
  });
});
