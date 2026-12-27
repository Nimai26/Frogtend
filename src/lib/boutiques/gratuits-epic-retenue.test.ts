// Lot LU2b-1 (Seb 22/12) : la connexion Epic « retenue » (« Se souvenir de moi ») — la phrase près de « ✅ Connecté à
// Epic » (présent → rien ; absent → alerte ; illisible → rien d'inquiétant), l'état gardé pour le SEUL profil ouvert,
// les messages de connexion (le conseil, le code d'Epic), la revérification à la fermeture de la fenêtre, et « Me
// reconnecter » (accord, déconnexion prouvée du navigateur du profil, puis page de connexion).
import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { VerificationEpic } from '$lib/api';

const { verifier, connexionEpicApi, deconnecter, toast, fermerToast, confirmer, regler, ecoutes, etatSimule, confirmableApi, releveApi } = vi.hoisted(() => ({
  verifier: vi.fn<() => Promise<VerificationEpic>>(),
  confirmableApi: vi.fn<(profil: string, programme: boolean) => Promise<boolean | null>>(),
  releveApi: vi.fn<(profil: string) => Promise<void>>(),
  connexionEpicApi: vi.fn<(ouverture: number) => Promise<void>>(),
  deconnecter: vi.fn<(profil: string) => Promise<boolean>>(),
  toast: vi.fn<(...a: unknown[]) => number>(),
  fermerToast: vi.fn(),
  confirmer: vi.fn<(...a: unknown[]) => Promise<boolean>>(),
  regler: vi.fn(),
  ecoutes: new Map<string, (e: { payload: unknown }) => void>(),
  etatSimule: {
    profilOuvert: { id: 'seb' } as { id: string } | null,
    pc: { firehouse: { simule: false } },
    profil: { gratuits: { connectes: { epic: true } as Record<string, boolean>, suspendus: { epic: false } as Record<string, boolean>, auto: false } },
  },
}));
vi.mock('$lib/api', () => ({
  api: {
    gratuitsVerifierEpic: () => verifier(),
    gratuitsConnexionEpic: (o: number) => connexionEpicApi(o),
    gratuitsDeconnecterEpic: (p: string) => deconnecter(p),
    gratuitsEpicConfirmable: (p: string, programme: boolean) => confirmableApi(p, programme),
    gratuitsReleveConfirmationEpic: (p: string) => releveApi(p),
  },
}));
vi.mock('$lib/etat.svelte', () => ({
  etat: etatSimule,
  reglerProfil: async (cle: string, v: boolean) => {
    regler(cle, v);
    etatSimule.profil.gratuits.connectes[cle.split('.').at(-1)!] = v;
  },
}));
vi.mock('$lib/dialogues/fenetres.svelte', () => ({
  toast: (...a: unknown[]) => toast(...a),
  fermerToast: (...a: unknown[]) => fermerToast(...a),
  confirmer: (...a: unknown[]) => confirmer(...a),
}));
vi.mock('@tauri-apps/api/core', () => ({ isTauri: () => true }));
vi.mock('@tauri-apps/api/event', () => ({
  listen: async (nom: string, f: (e: { payload: unknown }) => void) => {
    ecoutes.set(nom, f);
    return () => ecoutes.delete(nom);
  },
}));

import {
  confirmerCompteEpic,
  lireConfirmableEpic,
  MESSAGE_CONFIRMATION_EPIC,
  MESSAGE_EPIC_A_CONFIRMER,
  oublierVerificationsEpic,
  PHRASE_EPIC_A_CONFIRMER,
  PREFIXE_GARDE,
  SUFFIXE_REPRISE_EPIC,
  ACCORD_RECONNEXION_EPIC,
  alerteEpicNonRetenue,
  apresFermetureEpic,
  CONSEIL_SE_SOUVENIR_EPIC,
  connexionEpic,
  epicExpireeDuProfil,
  epicRetenueDuProfil,
  gratuits,
  MESSAGE_CONNEXION_EPIC,
  MESSAGE_DECONNEXION_EPIC_NON_PROUVEE,
  MESSAGE_OBTENTION_EPIC_EN_COURS,
  MESSAGE_RECONNEXION_EPIC_EN_COURS,
  MOTIF_EPIC_OCCUPE,
  obtenir,
  MESSAGE_SESSION_EPIC_PERDUE,
  PHRASE_EPIC_EXPIREE,
  PHRASE_EPIC_NON_RETENUE,
  etatEpic,
  etatEpicDuProfil,
  reconnecterEpic,
  reconnexionEpicEnCours,
  verifierEpic,
} from './gratuits.svelte';

let n = 0;
/** Un profil neuf par test : la vérification ne se fait qu'une fois par profil et par ouverture de Frogtend. */
function nouveauProfil(connecte = true) {
  const id = `profil-${++n}`;
  etatSimule.profilOuvert = { id };
  etatSimule.profil.gratuits.connectes.epic = connecte;
  return id;
}

/** Une promesse qu'on résout à la main (une attente pendant laquelle la personne change de profil). */
function differee<T>() {
  let resoudre!: (v: T) => void;
  const p = new Promise<T>((r) => (resoudre = r));
  return { p, resoudre };
}

beforeEach(() => {
  verifier.mockReset();
  connexionEpicApi.mockReset().mockResolvedValue(undefined);
  deconnecter.mockReset();
  toast.mockReset().mockReturnValue(42);
  fermerToast.mockReset();
  confirmer.mockReset();
  regler.mockReset();
  ecoutes.clear();
  gratuits.epicRetenue = null;
  gratuits.epicExpiree = null;
  gratuits.epicConfirmable = null;
  gratuits.enCours = null;
  gratuits.reconnexionEpic = null;
  confirmableApi.mockReset().mockResolvedValue(null);
  releveApi.mockReset().mockResolvedValue(undefined);
  etatSimule.profil.gratuits.suspendus.epic = false;
  etatSimule.profil.gratuits.auto = false;
  oublierVerificationsEpic();
});

describe('la phrase d’alerte Epic', () => {
  it('prévient seulement un compte connecté sans « Se souvenir de moi »', () => {
    expect(alerteEpicNonRetenue(true, false)).toBe(true);
    expect(alerteEpicNonRetenue(true, true)).toBe(false);
    // Illisible ou pas encore lu : rien d'inquiétant.
    expect(alerteEpicNonRetenue(true, null)).toBe(false);
    expect(alerteEpicNonRetenue(true, undefined)).toBe(false);
    expect(alerteEpicNonRetenue(false, false)).toBe(false);
  });

  it('non retenue, expirée, ou rien', () => {
    const e = (connecte: boolean, retenue: boolean | null, vuDeconnecte: boolean) => etatEpic({ connecte, retenue, vuDeconnecte, confirmable: null, suspendu: false });
    expect(e(true, false, false)).toEqual({ etat: 'connecte', phrase: PHRASE_EPIC_NON_RETENUE });
    expect(e(true, true, false)).toEqual({ etat: 'connecte', phrase: null });
    expect(e(true, null, false)).toEqual({ etat: 'connecte', phrase: null });
    expect(e(false, null, true)).toEqual({ etat: 'deconnecte', phrase: PHRASE_EPIC_EXPIREE });
    expect(e(false, null, false)).toEqual({ etat: 'inconnu', phrase: null });
    // Connecté de nouveau : l'expiration ne se dit plus.
    expect(e(true, true, true)).toEqual({ etat: 'connecte', phrase: null });
  });

  it('la phrase est claire pour un novice : quelques heures, la case à cocher, le bouton', () => {
    expect(PHRASE_EPIC_NON_RETENUE).toContain('quelques heures, puis il faudra te reconnecter');
    expect(PHRASE_EPIC_NON_RETENUE).not.toContain('demain');
    expect(PHRASE_EPIC_NON_RETENUE).toContain('« Se souvenir de moi »');
    expect(PHRASE_EPIC_NON_RETENUE).toContain('« Me reconnecter »');
    expect(PHRASE_EPIC_EXPIREE).toContain('« Se souvenir de moi »');
  });
});

describe('verifierEpic et « Se souvenir de moi »', () => {
  it('absent : l’alerte s’affiche pour ce profil, sans toast', async () => {
    nouveauProfil();
    verifier.mockResolvedValue({ connecte: true, retenue: false, confirmable: false });
    await verifierEpic();
    expect(epicRetenueDuProfil()).toBe(false);
    expect(etatEpicDuProfil().phrase).toBe(PHRASE_EPIC_NON_RETENUE);
    expect(toast).not.toHaveBeenCalled();
  });

  it('présent : pas d’alerte', async () => {
    nouveauProfil();
    verifier.mockResolvedValue({ connecte: true, retenue: true, confirmable: false });
    await verifierEpic();
    expect(epicRetenueDuProfil()).toBe(true);
    expect(etatEpicDuProfil().phrase).toBeNull();
    expect(toast).not.toHaveBeenCalled();
  });

  it('illisible : rien d’inquiétant, pas d’alerte', async () => {
    nouveauProfil();
    verifier.mockResolvedValue({ connecte: true, retenue: null, confirmable: false });
    await verifierEpic();
    expect(epicRetenueDuProfil()).toBeNull();
    expect(etatEpicDuProfil().phrase).toBeNull();
    expect(toast).not.toHaveBeenCalled();
  });

  it('un autre profil ne voit jamais l’état lu pour le premier, et l’état est oublié à sa vérification', async () => {
    const premier = nouveauProfil();
    verifier.mockResolvedValue({ connecte: true, retenue: false, confirmable: false });
    await verifierEpic();
    expect(gratuits.epicRetenue).toEqual({ profil: premier, retenue: false });
    nouveauProfil();
    expect(epicRetenueDuProfil()).toBeNull();
    verifier.mockResolvedValue({ connecte: null, retenue: null, confirmable: false });
    await verifierEpic();
    expect(gratuits.epicRetenue).toBeNull();
  });

  it('un changement de profil PENDANT la vérification : rien n’est noté, ni pour l’un ni pour l’autre', async () => {
    nouveauProfil();
    const attente = differee<VerificationEpic>();
    verifier.mockReturnValue(attente.p);
    const v = verifierEpic();
    const second = nouveauProfil();
    attente.resoudre({ connecte: true, retenue: false, confirmable: false });
    await v;
    expect(gratuits.epicRetenue).toBeNull();
    expect(regler).not.toHaveBeenCalled();
    expect(epicRetenueDuProfil()).toBeNull();
    expect(etatSimule.profilOuvert?.id).toBe(second);
  });

  it('pas sûr : rien n’est noté', async () => {
    nouveauProfil();
    verifier.mockResolvedValue({ connecte: null, retenue: null, confirmable: false });
    await verifierEpic();
    expect(gratuits.epicRetenue).toBeNull();
    expect(regler).not.toHaveBeenCalled();
  });

  it('session perdue : toast court qui renvoie à la page, et la page dit quoi faire', async () => {
    nouveauProfil(true);
    verifier.mockResolvedValue({ connecte: false, retenue: null, confirmable: false });
    await verifierEpic();
    expect(toast).toHaveBeenCalledWith(MESSAGE_SESSION_EPIC_PERDUE, 'alerte');
    expect(MESSAGE_SESSION_EPIC_PERDUE).toContain('🛒 Boutiques');
    expect(regler).toHaveBeenCalledWith('gratuits.connectes.epic', false);
    expect(epicExpireeDuProfil()).toBe(true);
    expect(etatEpicDuProfil()).toEqual({ etat: 'deconnecte', phrase: PHRASE_EPIC_EXPIREE });
    // Un autre profil ne voit pas l'expiration du premier.
    nouveauProfil(false);
    expect(epicExpireeDuProfil()).toBe(false);
  });
});

describe('les messages de connexion à Epic', () => {
  it('le conseil : la case, et le code (SMS, e-mail ou application) que Frogtend ne voit jamais', () => {
    for (const t of [CONSEIL_SE_SOUVENIR_EPIC, MESSAGE_CONNEXION_EPIC]) {
      expect(t).toContain('« Se souvenir de moi »');
      expect(t).toContain('Si Epic te demande un code (reçu par SMS, e-mail ou dans une application), tape-le toi-même sur sa page : Frogtend ne voit jamais ce code, ni ton mot de passe.');
    }
  });

  it('le message reste jusqu’à la connexion ; à la fermeture de la fenêtre, le compte est revérifié (même déjà vérifié)', async () => {
    const id = nouveauProfil();
    verifier.mockResolvedValue({ connecte: true, retenue: false, confirmable: false });
    await verifierEpic();
    await connexionEpic();
    expect(toast).toHaveBeenCalledWith(MESSAGE_CONNEXION_EPIC, undefined, { jusquaFermeture: true });
    // Connecté : le message se ferme, mais l'alerte ne s'efface pas sans preuve.
    ecoutes.get('gratuits-connecte')?.({ payload: { boutique: 'epic', profil: id } });
    expect(fermerToast).toHaveBeenCalledWith(42);
    expect(epicRetenueDuProfil()).toBe(false);
    // La fenêtre se ferme : revérification forcée, l'état suit ce que le navigateur montre.
    verifier.mockResolvedValue({ connecte: true, retenue: true, confirmable: false });
    await apresFermetureEpic(id, 0);
    expect(verifier).toHaveBeenCalledTimes(2);
    expect(epicRetenueDuProfil()).toBe(true);
    expect(ecoutes.has('gratuits-epic-fermee')).toBe(false);
  });

  it('la fermeture ne compte que pour CE profil et CETTE ouverture (pas l’ancienne fenêtre)', async () => {
    const id = nouveauProfil();
    await connexionEpic();
    const ouverture = connexionEpicApi.mock.calls[0][0];
    const fermee = ecoutes.get('gratuits-epic-fermee')!;
    // L'ancienne fenêtre (numéro d'avant) et un autre profil : ignorés, le suivi continue.
    fermee({ payload: { profil: id, ouverture: ouverture - 1 } });
    fermee({ payload: { profil: 'autre', ouverture } });
    fermee({ payload: { profil: id, ouverture: null } });
    expect(fermerToast).not.toHaveBeenCalled();
    expect(ecoutes.has('gratuits-epic-fermee') && ecoutes.has('gratuits-connecte')).toBe(true);
    // Une 2e ouverture : la fermeture de la 1re (que le cœur ferme d'abord) n'arrête pas le suivi de la 2e.
    await connexionEpic();
    const seconde = connexionEpicApi.mock.calls[1][0];
    expect(seconde).toBeGreaterThan(ouverture);
    ecoutes.get('gratuits-epic-fermee')!({ payload: { profil: id, ouverture } });
    expect(ecoutes.has('gratuits-epic-fermee')).toBe(true);
    // La bonne : le message se ferme et le suivi s'arrête.
    ecoutes.get('gratuits-epic-fermee')!({ payload: { profil: id, ouverture: seconde } });
    expect(fermerToast).toHaveBeenCalledWith(42);
    expect(ecoutes.has('gratuits-epic-fermee')).toBe(false);
  });

  it('une fenêtre fermée avant la fin de son ouverture : aucun message persistant orphelin', async () => {
    const id = nouveauProfil();
    connexionEpicApi.mockImplementation(async (ouverture) => {
      ecoutes.get('gratuits-epic-fermee')?.({ payload: { profil: id, ouverture } });
    });
    await connexionEpic();
    expect(toast).not.toHaveBeenCalledWith(MESSAGE_CONNEXION_EPIC, undefined, { jusquaFermeture: true });
  });

  it('l’ouverture refusée par le cœur : les écoutes s’arrêtent, le motif est dit', async () => {
    nouveauProfil();
    connexionEpicApi.mockRejectedValue({ sorte: 'refus', motif: 'non' });
    await connexionEpic();
    expect(ecoutes.size).toBe(0);
    expect(toast).toHaveBeenCalledWith('Impossible d’ouvrir Epic : non', 'erreur');
  });

  it('la fenêtre fermée sans connexion : le message se ferme aussi, et un autre profil n’est pas vérifié', async () => {
    const id = nouveauProfil();
    await connexionEpic();
    expect(ecoutes.has('gratuits-epic-fermee')).toBe(true);
    nouveauProfil();
    await apresFermetureEpic(id, 0);
    expect(fermerToast).toHaveBeenCalledWith(42);
    expect(verifier).not.toHaveBeenCalled();
  });

  it('le message d’un profil se ferme quand un autre profil est vérifié', async () => {
    nouveauProfil();
    await connexionEpic();
    nouveauProfil();
    verifier.mockResolvedValue({ connecte: null, retenue: null, confirmable: false });
    await verifierEpic();
    expect(fermerToast).toHaveBeenCalledWith(42);
  });
});

describe('« Me reconnecter »', () => {
  it('refusé : rien n’est effacé ni ouvert', async () => {
    nouveauProfil();
    confirmer.mockResolvedValue(false);
    expect(await reconnecterEpic()).toBe(false);
    expect(confirmer.mock.calls[0][1]).toMatchObject({ message: ACCORD_RECONNEXION_EPIC });
    expect(ACCORD_RECONNEXION_EPIC).toContain('Frogtend va fermer ta connexion à Epic dans Frogtend, puis ouvrir la page de connexion d’Epic : coche « Se souvenir de moi »');
    expect(deconnecter).not.toHaveBeenCalled();
    expect(connexionEpicApi).not.toHaveBeenCalled();
  });

  it('jamais pendant une obtention Epic', async () => {
    nouveauProfil();
    gratuits.enCours = 'un-jeu';
    expect(await reconnecterEpic()).toBe(false);
    expect(toast).toHaveBeenCalledWith(MESSAGE_OBTENTION_EPIC_EN_COURS, 'alerte');
    expect(confirmer).not.toHaveBeenCalled();
    // Une obtention commencée pendant l'accord : refus aussi.
    gratuits.enCours = null;
    confirmer.mockImplementation(async () => ((gratuits.enCours = 'un-jeu'), true));
    expect(await reconnecterEpic()).toBe(false);
    expect(deconnecter).not.toHaveBeenCalled();
  });

  it('accepté et prouvé : déconnexion du profil qui a cliqué, puis la page de connexion ; l’ancien état est oublié', async () => {
    const id = nouveauProfil();
    verifier.mockResolvedValue({ connecte: true, retenue: false, confirmable: false });
    await verifierEpic();
    confirmer.mockResolvedValue(true);
    const ordre: string[] = [];
    deconnecter.mockImplementation(async (p) => {
      ordre.push(`deconnexion ${p}`);
      // Pendant la déconnexion, les boutons d'Epic attendent ; obtenir et se connecter refusent.
      expect(reconnexionEpicEnCours()).toBe(true);
      await connexionEpic();
      expect(toast).toHaveBeenCalledWith(MESSAGE_RECONNEXION_EPIC_EN_COURS, 'alerte');
      expect(await obtenir({ boutique: 'epic', titre: 'X', slug: 'x', fin: '', image: null, obtenu: false }, false)).toBe(false);
      return true;
    });
    connexionEpicApi.mockImplementation(async () => void ordre.push('connexion'));
    expect(await reconnecterEpic()).toBe(true);
    expect(ordre).toEqual([`deconnexion ${id}`, 'connexion']);
    expect(reconnexionEpicEnCours()).toBe(false);
    expect(gratuits.epicRetenue).toBeNull();
    expect(etatSimule.profil.gratuits.connectes.epic).toBe(false);
    expect(toast).not.toHaveBeenCalledWith(MESSAGE_DECONNEXION_EPIC_NON_PROUVEE, 'alerte');
    expect(ecoutes.has('gratuits-connecte') && ecoutes.has('gratuits-epic-fermee')).toBe(true);
  });

  it('effacement fait mais non prouvé : il le dit, et ouvre quand même la page', async () => {
    nouveauProfil();
    confirmer.mockResolvedValue(true);
    deconnecter.mockResolvedValue(false);
    expect(await reconnecterEpic()).toBe(true);
    expect(toast).toHaveBeenCalledWith(MESSAGE_DECONNEXION_EPIC_NON_PROUVEE, 'alerte');
    expect(connexionEpicApi).toHaveBeenCalledTimes(1);
    expect(etatSimule.profil.gratuits.connectes.epic).toBe(true);
  });

  it('un REFUS du cœur : le motif est dit, la page ne s’ouvre pas, rien n’est noté', async () => {
    nouveauProfil();
    confirmer.mockResolvedValue(true);
    deconnecter.mockRejectedValue({ sorte: 'refus', motif: 'La fenêtre d’Epic est ouverte : ferme-la, puis réessaie.' });
    expect(await reconnecterEpic({ delaiReessai: 0 })).toBe(false);
    expect(deconnecter).toHaveBeenCalledTimes(1);
    expect(toast).toHaveBeenCalledWith('Impossible de fermer ta connexion à Epic : La fenêtre d’Epic est ouverte : ferme-la, puis réessaie.', 'erreur');
    expect(toast).not.toHaveBeenCalledWith(MESSAGE_DECONNEXION_EPIC_NON_PROUVEE, 'alerte');
    expect(connexionEpicApi).not.toHaveBeenCalled();
    expect(regler).not.toHaveBeenCalled();
    expect(reconnexionEpicEnCours()).toBe(false);
  });

  it('la fenêtre cachée encore là : une seule nouvelle tentative, après l’attente', async () => {
    nouveauProfil();
    confirmer.mockResolvedValue(true);
    deconnecter.mockRejectedValueOnce({ sorte: 'refus', motif: MOTIF_EPIC_OCCUPE }).mockResolvedValueOnce(true);
    expect(await reconnecterEpic({ delaiReessai: 0 })).toBe(true);
    expect(deconnecter).toHaveBeenCalledTimes(2);
    expect(connexionEpicApi).toHaveBeenCalledTimes(1);
    // Toujours occupée : on s'arrête là, en le disant.
    nouveauProfil();
    deconnecter.mockReset().mockRejectedValue({ sorte: 'refus', motif: MOTIF_EPIC_OCCUPE });
    connexionEpicApi.mockClear();
    expect(await reconnecterEpic({ delaiReessai: 0 })).toBe(false);
    expect(deconnecter).toHaveBeenCalledTimes(2);
    expect(connexionEpicApi).not.toHaveBeenCalled();
    expect(toast).toHaveBeenCalledWith(`Impossible de fermer ta connexion à Epic : ${MOTIF_EPIC_OCCUPE}`, 'erreur');
  });

  it('un changement de profil PENDANT la déconnexion : rien n’est noté ni ouvert pour l’autre profil', async () => {
    const premier = nouveauProfil();
    confirmer.mockResolvedValue(true);
    const attente = differee<boolean>();
    deconnecter.mockReturnValue(attente.p);
    const r = reconnecterEpic();
    // Attendre que la déconnexion soit vraiment demandée (après l'accord), PUIS changer de profil.
    await vi.waitFor(() => expect(deconnecter).toHaveBeenCalledWith(premier));
    nouveauProfil();
    attente.resoudre(true);
    expect(await r).toBe(false);
    expect(connexionEpicApi).not.toHaveBeenCalled();
    expect(regler).not.toHaveBeenCalled();
    expect(gratuits.reconnexionEpic).toBeNull();
  });
});

// ───────────────────────────── 0.281.0 (Seb 26/12) ─────────────────────────────

describe('etatEpic (pur) : un état, une phrase', () => {
  const base = { connecte: false, retenue: null, vuDeconnecte: true, confirmable: null as boolean | null, suspendu: false };
  it('à confirmer seulement si vu déconnecté ET « Se souvenir de moi » présent', () => {
    expect(etatEpic({ ...base, confirmable: true })).toEqual({ etat: 'a_confirmer', phrase: PHRASE_EPIC_A_CONFIRMER });
    expect(etatEpic({ ...base, confirmable: false }).etat).toBe('deconnecte');
    expect(etatEpic({ ...base, confirmable: null }).etat).toBe('deconnecte');
    expect(etatEpic({ ...base, vuDeconnecte: false, confirmable: true })).toEqual({ etat: 'inconnu', phrase: null });
    expect(etatEpic({ ...base, connecte: true, confirmable: true }).etat).toBe('connecte');
  });
  it('la reprise des jeux offerts se dit à la fin de LA phrase (plus de seconde ligne)', () => {
    expect(etatEpic({ ...base, confirmable: true, suspendu: true }).phrase).toBe(`${PHRASE_EPIC_A_CONFIRMER} ${SUFFIXE_REPRISE_EPIC}`);
    expect(etatEpic({ ...base, suspendu: true }).phrase).toBe(`${PHRASE_EPIC_EXPIREE} ${SUFFIXE_REPRISE_EPIC}`);
    expect(etatEpic({ ...base, connecte: true, retenue: false, suspendu: true }).phrase).toBe(PHRASE_EPIC_NON_RETENUE);
  });
  it('des phrases pour un novice : jamais « session », « Continuer » et « Continue », plus de « un clic suffit » faux', () => {
    for (const t of [PHRASE_EPIC_A_CONFIRMER, MESSAGE_CONFIRMATION_EPIC, MESSAGE_EPIC_A_CONFIRMER, PHRASE_EPIC_EXPIREE, SUFFIXE_REPRISE_EPIC]) {
      expect(t.toLowerCase()).not.toContain('session');
      expect(t).not.toContain('switch-account');
    }
    // 0.282.0 : la page vue chez Seb est un CHOIX DE COMPTE (« clique sur ton compte »), « Continuer » reste possible.
    expect(PHRASE_EPIC_A_CONFIRMER).toContain('un clic sur ton compte (ou sur « Continuer »)');
    expect(MESSAGE_CONFIRMATION_EPIC).toContain('clique sur ton compte (ou sur « Continuer »)');
    expect(PHRASE_EPIC_A_CONFIRMER).toContain('« Confirmer mon compte Epic »');
    expect(PHRASE_EPIC_A_CONFIRMER).toContain('sans mot de passe');
    expect(MESSAGE_CONFIRMATION_EPIC).toContain('Frogtend ne voit jamais ni l’un ni l’autre');
    expect(PHRASE_EPIC_EXPIREE).not.toContain('un clic sur ton compte suffit');
    expect(PREFIXE_GARDE).not.toContain('Pendant ta partie');
  });
});

describe('« Confirmable » appris de la vérification et de la lecture des cookies', () => {
  it('la vérification « pas connecté, confirmable » : état « à confirmer » et son message (un seul)', async () => {
    nouveauProfil(true);
    verifier.mockResolvedValue({ connecte: false, retenue: null, confirmable: true });
    await verifierEpic();
    expect(etatEpicDuProfil()).toEqual({ etat: 'a_confirmer', phrase: PHRASE_EPIC_A_CONFIRMER });
    expect(toast).toHaveBeenCalledTimes(1);
    expect(toast).toHaveBeenCalledWith(MESSAGE_EPIC_A_CONFIRMER, 'alerte');
    // Un autre profil ne voit pas « à confirmer ».
    nouveauProfil(false);
    expect(etatEpicDuProfil().etat).toBe('inconnu');
  });

  it('un compte jamais connecté (ni connu, ni retenu) n’est pas dit « expiré »', async () => {
    nouveauProfil(false);
    verifier.mockResolvedValue({ connecte: false, retenue: null, confirmable: false });
    await verifierEpic();
    expect(etatEpicDuProfil()).toEqual({ etat: 'inconnu', phrase: null });
    expect(toast).not.toHaveBeenCalled();
  });

  it('lireConfirmableEpic : seulement un compte vu déconnecté, une fois, et jamais pour un autre profil', async () => {
    const id = nouveauProfil(false);
    await lireConfirmableEpic(false);
    expect(confirmableApi).not.toHaveBeenCalled();
    gratuits.epicExpiree = id;
    confirmableApi.mockResolvedValue(true);
    await lireConfirmableEpic(false);
    expect(confirmableApi).toHaveBeenCalledWith(id, false);
    expect(etatEpicDuProfil().etat).toBe('a_confirmer');
    await lireConfirmableEpic(false);
    expect(confirmableApi).toHaveBeenCalledTimes(1);
    // Un changement de profil pendant la lecture : rien n'est noté.
    const autre = nouveauProfil(false);
    gratuits.epicExpiree = autre;
    const attente = differee<boolean | null>();
    confirmableApi.mockReturnValue(attente.p);
    const l = lireConfirmableEpic(false);
    nouveauProfil(false);
    attente.resoudre(true);
    await l;
    expect(gratuits.epicConfirmable?.profil).not.toBe(autre);
  });

  it('une connexion vue oublie « à confirmer » et l’expiration', async () => {
    const id = nouveauProfil(false);
    gratuits.epicExpiree = id;
    gratuits.epicConfirmable = { profil: id, valeur: true };
    await (await import('./gratuits.svelte')).noterConnexion('epic', 'obtenu', id);
    expect(gratuits.epicExpiree).toBeNull();
    expect(gratuits.epicConfirmable).toBeNull();
    expect(etatEpicDuProfil().etat).toBe('connecte');
  });
});

describe('« 🔑 Confirmer mon compte Epic »', () => {
  it('ouvre la fenêtre VISIBLE de connexion, avec le message de confirmation ; jamais le relevé ni « Me reconnecter »', async () => {
    const id = nouveauProfil(false);
    await confirmerCompteEpic();
    expect(connexionEpicApi).toHaveBeenCalledTimes(1);
    expect(toast).toHaveBeenCalledWith(MESSAGE_CONFIRMATION_EPIC, undefined, { jusquaFermeture: true });
    expect(releveApi).not.toHaveBeenCalled();
    expect(deconnecter).not.toHaveBeenCalled();
    expect(confirmer).not.toHaveBeenCalled();
    // La réussite passe par le chemin de la connexion.
    ecoutes.get('gratuits-connecte')?.({ payload: { boutique: 'epic', profil: id } });
    expect(fermerToast).toHaveBeenCalledWith(42);
  });

  it('pendant « Me reconnecter » : refus clair, rien d’ouvert', async () => {
    const id = nouveauProfil(false);
    gratuits.reconnexionEpic = id;
    await confirmerCompteEpic();
    expect(connexionEpicApi).not.toHaveBeenCalled();
    expect(toast).toHaveBeenCalledWith(MESSAGE_RECONNEXION_EPIC_EN_COURS, 'alerte');
  });
});
