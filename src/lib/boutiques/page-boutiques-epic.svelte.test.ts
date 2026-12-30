// 0.281.0 (relecture UI, I1 / m7) : le bloc Epic de 🛒 Boutiques MONTÉ (vrai DOM) — pendant une obtention Epic, une
// vérification cachée ou « Me reconnecter », « Se connecter », « Confirmer mon compte Epic » et « Changer de compte »
// attendent (aria-disabled, et un clic ne fait rien) ; la ligne annoncée (role=status) est toujours là et dit l'attente.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import { tick } from 'svelte';

const { f } = vi.hoisted(() => ({
  f: {
    connexion: vi.fn(async (_o: number) => {}),
    verifier: vi.fn(async (_p: boolean): Promise<unknown> => ({ connecte: null, retenue: null, confirmable: false })),
    confirmable: vi.fn(async (_p: string, _q: boolean): Promise<boolean | null> => null),
    toast: vi.fn(),
    // m5 : la liste d'Epic (un jeu par défaut) et l'obtention d'un jeu.
    liste: vi.fn((): unknown[] => [{ boutique: 'epic', slug: 'jeu-a', titre: 'Jeu A', fin: '2026-12-31', image: null, obtenu: false }]),
    obtenirEpic: vi.fn(async (_s: string, _p: string, _d: boolean): Promise<unknown> => ({ etat: 'obtenu' })),
  },
}));
const gratuitsProfil = $state({
  auto: true,
  psplus: false,
  gog: false,
  connectes: { epic: false, gog: false, prime: false, psplus: false } as Record<string, boolean>,
  suspendus: { epic: false, psplus: false, gog: false } as Record<string, boolean>,
  essais: {} as Record<string, number>,
});

vi.mock('$lib/api', async (original) => ({
  ...(await original<typeof import('$lib/api')>()),
  api: {
    gratuitsListe: async () => f.liste(),
    gratuitsObtenirEpic: (s: string, p: string, d: boolean) => f.obtenirEpic(s, p, d),
    gratuitsConnexionEpic: (o: number) => f.connexion(o),
    gratuitsVerifierEpic: (p: boolean) => f.verifier(p),
    gratuitsEpicConfirmable: (p: string, q: boolean) => f.confirmable(p, q),
    passageOccupe: async () => null,
  },
}));
vi.mock('$lib/etat.svelte', () => ({
  etat: {
    profilOuvert: { id: 'seb' },
    pc: { firehouse: { simule: false } },
    profil: {
      get gratuits() {
        return gratuitsProfil;
      },
      boutiquesPc: { auto: false },
    },
  },
  reglerProfil: vi.fn(async () => {}),
}));
vi.mock('$lib/dialogues/fenetres.svelte', () => ({ toast: (...a: unknown[]) => f.toast(...a), fermerToast: () => {}, confirmer: async () => false, informer: async () => {} }));
vi.mock('@tauri-apps/api/core', async (original) => ({ ...(await original<typeof import('@tauri-apps/api/core')>()), isTauri: () => true }));
vi.mock('@tauri-apps/api/event', () => ({ listen: async () => () => {} }));
vi.mock('$lib/taodbox/canape', () => ({ auCanape: () => false }));
// Les autres blocs de la page : vides (ce test ne regarde que le bloc Epic).
vi.mock('$lib/boutiques/BlocAmazonLuna.svelte', () => ({ default: () => {} }));
vi.mock('$lib/boutiques/galaxy.svelte', () => ({ galaxy: { jeux: [], installe: false, enCours: false }, importerGalaxy: vi.fn(), lireGalaxy: vi.fn(), nomPlateforme: () => '', ouvrirDansGalaxy: vi.fn() }));
vi.mock('$lib/boutiques/steam.svelte', () => ({
  steam: { jeux: [], etat: null, oubliEnCours: false, connexionEnCours: false, alerte: null, erreur: null, erreurProfil: null },
  connecteASteam: () => false,
  connexionSteam: vi.fn(),
  connexionSteamExpiree: () => false,
  importerSteam: vi.fn(),
  importSteamEnCours: () => false,
  libelleCompteSecours: () => '',
  lireSteam: vi.fn(),
  mettreAJourSteam: vi.fn(),
  oublierSteam: vi.fn(),
  ouvrirDansSteam: vi.fn(),
}));
vi.mock('$lib/boutiques/boutiques-pc.svelte', () => ({ boutiquesPc: { enCours: false, etats: [], erreur: null }, lireEtatsPc: vi.fn(), relireMaintenant: vi.fn() }));
vi.mock('$lib/boutiques/gog.svelte', () => ({
  gog: { etat: null, connexionEnCours: false, oubliEnCours: false, ajoutEnCours: false, erreur: null, erreurProfil: null },
  ajouterCompteGog: vi.fn(),
  connecteAGog: () => false,
  connexionGog: vi.fn(),
  connexionGogExpiree: () => false,
  gogOccupe: () => false,
  importGogEnCours: () => false,
  comptesGogAffiches: () => [],
  etatLectureCompteGog: () => null,
  ligneCompteGog: () => '',
  nombreDeJeux: () => '',
  lireGog: vi.fn(),
  listeGogPartielle: () => false,
  MESSAGE_GALAXY_AUTRE_COMPTE: '',
  MESSAGE_GOG_PARTIEL: '',
  mettreAJourGog: vi.fn(),
  oublierCompteGog: vi.fn(),
}));

import Page from '../../routes/boutiques/+page.svelte';
// Le MÊME module que la page (`$lib/...`) : un chemin relatif peut en charger une 2e instance (casse du lecteur).
import { gratuits, oublierVerificationsEpic } from '$lib/boutiques/gratuits.svelte';

async function attendre() {
  for (let i = 0; i < 8; i++) {
    await tick();
    await Promise.resolve();
  }
}

const bouton = (nom: RegExp) => screen.getByRole('button', { name: nom });

beforeEach(() => {
  oublierVerificationsEpic();
  Object.assign(gratuits, {
    enCours: null,
    toutEpic: false,
    verificationEpic: null,
    reconnexionEpic: null,
    epicExpiree: null,
    epicConfirmable: null,
    epicRetenue: null,
    confirmationEpic: null,
    causeConfirmationEpic: null,
    reussiteConfirmationEpic: null,
  });
  gratuitsProfil.connectes.epic = false;
  f.connexion.mockClear();
  f.toast.mockClear();
  f.verifier.mockReset().mockResolvedValue({ connecte: null, retenue: null, confirmable: false });
  f.confirmable.mockReset().mockResolvedValue(null);
  f.liste.mockReset().mockImplementation(() => [{ boutique: 'epic', slug: 'jeu-a', titre: 'Jeu A', fin: '2026-12-31', image: null, obtenu: false }]);
  f.obtenirEpic.mockReset().mockResolvedValue({ etat: 'obtenu' });
});
afterEach(() => cleanup());

describe('le bloc Epic monté (I1)', () => {
  it('pendant une obtention : « Se connecter à Epic » attend (aria-disabled) et un clic ne fait rien ; libre ensuite', async () => {
    render(Page);
    await attendre();
    const se = bouton(/Se connecter à Epic/);
    expect(se.getAttribute('aria-disabled')).toBe('false');
    gratuits.enCours = 'jeu-a';
    await attendre();
    expect(se.getAttribute('aria-disabled')).toBe('true');
    expect(bouton(/Tout obtenir/).getAttribute('aria-disabled')).toBe('true');
    await fireEvent.click(se);
    await attendre();
    expect(f.connexion).not.toHaveBeenCalled();
    gratuits.enCours = null;
    gratuits.toutEpic = true;
    await attendre();
    expect(se.getAttribute('aria-disabled')).toBe('true');
    await fireEvent.click(se);
    gratuits.toutEpic = false;
    await attendre();
    expect(f.connexion).not.toHaveBeenCalled();
    expect(se.getAttribute('aria-disabled')).toBe('false');
    await fireEvent.click(se);
    await attendre();
    expect(f.connexion).toHaveBeenCalledTimes(1);
  });

  it('« Confirmer mon compte Epic » et « Changer de compte » attendent aussi ; jamais `disabled` (le focus reste)', async () => {
    gratuits.epicExpiree = 'seb';
    gratuits.epicConfirmable = { profil: 'seb', valeur: true };
    render(Page);
    await attendre();
    const confirmer = bouton(/Confirmer mon compte Epic/);
    confirmer.focus();
    gratuits.enCours = 'jeu-a';
    await attendre();
    expect(confirmer.getAttribute('aria-disabled')).toBe('true');
    expect(confirmer.hasAttribute('disabled')).toBe(false);
    expect(document.activeElement).toBe(confirmer);
    await fireEvent.click(confirmer);
    await attendre();
    expect(f.connexion).not.toHaveBeenCalled();
    gratuits.enCours = null;
    gratuits.epicExpiree = null;
    gratuits.epicConfirmable = null;
    gratuitsProfil.connectes.epic = true;
    gratuits.reconnexionEpic = 'seb';
    await attendre();
    const changer = bouton(/Changer de compte/);
    expect(changer.getAttribute('aria-disabled')).toBe('true');
    await fireEvent.click(changer);
    await attendre();
    expect(f.connexion).not.toHaveBeenCalled();
  });

  it('pendant la vérification cachée : les boutons attendent, et la ligne annoncée (toujours là) le dit', async () => {
    render(Page);
    await attendre();
    const statut = screen.getByRole('status');
    expect(statut.textContent).toBe('');
    gratuits.verificationEpic = 'seb';
    gratuits.enCours = 'jeu-a';
    await attendre();
    expect(screen.getByRole('status')).toBe(statut);
    expect(statut.textContent).toBe('⏳ Frogtend vérifie ton compte Epic (30 secondes au plus), puis il obtient « Jeu A » tout seul.');
    expect(bouton(/Vérification du compte/).getAttribute('aria-disabled')).toBe('true');
    expect(bouton(/Se connecter à Epic/).getAttribute('aria-disabled')).toBe('true');
    gratuits.verificationEpic = null;
    await attendre();
    expect(bouton(/En cours/)).toBeTruthy();
    gratuits.enCours = null;
    gratuits.epicExpiree = 'seb';
    await attendre();
    expect(screen.getByRole('status')).toBe(statut);
    expect(statut.textContent).toContain('Ta connexion à Epic a expiré');
  });
});

describe('0.282.0 : la confirmation automatique du compte, montée', () => {
  it('pendant elle : la ligne ⏳ dans la région annoncée, et les boutons d’Epic attendent (aria-disabled, un clic ne fait rien)', async () => {
    gratuits.epicExpiree = 'seb';
    gratuits.epicConfirmable = { profil: 'seb', valeur: true };
    render(Page);
    await attendre();
    const statut = screen.getByRole('status');
    gratuits.confirmationEpic = 'seb';
    await attendre();
    expect(screen.getByRole('status')).toBe(statut);
    expect(statut.textContent).toBe('⏳ Frogtend confirme ton compte Epic (deux minutes au plus).');
    for (const nom of [/Confirmer mon compte Epic/, /Tout obtenir/, /Obtenir$/]) {
      const b = bouton(nom);
      expect(b.getAttribute('aria-disabled'), String(nom)).toBe('true');
      expect(b.hasAttribute('disabled')).toBe(false);
      await fireEvent.click(b);
    }
    await attendre();
    expect(f.connexion).not.toHaveBeenCalled();
    // Un autre profil : rien ne se dit, rien n'attend.
    gratuits.confirmationEpic = 'flip';
    await attendre();
    expect(statut.textContent).not.toContain('⏳');
    expect(bouton(/Confirmer mon compte Epic/).getAttribute('aria-disabled')).toBe('false');
  });

  it('U1 : les boutons des trois états attendent aussi (« Se connecter », « Changer de compte ») ; « Me reconnecter » n’est pas montré', async () => {
    gratuits.confirmationEpic = 'seb';
    render(Page);
    await attendre();
    // Déconnecté (aucun état vu) : « Se connecter ».
    const connecter = bouton(/Se connecter à Epic/);
    expect(connecter.getAttribute('aria-disabled')).toBe('true');
    await fireEvent.click(connecter);
    // Connecté sans « Se souvenir de moi » : « Changer de compte » ; « Me reconnecter » caché pendant la confirmation.
    gratuitsProfil.connectes.epic = true;
    gratuits.epicRetenue = { profil: 'seb', retenue: false };
    await attendre();
    const changer = bouton(/Changer de compte/);
    expect(changer.getAttribute('aria-disabled')).toBe('true');
    await fireEvent.click(changer);
    expect(screen.queryByRole('button', { name: /Me reconnecter/ })).toBe(null);
    await attendre();
    expect(f.connexion).not.toHaveBeenCalled();
    // La confirmation finie : tout est libre, et « Me reconnecter » revient (libre).
    gratuits.confirmationEpic = null;
    await attendre();
    expect(bouton(/Changer de compte/).getAttribute('aria-disabled')).toBe('false');
    expect(bouton(/Me reconnecter/).getAttribute('aria-disabled')).toBe('false');
  });

  it('U1 : le focus sur « Confirmer », la confirmation réussit : le focus passe à « Changer de compte »', async () => {
    gratuits.epicExpiree = 'seb';
    gratuits.epicConfirmable = { profil: 'seb', valeur: true };
    render(Page);
    await attendre();
    bouton(/Confirmer mon compte Epic/).focus();
    gratuits.confirmationEpic = 'seb';
    await attendre();
    expect(document.activeElement?.textContent).toContain('Confirmer mon compte Epic');
    gratuits.confirmationEpic = null;
    gratuitsProfil.connectes.epic = true;
    gratuits.epicConfirmable = null;
    gratuits.epicExpiree = null;
    gratuits.reussiteConfirmationEpic = { profil: 'seb', quand: Date.now() };
    await attendre();
    expect(document.activeElement).toBe(bouton(/Changer de compte/));
  });

  it('après un échec : la phrase de sa cause ; après une réussite : la ligne discrète, hors de la région annoncée', async () => {
    gratuits.epicExpiree = 'seb';
    gratuits.epicConfirmable = { profil: 'seb', valeur: true };
    gratuits.causeConfirmationEpic = { profil: 'seb', cause: 'plusieurs_comptes' };
    render(Page);
    await attendre();
    expect(screen.getByRole('status').textContent).toBe('⚠ Epic propose plusieurs comptes. Clique « Confirmer mon compte Epic », puis clique sur le tien (sans mot de passe).');
    gratuits.causeConfirmationEpic = null;
    gratuits.epicExpiree = null;
    gratuits.epicConfirmable = null;
    gratuitsProfil.connectes.epic = true;
    gratuits.reussiteConfirmationEpic = { profil: 'seb', quand: Date.now() };
    await attendre();
    const ligne = screen.getByText(/Frogtend l’a fait tout seul\.$/);
    expect(ligne.textContent).toMatch(/^Epic a demandé de confirmer ton compte aujourd’hui à \d{1,2} h \d{2} : Frogtend l’a fait tout seul\.$/);
    expect(ligne.closest('[role="status"]')).toBe(null);
    // Celle d'un autre profil : jamais montrée.
    gratuits.reussiteConfirmationEpic = { profil: 'flip', quand: Date.now() };
    await attendre();
    expect(screen.queryByText(/Frogtend l’a fait tout seul/)).toBe(null);
  });

  // m5 (relecture de 0.281.0) : « Obtenir » réussi devient « ✅ Dans ta bibliothèque » ; le focus ne tombe jamais sur
  // le corps de la page.
  describe('m5 : le focus après « Obtenir »', () => {
    const deuxJeux = () => [
      { boutique: 'epic', slug: 'jeu-a', titre: 'Jeu A', fin: '2026-12-31', image: null, obtenu: false },
      { boutique: 'epic', slug: 'jeu-b', titre: 'Jeu B', fin: '2026-12-31', image: null, obtenu: false },
    ];
    const obtenirs = () => screen.getAllByRole('button', { name: /Obtenir$/ });

    it('le premier obtenu : le focus passe au « Obtenir » suivant', async () => {
      f.liste.mockImplementation(deuxJeux);
      render(Page);
      await attendre();
      const [a] = obtenirs();
      a.focus();
      await fireEvent.click(a);
      await attendre();
      expect(f.obtenirEpic).toHaveBeenCalledWith('jeu-a', 'seb', false);
      expect(a.isConnected).toBe(false);
      expect(screen.getAllByText('✅ Dans ta bibliothèque')).toHaveLength(1);
      expect(obtenirs()).toHaveLength(1);
      expect(document.activeElement).toBe(obtenirs()[0]);
    });

    it('le dernier obtenu : le focus passe à « 🎁 Tout obtenir »', async () => {
      render(Page);
      await attendre();
      const [a] = obtenirs();
      a.focus();
      await fireEvent.click(a);
      await attendre();
      expect(screen.queryAllByRole('button', { name: /Obtenir$/ })).toHaveLength(0);
      expect(document.activeElement).toBe(bouton(/Tout obtenir/));
    });

    it('un échec (le bouton reste) : le focus ne bouge pas', async () => {
      f.obtenirEpic.mockResolvedValue({ etat: 'erreur' });
      render(Page);
      await attendre();
      const [a] = obtenirs();
      a.focus();
      await fireEvent.click(a);
      await attendre();
      expect(a.isConnected).toBe(true);
      expect(document.activeElement).toBe(a);
    });
  });
});
