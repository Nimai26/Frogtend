// Seb 05/12 : le suivi des installations Epic et Steam — la source d'état unique (événement du cœur), les libellés
// (environ / estimation pour Epic, vrai pourcentage pour Steam, à l'arrêt, en attente de la fenêtre du lanceur, finie),
// la fin (carte « ✅ Installé, mise à jour… » pendant la relecture, puis le toast), « Voir dans le lanceur » au lieu
// d'une 2e installation, l'activité (fenêtre cachée, partie) et l'oubli au changement de profil.
import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { InstallationBoutique } from '$lib/api';

const ecoutes = new Map<string, (e: { payload: unknown }) => void>();
vi.mock('@tauri-apps/api/core', () => ({ isTauri: () => true }));
vi.mock('@tauri-apps/api/event', () => ({
  listen: async (nom: string, f: (e: { payload: unknown }) => void) => {
    ecoutes.set(nom, f);
    return () => ecoutes.delete(nom);
  },
}));
const appels: string[] = [];
let etatCoeur: InstallationBoutique[] = [];
const api = {
  installationsBoutiquesSuivre: vi.fn(async (b: string, c: string, t: string) => void appels.push(`suivre ${b} ${c} ${t}`)),
  installationsBoutiquesChercher: vi.fn(async () => void appels.push('chercher')),
  installationsBoutiquesActif: vi.fn(async (a: boolean) => void appels.push(`actif ${a}`)),
  installationsBoutiquesOublier: vi.fn(async () => void appels.push('oublier')),
  installationsBoutiquesEtat: vi.fn(async () => etatCoeur),
  boutiqueOuvrir: vi.fn(async (b: string, c: string, a: string) => void appels.push(`ouvrir ${b} ${c} ${a}`)),
  boutiquesRelirePc: vi.fn(async (_p?: boolean) => void appels.push('relire')),
  steamJeux: vi.fn(async () => void appels.push('steam')),
};
vi.mock('$lib/api', async (original) => ({ ...(await original<typeof import('$lib/api')>()), api }));
const toast = vi.fn((..._a: unknown[]) => 0);
vi.mock('$lib/dialogues/fenetres.svelte', () => ({ toast: (...a: unknown[]) => toast(...a) }));
vi.mock('$lib/dialogues/messages', () => ({ motifDuRefus: () => 'Epic Games est absent' }));
const etatFaux = { profilOuvert: { id: 'seb' } as { id: string } | null, profil: { boutiquesPc: { auto: true, possedes: 'oui' } } };
vi.mock('$lib/etat.svelte', () => ({ etat: etatFaux }));
const partieFausse = { enJeu: null as number | null };
vi.mock('$lib/ludotheque/jeu.svelte', () => ({ partie: partieFausse }));
vi.mock('$lib/ludotheque/ludotheque.svelte', () => ({
  rechargerListe: async () => void appels.push('liste'),
  rechargerPlateformes: async () => void appels.push('plateformes'),
}));
vi.mock('$lib/ludotheque/telechargements.svelte', () => ({ rechargerJeuxDuPc: async () => void appels.push('jeux-pc') }));

const m = await import('./installations-boutiques.svelte');
const laisser = () => new Promise((ok) => setTimeout(ok, 0));

const epic = (o: Partial<InstallationBoutique> = {}): InstallationBoutique => ({
  boutique: 'epic',
  cle: 'Flour',
  titre: 'Skyrim Special Edition',
  fait: 12.6 * 1024 ** 3,
  total: 30 * 1024 ** 3,
  pourcent: 42,
  estimation: true,
  arret: false,
  sans_pourcentage: false,
  attente: false,
  ...o,
});
const steam = (o: Partial<InstallationBoutique> = {}): InstallationBoutique =>
  epic({ boutique: 'steam', cle: '620', titre: 'Portal 2', estimation: false, ...o });
const carteEpic = { source: 'epic', boutique: 'epic', cle_boutique: 'epic_Flour', installe: false };

beforeEach(() => {
  appels.length = 0;
  toast.mockClear();
  m.installBoutiques.liste = {};
  m.installBoutiques.finissant = {};
  etatFaux.profilOuvert = { id: 'seb' };
  etatFaux.profil.boutiquesPc.auto = true;
  partieFausse.enJeu = null;
  etatCoeur = [];
});

describe('clés et cartes', () => {
  it('la clé de suivi retire le préfixe de la carte, seulement pour Epic et Steam', () => {
    expect(m.cleSuivi('epic', 'epic_Flour')).toBe('epic:Flour');
    expect(m.cleSuivi('steam', 'steam_620')).toBe('steam:620');
    expect(m.cleSuivi('steam', '620')).toBe('steam:620');
    expect(m.cleSuivi('gog', '123')).toBeNull();
    expect(m.cleSuivi('epic', '')).toBeNull();
  });

  it('une carte de la ludothèque trouve son installation ; une carte installée ou d’une autre source, jamais', () => {
    m.appliquer({ en_cours: [epic(), steam()], finies: [] });
    expect(m.installationDe(carteEpic)?.pourcent).toBe(42);
    expect(m.installationDe({ source: 'steam', boutique: 'steam', cle_boutique: '620', installe: false })?.titre).toBe('Portal 2');
    expect(m.installationDe({ ...carteEpic, installe: true })).toBeNull();
    expect(m.installationDe({ ...carteEpic, source: 'galaxy' })).toBeNull();
    // Taodbox : la carte « à installer » porte « steam_<appid> ».
    expect(m.installationCarte({ boutique: 'steam', cle: 'steam_620' })?.cle).toBe('620');
    expect(m.installationCarte({ boutique: 'gog', cle: '620' })).toBeNull();
  });
});

describe('libellés', () => {
  it('Epic : une estimation, avec « environ »', () => {
    expect(m.libellesInstallation(epic())).toEqual({ etat: '⬇ Epic installe le jeu : environ 42 %', detail: '12,6 Go sur 30 Go (estimation)', barre: true });
    expect(m.pastilleInstallation(epic())).toBe('⬇ ~42 %');
  });
  it('Steam : un vrai pourcentage', () => {
    expect(m.libellesInstallation(steam())).toEqual({ etat: '⬇ Steam installe le jeu : 42 %', detail: '12,6 Go sur 30 Go', barre: true });
    expect(m.pastilleInstallation(steam())).toBe('⬇ 42 %');
  });
  it('Steam sans total de morceaux : il télécharge, sans pourcentage ni barre', () => {
    const s = steam({ sans_pourcentage: true, pourcent: 0, fait: 0, estimation: false });
    expect(m.libellesInstallation(s)).toEqual({ etat: '⬇ Steam télécharge le jeu…', detail: '30 Go à télécharger', barre: false });
    expect(m.libellesInstallation({ ...s, total: 0 }).detail).toBe('');
    expect(m.pastilleInstallation(s)).toBe('⬇ Téléchargement…');
    expect(m.libellesInstallation({ ...s, arret: true })).toEqual({ etat: '⏸ L’installation ne bouge plus depuis une minute', detail: 'Elle est peut-être en pause dans Steam.', barre: false });
    expect(m.pastilleInstallation({ ...s, arret: true })).toBe('⏸ En pause ?');
  });
  it('à l’arrêt depuis une minute : peut-être en pause dans le lanceur', () => {
    expect(m.libellesInstallation(epic({ arret: true }))).toEqual({ etat: '⏸ L’installation ne bouge plus depuis une minute', detail: 'Elle est peut-être en pause dans Epic Games.', barre: true });
    expect(m.libellesInstallation(steam({ arret: true })).detail).toBe('Elle est peut-être en pause dans Steam.');
    expect(m.pastilleInstallation(steam({ arret: true }))).toBe('⏸ En pause ?');
  });
  it('en attente de la fenêtre du lanceur : pas de pourcentage, pas de barre', () => {
    expect(m.libellesInstallation(epic({ attente: true }))).toEqual({ etat: '⏳ Epic Games s’ouvre : valide l’installation dans sa fenêtre', detail: '', barre: false });
    expect(m.libellesInstallation(steam({ attente: true })).etat).toBe('⏳ Steam s’ouvre : valide l’installation dans sa fenêtre');
    expect(m.pastilleInstallation(steam({ attente: true }))).toBe('⏳ À valider');
  });
  it('les messages de fin et du canapé', () => {
    expect(m.messageFin('Portal 2')).toBe('✅ « Portal 2 » est installé : ▶ Jouer.');
    expect(m.messageVoirCanape('epic')).toContain('Epic Games s’ouvre');
  });
});

describe('suivi', () => {
  it('démarre : écoute, envoie l’activité, relit l’état puis cherche les installations en cours', async () => {
    etatCoeur = [steam()];
    await m.demarrerSuiviInstallations();
    expect(ecoutes.has('installations-boutiques')).toBe(true);
    expect(appels).toEqual(['actif true', 'chercher']);
    expect(Object.keys(m.installBoutiques.liste)).toEqual(['steam:620']);
    m.arreterSuiviInstallations();
  });

  it('une installation finie : « ✅ Installé, mise à jour… » pendant la relecture (jamais « Installer »), PUIS le toast', async () => {
    await m.demarrerSuiviInstallations();
    m.appliquer({ en_cours: [epic()], finies: [] });
    const finiesAvant = m.installBoutiques.finies;
    appels.length = 0;
    let pendant: ReturnType<typeof m.installationDe> = null;
    api.boutiquesRelirePc.mockImplementationOnce(async () => {
      pendant = m.installationDe(carteEpic);
      appels.push('relire');
    });
    ecoutes.get('installations-boutiques')!({ payload: { en_cours: [], finies: [{ boutique: 'epic', cle: 'Flour', titre: 'Skyrim' }] } });
    expect(m.installationDe(carteEpic)?.finie).toBe(true);
    await laisser();
    await laisser();
    expect(pendant).toMatchObject({ finie: true });
    expect(m.libellesInstallation(pendant!)).toEqual({ etat: '✅ Installé, mise à jour…', detail: '', barre: false });
    expect(m.pastilleInstallation(pendant!)).toBe('✅ Installé');
    expect(appels).toEqual(['relire', 'jeux-pc', 'liste', 'plateformes']);
    expect(toast).toHaveBeenCalledWith('✅ « Skyrim » est installé : ▶ Jouer.');
    expect(m.installBoutiques.finies).toBe(finiesAvant + 1);
    expect(m.installBoutiques.finissant).toEqual({});
    m.arreterSuiviInstallations();
  });

  it('une fin relit les boutiques même quand leur relecture automatique est coupée', async () => {
    etatFaux.profil.boutiquesPc.auto = false;
    await m.demarrerSuiviInstallations();
    appels.length = 0;
    ecoutes.get('installations-boutiques')!({ payload: { en_cours: [], finies: [{ boutique: 'epic', cle: 'Flour', titre: 'Skyrim' }] } });
    await laisser();
    await laisser();
    expect(appels[0]).toBe('relire');
    expect(appels).not.toContain('steam');
    m.arreterSuiviInstallations();
  });

  it('pendant une partie : la carte devient jouable, mais aucun toast', async () => {
    partieFausse.enJeu = 12;
    await m.demarrerSuiviInstallations();
    ecoutes.get('installations-boutiques')!({ payload: { en_cours: [], finies: [{ boutique: 'steam', cle: '620', titre: 'Portal 2' }] } });
    await laisser();
    await laisser();
    expect(appels).toContain('liste');
    expect(toast).not.toHaveBeenCalled();
    m.arreterSuiviInstallations();
  });

  it('une fin arrivée après un changement de profil ne relit rien pour l’autre profil', async () => {
    await m.demarrerSuiviInstallations();
    const finiesAvant = m.installBoutiques.finies;
    appels.length = 0;
    const f = ecoutes.get('installations-boutiques')!;
    api.boutiquesRelirePc.mockImplementationOnce(async () => {
      etatFaux.profilOuvert = { id: 'autre' };
    });
    f({ payload: { en_cours: [], finies: [{ boutique: 'epic', cle: 'Flour', titre: 'Skyrim' }] } });
    await laisser();
    await laisser();
    expect(appels).not.toContain('liste');
    expect(toast).not.toHaveBeenCalled();
    expect(m.installBoutiques.finies).toBe(finiesAvant);
    m.arreterSuiviInstallations();
  });

  it('un état arrivé pour l’ancien profil n’est plus appliqué', async () => {
    await m.demarrerSuiviInstallations();
    const f = ecoutes.get('installations-boutiques')!;
    m.arreterSuiviInstallations();
    f({ payload: { en_cours: [epic()], finies: [] } });
    expect(m.installBoutiques.liste).toEqual({});
  });

  it('suivre après « ⬇ Installer » : la carte passe aussitôt en attente ; seulement Epic et Steam', async () => {
    await m.suivreInstallation('epic', 'epic_Flour', 'Skyrim');
    await m.suivreInstallation('gog', '123', 'Witcher');
    expect(appels).toEqual(['suivre epic epic_Flour Skyrim']);
    expect(m.installationDe(carteEpic)).toMatchObject({ attente: true, cle: 'Flour', titre: 'Skyrim' });
    expect(m.installationCarte({ boutique: 'gog', cle: '123' })).toBeNull();
  });

  it('voir dans le lanceur : l’action « voir », jamais « installer » ; une erreur est dite', async () => {
    await m.voirDansLeLanceur(epic());
    expect(appels).toEqual(['ouvrir epic Flour voir']);
    api.boutiqueOuvrir.mockRejectedValueOnce(new Error('absent'));
    await m.voirDansLeLanceur(steam());
    expect(toast).toHaveBeenCalledWith('Epic Games est absent', 'erreur');
  });

  it('pendant une partie, le suivi se tait ; il reprend à la fin', async () => {
    await m.demarrerSuiviInstallations();
    appels.length = 0;
    m.reglerPartieInstallations(true);
    m.reglerPartieInstallations(true);
    m.reglerPartieInstallations(false);
    expect(appels).toEqual(['actif false', 'actif true']);
    m.arreterSuiviInstallations();
  });

  it('changement de profil : tout est oublié, dans le cœur aussi', async () => {
    await m.demarrerSuiviInstallations();
    m.appliquer({ en_cours: [epic()], finies: [{ boutique: 'steam', cle: '620', titre: 'Portal 2' }] });
    appels.length = 0;
    m.arreterSuiviInstallations();
    expect(m.installBoutiques.liste).toEqual({});
    expect(m.installBoutiques.finissant).toEqual({});
    expect(appels).toEqual(['oublier']);
    expect(ecoutes.has('installations-boutiques')).toBe(false);
  });
});
