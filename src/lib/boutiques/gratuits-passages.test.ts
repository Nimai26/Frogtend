// Lot LU2b-4a (Seb 23/12) : les passages automatiques des jeux offerts (Epic, PS Plus, GOG) — jamais pendant un jeu ni
// dans Taodbox, jamais pour un autre profil, une seule minuterie et une seule chaîne, la date notée après un passage
// abouti (ou qui a montré sa page), un compte déconnecté suspendu sans page, un échec muet gardé dans le profil, et
// les messages gardés jusqu'au retour au bureau.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

const { appels, reglages, toasts, profil, etatSimule, occupeCoeur, reponses, surReglage, ecoutes } = vi.hoisted(() => {
  const profil = {
    boutiquesPc: { possedes: '' },
    gratuits: {
      auto: true,
      derniere: 0,
      psplus: true,
      psplusDernier: 0,
      gog: true,
      gogDernier: 0,
      prime: false,
      primeDernier: 0,
      connectes: { epic: false, gog: false, prime: false, psplus: false } as Record<string, boolean>,
      essais: { epic: 0, psplus: 0, gog: 0 } as Record<string, number>,
      suspendus: { epic: false, psplus: false, gog: false } as Record<string, boolean>,
    } as Record<string, unknown> & { connectes: Record<string, boolean>; essais: Record<string, number>; suspendus: Record<string, boolean> },
  };
  return {
    /** Les écoutes posées par `listen` (événement → rappel), pour rejouer un événement du cœur. */
    ecoutes: new Map<string, (e: { payload: unknown }) => void>(),
    appels: [] as string[],
    reglages: [] as [string, unknown][],
    toasts: [] as unknown[][],
    profil,
    etatSimule: { profil, pc: { firehouse: { simule: false } }, profilOuvert: { id: 'seb' } as { id: string } | null },
    occupeCoeur: { code: null as string | null, pendant: null as null | (() => void) },
    /** Appelé à chaque réglage écrit (pour changer de profil au milieu d'une écriture). */
    surReglage: { f: null as null | ((cle: string) => void) },
    reponses: {
      liste: [{ slug: 'jeu-a', titre: 'Jeu A', obtenu: false }] as { slug: string; titre: string; obtenu: boolean }[],
      epic: async (_slug: string): Promise<{ etat: string; motif?: string }> => ({ etat: 'obtenu' }),
      psplus: async (): Promise<unknown> => ({ etat: 'faite', ajoutes: 0, deja: 2, vus: 2 }),
      gog: async (): Promise<unknown> => ({ etat: 'aucun', obtenus: [], deja: 0, a_finir: 0 }),
      verifier: async (): Promise<unknown> => ({ connecte: null, retenue: null }),
      confirmable: async (): Promise<boolean | null> => null,
      confirmer: async (): Promise<string> => 'non_tente',
    },
  };
});

vi.mock('$lib/api', () => ({
  api: {
    // 0.292.0 : la liste de Firehouse annonce un jeu offert GOG en cours (un passage GOG programmé la suit).
    gratuitsOffres: async () => ({
      offres: [{ boutique: 'gog', titre: 'Un jeu GOG', ids: { epic_slug: null, epic_namespace: null, gog_slug: null, ps_concept_id: null }, url: null, debut: null, fin: null, fin_approx: false, jaquette: null, type: 'jeu', recuperation: 'compte', boutique_cible: null, abonnement: null, plateformes: [], a_venir: false, coffre: false }],
      releve_le: null, recue_le: 0, echec: false, sources: {},
    }),
    gratuitsListe: async () => {
      appels.push('liste');
      return reponses.liste.map((j) => ({ ...j }));
    },
    gratuitsObtenirEpic: async (slug: string, profil: string, programme: boolean) => {
      appels.push(`epic:${slug}:${profil}:${programme}`);
      return reponses.epic(slug);
    },
    gratuitsPsPlus: async (profil: string, programme: boolean) => {
      appels.push(`psplus:${profil}:${programme}`);
      return reponses.psplus();
    },
    gratuitsRecuperer: async (b: string, profil: string, programme: boolean) => {
      appels.push(`${b}:${profil}:${programme}`);
      return reponses.gog();
    },
    gratuitsVerifierEpic: async (programme: boolean) => {
      appels.push(`verifier:${programme}`);
      return reponses.verifier();
    },
    gratuitsEpicConfirmable: async (profil: string, programme: boolean) => {
      appels.push(`confirmable:${profil}:${programme}`);
      return reponses.confirmable();
    },
    gratuitsConfirmerEpic: async (profil: string) => {
      appels.push(`confirmer:${profil}`);
      return reponses.confirmer();
    },
    gratuitsConnexionEpic: async (ouverture: number) => {
      appels.push(`connexion-epic:${ouverture}`);
    },
    passageOccupe: async () => {
      appels.push('garde');
      occupeCoeur.pendant?.();
      return occupeCoeur.code;
    },
  },
}));
vi.mock('$lib/etat.svelte', () => ({
  etat: etatSimule,
  reglerProfil: async (c: string, v: unknown) => {
    reglages.push([c, v]);
    surReglage.f?.(c);
    const cle = c.split('.');
    if (cle.length === 2) profil.gratuits[cle[1]] = v;
    else (profil.gratuits[cle[1]] as Record<string, unknown>)[cle[2]] = v;
  },
}));
vi.mock('$lib/dialogues/fenetres.svelte', () => ({
  toast: (...a: unknown[]) => {
    toasts.push(a);
    return toasts.length;
  },
  fermerToast: () => {},
  confirmer: async () => false,
  informer: async () => {},
}));
vi.mock('@tauri-apps/api/core', () => ({ isTauri: () => true }));
vi.mock('@tauri-apps/api/event', () => ({
  listen: async (nom: string, f: (e: { payload: unknown }) => void) => {
    ecoutes.set(nom, f);
    return () => {
      if (ecoutes.get(nom) === f) ecoutes.delete(nom);
    };
  },
}));

import {
  causeConfirmationEpicDuProfil,
  confirmationEpicEnCoursDuProfil,
  ISSUES_CONFIRMATION_EPIC,
  lireIssueConfirmationEpic,
  MESSAGES_ECHEC_CONFIRMATION_EPIC,
  PHRASE_CONFIRMATION_EPIC_EN_COURS,
  PHRASES_ECHEC_CONFIRMATION_EPIC,
  phraseReussiteConfirmationEpic,
  PREFIXE_ECHEC_CONFIRMATION_EPIC,
  reussiteConfirmationEpicDuProfil,
  attendreVerificationEpic,
  confirmerCompteEpic,
  connexionEpic,
  connexionRefuseeAuClic,
  epicConfirmableDuProfil,
  etatEpicDuProfil,
  lireConfirmableEpic,
  phraseAttenteEpic,
  verificationEpicEnCoursDuProfil,
  MESSAGE_CONFIRMATION_EPIC,
  MESSAGE_CONNEXION_EPIC,
  MESSAGE_EPIC_A_CONFIRMER,
  PHRASE_EPIC_A_CONFIRMER,
  PHRASE_EPIC_EXPIREE,
  relancerApresReconnexion,
  relancerApresVerification,
  SUFFIXE_REPRISE_EPIC,
  arreterMinuterieGratuits,
  bilanEpic,
  bureauLibre,
  DELAI_PREMIER_TOUR_MS,
  DELAI_REPRISE_MS,
  demarrerMinuterieGratuits,
  gratuits,
  MESSAGE_LISTE_EPIC_ILLISIBLE,
  MESSAGE_OBTENTION_EPIC_EN_COURS,
  issueObtention,
  issuePsPlus,
  issueRecolte,
  JOUR_S,
  MESSAGE_SESSION_EPIC_PERDUE,
  MESSAGE_TOUT_EPIC_EN_COURS,
  MESSAGES_SUSPENDU,
  minuterieDuProfil,
  montrerToastsEnAttente,
  motifReport,
  nJeux,
  nombreToastsEnAttente,
  noterConnexion,
  obtenir,
  obtenirTout,
  oublierVerificationsEpic,
  passageDu,
  PERIODE_TOUR_MS,
  PHRASES_SUSPENDU,
  phraseSuspendu,
  poserGardeInterface,
  PREFIXE_GARDE,
  profilDeLaMinuterie,
  recolteAboutie,
  recolterPsPlus,
  recuperer,
  REESSAI_S,
  reglerToutSeul,
  retourAuBureauGratuits,
  SEMAINE_S,
  SEUIL_VEILLE_MS,
  suiviRetourAuBureau,
  toastAuBureau,
  tourMaintenant,
  verifierEpic,
} from './gratuits.svelte';

let occupeInterface = false;
const lireGog = vi.fn(async (_: string) => {
  appels.push('lireGog');
});
const T0 = Date.UTC(2026, 11, 23, 12, 0, 0);
const S0 = Math.floor(T0 / 1000);
/** Laisse les promesses en route se finir (jamais de vrai temps). */
const vider = async () => {
  for (let i = 0; i < 30; i++) await Promise.resolve();
};
const jeu = (slug: string) => ({ boutique: 'epic', titre: slug, slug, fin: '', image: null, obtenu: false });

const OFFRE_GOG = {
  boutique: 'gog' as const, titre: 'Un jeu GOG', ids: { epic_slug: null, epic_namespace: null, gog_slug: null, ps_concept_id: null }, url: null, debut: null, fin: null,
  fin_approx: false, jaquette: null, type: 'jeu' as const, recuperation: 'compte' as const, boutique_cible: null, abonnement: null, plateformes: [], a_venir: false, coffre: false,
};

beforeEach(() => {
  vi.useFakeTimers();
  vi.setSystemTime(T0);
  appels.length = 0;
  reglages.length = 0;
  toasts.length = 0;
  lireGog.mockClear();
  occupeCoeur.code = null;
  occupeCoeur.pendant = null;
  surReglage.f = null;
  occupeInterface = false;
  poserGardeInterface(() => occupeInterface);
  document.documentElement.removeAttribute('data-taodbox');
  etatSimule.profilOuvert = { id: 'seb' };
  etatSimule.pc.firehouse.simule = false;
  Object.assign(profil.gratuits, { auto: true, derniere: 0, psplus: true, psplusDernier: 0, gog: true, gogDernier: 0 });
  Object.assign(profil.gratuits.connectes, { epic: false, gog: false, prime: false, psplus: false });
  Object.assign(profil.gratuits.essais, { epic: 0, psplus: 0, gog: 0 });
  Object.assign(profil.gratuits.suspendus, { epic: false, psplus: false, gog: false });
  reponses.liste = [{ slug: 'jeu-a', titre: 'Jeu A', obtenu: false }];
  reponses.epic = async () => ({ etat: 'obtenu' });
  reponses.psplus = async () => ({ etat: 'faite', ajoutes: 0, deja: 2, vus: 2 });
  reponses.gog = async () => ({ etat: 'aucun', obtenus: [], deja: 0, a_finir: 0 });
  reponses.verifier = async () => ({ connecte: null, retenue: null });
  oublierVerificationsEpic();
  gratuits.enCours = null;
  // 0.292.0 : un passage GOG programmé ne part que si Firehouse annonce un jeu offert GOG en cours.
  gratuits.offres = { offres: [OFFRE_GOG], releve_le: null, recue_le: 0, echec: false, sources: {} };
  // 0.281.0 : l'état Epic vu (expiré, à confirmer) ne passe jamais d'un test à l'autre.
  gratuits.epicExpiree = null;
  gratuits.epicConfirmable = null;
  gratuits.epicRetenue = null;
  gratuits.toutEpic = false;
  gratuits.verificationEpic = null;
  gratuits.reconnexionEpic = null;
  ecoutes.clear();
  reponses.confirmable = async () => null;
  reponses.confirmer = async () => 'non_tente';
  gratuits.confirmationEpic = null;
  gratuits.causeConfirmationEpic = null;
  gratuits.reussiteConfirmationEpic = null;
});
afterEach(() => {
  arreterMinuterieGratuits();
  vi.useRealTimers();
});

const passages = () => appels.filter((a) => /^(epic|psplus|gog):/.test(a));
/** Les réglages notés hors de la connexion vue (notée par `noterConnexion`). */
const dates = () => reglages.filter(([c]) => !c.startsWith('gratuits.connectes'));

describe('passageDu (pur)', () => {
  it('dû après sa période, pas avant', () => {
    expect(passageDu(S0, 0, undefined, JOUR_S)).toBe(true);
    expect(passageDu(S0, undefined, undefined, JOUR_S)).toBe(true);
    expect(passageDu(S0, S0 - JOUR_S, undefined, JOUR_S)).toBe(true);
    expect(passageDu(S0, S0 - JOUR_S + 1, undefined, JOUR_S)).toBe(false);
    expect(passageDu(S0, S0 - SEMAINE_S + 60, undefined, SEMAINE_S)).toBe(false);
  });
  it('un échec de moins de 6 h attend, puis le passage repart', () => {
    expect(passageDu(S0, 0, S0 - 60, JOUR_S)).toBe(false);
    expect(passageDu(S0, 0, S0 - REESSAI_S + 1, JOUR_S)).toBe(false);
    expect(passageDu(S0, 0, S0 - REESSAI_S, JOUR_S)).toBe(true);
    // 0 : aucun échec gardé.
    expect(passageDu(S0, 0, 0, JOUR_S)).toBe(true);
  });
  it('une date dans le futur (horloge reculée) vaut « à faire », sans boucle après un échec', () => {
    expect(passageDu(S0, S0 + 3600, undefined, JOUR_S)).toBe(true);
    expect(passageDu(S0, S0 + 3600, S0 - 60, JOUR_S)).toBe(false);
    expect(passageDu(S0, 0, S0 + 3600, JOUR_S)).toBe(true);
  });
});

describe('les issues (pures)', () => {
  it('reconnaît le refus « reporté » du cœur, et lui seul (profil compris)', () => {
    expect(motifReport({ sorte: 'refus', motif: 'passage-reporte:partie' })).toBe('partie');
    expect(motifReport({ sorte: 'refus', motif: 'passage-reporte:plein_ecran' })).toBe('plein_ecran');
    expect(motifReport({ sorte: 'refus', motif: 'passage-reporte:profil' })).toBe('profil');
    expect(motifReport({ sorte: 'refus', motif: 'passage-reporte:autre' })).toBe('inconnu');
    expect(motifReport({ sorte: 'refus', motif: 'Boutique inconnue.' })).toBeNull();
    expect(motifReport(new Error('passage reporte'))).toBeNull();
  });
  it('GOG : abouti, page montrée ou connexion', () => {
    const r = (etat: 'faite' | 'connexion' | 'aucun' | 'pas_abonne' | 'erreur', a_finir = 0) => ({ etat, obtenus: [], deja: 0, a_finir });
    expect(recolteAboutie(r('faite'))).toBe(true);
    expect(recolteAboutie(r('aucun'))).toBe(true);
    expect(recolteAboutie(r('pas_abonne'))).toBe(true);
    expect(recolteAboutie(r('faite', 1))).toBe(false);
    expect(recolteAboutie(r('connexion'))).toBe(false);
    expect(recolteAboutie(r('erreur'))).toBe(false);
    expect(issueRecolte(r('faite'))).toBe('fait');
    expect(issueRecolte(r('aucun'))).toBe('fait');
    expect(issueRecolte(r('pas_abonne'))).toBe('fait');
    expect(issueRecolte(r('faite', 1))).toBe('montre');
    expect(issueRecolte(r('erreur'))).toBe('montre');
    expect(issueRecolte(r('connexion'))).toBe('connexion');
  });
  it('PS Plus : une erreur montre la page, jamais « fait » (T20)', () => {
    expect(issuePsPlus({ etat: 'faite', ajoutes: 0, deja: 0, vus: 0 })).toBe('fait');
    expect(issuePsPlus({ etat: 'erreur', motif: 'x' })).toBe('montre');
    expect(issuePsPlus({ etat: 'connexion' })).toBe('connexion');
  });
  it('Epic : obtenu ou déjà, connexion, sinon la page montrée', () => {
    expect(issueObtention('obtenu')).toBe('fait');
    expect(issueObtention('deja')).toBe('fait');
    expect(issueObtention('connexion')).toBe('connexion');
    expect(issueObtention('captcha')).toBe('montre');
    expect(issueObtention('erreur')).toBe('montre');
  });
  it('le pluriel accordé', () => {
    expect(nJeux(1)).toBe('1 jeu');
    expect(nJeux(2)).toBe('2 jeux');
    expect(bilanEpic(1)).toBe('🎁 1 jeu offert obtenu sur Epic.');
    expect(bilanEpic(2)).toBe('🎁 2 jeux offerts obtenus sur Epic.');
  });
});

describe('toastAuBureau', () => {
  it('au bureau : tout de suite, au profil qui a lancé seulement', () => {
    toastAuBureau('seb', '🎁 bonjour', 'ok');
    expect(toasts).toEqual([['🎁 bonjour', 'ok']]);
    toastAuBureau('flip', '🎁 pour flip', 'ok');
    toastAuBureau(null, '🎁 sans profil', 'ok');
    expect(toasts).toEqual([['🎁 bonjour', 'ok']]);
    expect(nombreToastsEnAttente()).toBe(0);
  });
  it('pendant une partie : gardé, puis montré au retour avec « Gardé pour ton retour au bureau : »', () => {
    occupeInterface = true;
    toastAuBureau('seb', '🎁 un jeu', 'ok');
    toastAuBureau('seb', '⚠ à finir', 'alerte');
    expect(toasts).toEqual([]);
    expect(nombreToastsEnAttente()).toBe(2);
    montrerToastsEnAttente();
    expect(toasts).toEqual([]);
    occupeInterface = false;
    montrerToastsEnAttente();
    // Une alerte reste jusqu'à ce qu'on la ferme ; un message simple s'en va seul.
    expect(toasts).toEqual([
      [`${PREFIXE_GARDE}🎁 un jeu`, 'ok', { jusquaFermeture: false }],
      [`${PREFIXE_GARDE}⚠ à finir`, 'alerte', { jusquaFermeture: true }],
    ]);
    expect(nombreToastsEnAttente()).toBe(0);
  });
  it('un profil qui a changé : ni montré, ni gardé (I2)', () => {
    etatSimule.profilOuvert = { id: 'flip' };
    occupeInterface = true;
    toastAuBureau('seb', 'pour seb');
    expect(nombreToastsEnAttente()).toBe(0);
    occupeInterface = false;
    toastAuBureau('seb', 'pour seb');
    expect(toasts).toEqual([]);
  });
  it('dans Taodbox (attribut du canapé) : gardé', () => {
    document.documentElement.setAttribute('data-taodbox', '');
    expect(bureauLibre()).toBe(false);
    toastAuBureau('seb', 'x');
    expect(toasts).toEqual([]);
    expect(nombreToastsEnAttente()).toBe(1);
  });
  it('un message gardé pour un autre profil ne se montre jamais', () => {
    occupeInterface = true;
    toastAuBureau('seb', 'pour seb');
    etatSimule.profilOuvert = { id: 'flip' };
    occupeInterface = false;
    montrerToastsEnAttente();
    expect(toasts).toEqual([]);
  });
  it('une garde qui plante : occupé (jamais un message par-dessus un jeu sur un doute)', () => {
    poserGardeInterface(() => {
      throw new Error('x');
    });
    expect(bureauLibre()).toBe(false);
  });
  it('la session Epic perdue attend le retour au bureau', async () => {
    profil.gratuits.connectes.epic = true;
    reponses.verifier = async () => ({ connecte: false, retenue: null });
    occupeInterface = true;
    await verifierEpic({ forcer: true });
    expect(toasts).toEqual([]);
    occupeInterface = false;
    montrerToastsEnAttente();
    expect(toasts).toEqual([[`${PREFIXE_GARDE}${MESSAGE_SESSION_EPIC_PERDUE}`, 'alerte', { jusquaFermeture: true }]]);
  });
});

describe('0.292.0 : un passage GOG programmé suit la liste de Firehouse', () => {
  it('aucun jeu offert GOG en cours : rien n’est demandé à GOG, le jour est fait', async () => {
    let appels = 0;
    reponses.gog = async () => {
      appels++;
      return { etat: 'faite', obtenus: ['A'], deja: 0, a_finir: 0 };
    };
    const { api } = await import('$lib/api');
    const avant = api.gratuitsOffres;
    const servie = { offres: [{ ...OFFRE_GOG, a_venir: true }, { ...OFFRE_GOG, boutique: 'epic' as const }], releve_le: null, recue_le: 0, echec: false, sources: {} };
    (api as { gratuitsOffres: unknown }).gratuitsOffres = async () => servie;
    try {
      // La liste GARDÉE est relue avant le passage (même si l'interface en avait une plus ancienne avec GOG).
      expect(await recuperer('gog', true)).toBe('fait');
      (api as { gratuitsOffres: unknown }).gratuitsOffres = async () => null;
      gratuits.offres = null;
      expect(await recuperer('gog', true)).toBe('reporte');
    } finally {
      (api as { gratuitsOffres: unknown }).gratuitsOffres = avant;
    }
    expect(appels).toBe(0);
    // Un clic de la personne part toujours (sa décision).
    expect(await recuperer('gog', false)).toBe('fait');
    expect(appels).toBe(1);
  });
});

describe('les messages d’un passage automatique attendent le bureau (T27/T28)', () => {
  it('GOG : un jeu récupéré pendant qu’une partie commence est gardé, pas montré', async () => {
    reponses.gog = async () => {
      occupeInterface = true;
      return { etat: 'faite', obtenus: ['A'], deja: 0, a_finir: 0 };
    };
    expect(await recuperer('gog', true)).toBe('fait');
    expect(toasts).toEqual([]);
    expect(nombreToastsEnAttente()).toBe(1);
  });
  it('PS Plus : pareil', async () => {
    reponses.psplus = async () => {
      occupeInterface = true;
      return { etat: 'faite', ajoutes: 1, deja: 0, vus: 1 };
    };
    expect(await recolterPsPlus(true)).toBe('fait');
    expect(toasts).toEqual([]);
    expect(nombreToastsEnAttente()).toBe(1);
  });
  it('Epic : le bilan aussi', async () => {
    reponses.epic = async () => {
      occupeInterface = true;
      return { etat: 'obtenu' };
    };
    await obtenirTout(true);
    expect(toasts).toEqual([]);
    expect(nombreToastsEnAttente()).toBe(1);
  });
  it('un clic parle tout de suite', async () => {
    reponses.gog = async () => ({ etat: 'faite', obtenus: ['A'], deja: 0, a_finir: 0 });
    occupeInterface = true;
    await recuperer('gog', false);
    expect(toasts.length).toBe(1);
  });
});

describe('le profil et « programmé » transmis au cœur (C3/A1)', () => {
  it('un clic passe le profil ouvert et false', async () => {
    await obtenir(jeu('x'), false);
    await recolterPsPlus(false);
    await recuperer('gog', false);
    expect(passages()).toEqual(['epic:x:seb:false', 'psplus:seb:false', 'gog:seb:false']);
  });
  it('la chaîne passe le profil de la minuterie et true', async () => {
    demarrerMinuterieGratuits('seb');
    await tourMaintenant();
    expect(passages()).toEqual(['epic:jeu-a:seb:true', 'gog:seb:true']);
  });
  it('sans profil ouvert : rien ne part', async () => {
    etatSimule.profilOuvert = null;
    expect(await recuperer('gog', false)).toBe('reporte');
    expect(await recolterPsPlus(false)).toBe('reporte');
    expect(await obtenir(jeu('x'), false)).toBe(false);
    expect(await obtenirTout(false)).toBe('reporte');
    expect(appels).toEqual([]);
  });
});

describe('« Tout obtenir » d’Epic (I1)', () => {
  it('seb → flip pendant le jeu 1 : le jeu 2 n’est jamais demandé, rien n’est dit à flip', async () => {
    reponses.liste = [
      { slug: 'un', titre: 'Un', obtenu: false },
      { slug: 'deux', titre: 'Deux', obtenu: false },
    ];
    reponses.epic = async () => {
      etatSimule.profilOuvert = { id: 'flip' };
      return { etat: 'obtenu' };
    };
    expect(await obtenirTout(false)).toBe('reporte');
    expect(passages()).toEqual(['epic:un:seb:false']);
    expect(toasts).toEqual([]);
    expect(reglages).toEqual([]);
  });
  it('pareil en programmé', async () => {
    reponses.liste = [
      { slug: 'un', titre: 'Un', obtenu: false },
      { slug: 'deux', titre: 'Deux', obtenu: false },
    ];
    reponses.epic = async () => {
      etatSimule.profilOuvert = { id: 'flip' };
      return { etat: 'obtenu' };
    };
    expect(await obtenirTout(true)).toBe('reporte');
    expect(passages()).toEqual(['epic:un:seb:true']);
    expect(toasts).toEqual([]);
    expect(nombreToastsEnAttente()).toBe(0);
  });
  it('en programmé, une partie qui commence pendant le jeu 1 : le jeu 2 attend (bilan gardé)', async () => {
    reponses.liste = [
      { slug: 'un', titre: 'Un', obtenu: false },
      { slug: 'deux', titre: 'Deux', obtenu: false },
    ];
    reponses.epic = async () => {
      occupeInterface = true;
      return { etat: 'obtenu' };
    };
    expect(await obtenirTout(true)).toBe('reporte');
    expect(passages()).toEqual(['epic:un:seb:true']);
    expect(nombreToastsEnAttente()).toBe(1);
    occupeInterface = false;
    montrerToastsEnAttente();
    expect(toasts[0][0]).toBe(`${PREFIXE_GARDE}${bilanEpic(1)}`);
  });
  it('deux jeux : « 2 jeux offerts obtenus »', async () => {
    reponses.liste = [
      { slug: 'un', titre: 'Un', obtenu: false },
      { slug: 'deux', titre: 'Deux', obtenu: false },
    ];
    expect(await obtenirTout(true)).toBe('fait');
    expect(toasts).toEqual([[bilanEpic(2), undefined]]);
  });
  it('un second « Tout obtenir » pendant le premier est refusé avec un message clair', async () => {
    let finir: () => void = () => {};
    reponses.epic = () => new Promise((r) => (finir = () => r({ etat: 'obtenu' })));
    const premier = obtenirTout(false);
    await vider();
    expect(await obtenirTout(false)).toBe('reporte');
    expect(await obtenir(jeu('autre'), false)).toBe(false);
    expect(toasts).toEqual([
      [MESSAGE_TOUT_EPIC_EN_COURS, 'alerte'],
      [MESSAGE_TOUT_EPIC_EN_COURS, 'alerte'],
    ]);
    finir();
    expect(await premier).toBe('fait');
    expect(passages()).toEqual(['epic:jeu-a:seb:false']);
    // Fini : un nouveau « Tout obtenir » repart.
    reponses.epic = async () => ({ etat: 'obtenu' });
    expect(await obtenirTout(false)).toBe('fait');
  });
});

describe('la chaîne des passages', () => {
  it('Epic puis GOG l’un après l’autre (PS Plus automatique repoussé, 0.286.0), puis les jeux du compte GOG ; dates notées après', async () => {
    demarrerMinuterieGratuits('seb', { lireGog });
    await tourMaintenant();
    expect(passages()).toEqual(['epic:jeu-a:seb:true', 'gog:seb:true']);
    expect(appels.at(-1)).toBe('lireGog');
    expect(lireGog).toHaveBeenCalledWith('seb');
    expect(dates()).toEqual([
      ['gratuits.derniere', S0],
      ['gratuits.gogDernier', S0],
    ]);
  });

  it('la garde est demandée AVANT chaque passage', async () => {
    demarrerMinuterieGratuits('seb', { lireGog });
    await tourMaintenant();
    expect(appels.filter((a) => a === 'garde' || a === 'lireGog' || /^(epic|psplus|gog):/.test(a))).toEqual([
      'garde',
      'garde',
      'epic:jeu-a:seb:true',
      'garde',
      'gog:seb:true',
      'garde',
      'lireGog',
    ]);
  });

  it('la date est notée APRÈS le passage, jamais avant', async () => {
    let noteAvant = false;
    reponses.gog = async () => {
      noteAvant = reglages.some(([c]) => c === 'gratuits.gogDernier');
      return { etat: 'faite', obtenus: ['X'], deja: 0, a_finir: 0 };
    };
    demarrerMinuterieGratuits('seb');
    await tourMaintenant();
    expect(noteAvant).toBe(false);
    expect(reglages).toContainEqual(['gratuits.gogDernier', S0]);
  });

  it('une page montrée (erreur GOG) : la date est notée, pas de nouvelle fenêtre avant un jour (I3 b)', async () => {
    reponses.gog = async () => ({ etat: 'erreur', obtenus: [], deja: 0, a_finir: 0, motif: 'x' });
    demarrerMinuterieGratuits('seb');
    await tourMaintenant();
    expect(dates()).toContainEqual(['gratuits.gogDernier', S0]);
    expect(reglages.map(([c]) => c)).not.toContain('gratuits.essais.gog');
    // Le message dit bien « dans la fenêtre ouverte » : elle l'est.
    expect(String(toasts.at(-1)?.[0])).toContain('fenêtre ouverte');
    appels.length = 0;
    vi.setSystemTime(T0 + (REESSAI_S + 60) * 1000);
    await tourMaintenant();
    expect(passages()).toEqual([]);
  });

  it('0.286.0 (Seb 29/12) : PS Plus n’est jamais lancé tout seul, même la case cochée ; le réglage est gardé', async () => {
    profil.gratuits.psplus = true;
    profil.gratuits.suspendus.psplus = true;
    demarrerMinuterieGratuits('seb');
    await tourMaintenant();
    expect(passages().filter((a) => a.startsWith('psplus:'))).toEqual([]);
    expect(reglages.map(([c]) => c).filter((c) => c.includes('psplus'))).toEqual([]);
    expect(profil.gratuits.psplus).toBe(true);
    expect(phraseSuspendu('psplus')).toBeNull();
  });

  it('un compte déconnecté (GOG) : aucune date, suspendu, un seul message, jamais « fenêtre ouverte » (I3 a)', async () => {
    reponses.gog = async () => ({ etat: 'connexion', obtenus: [], deja: 0, a_finir: 0 });
    reponses.liste = [];
    demarrerMinuterieGratuits('seb');
    await tourMaintenant();
    expect(reglages.map(([c]) => c)).not.toContain('gratuits.gogDernier');
    expect(reglages).toContainEqual(['gratuits.suspendus.gog', true]);
    expect(toasts).toEqual([[MESSAGES_SUSPENDU.gog, 'alerte']]);
    expect(phraseSuspendu('gog')).toBe(PHRASES_SUSPENDU.gog);
    expect(phraseSuspendu('epic')).toBeNull();
    // Le jour suivant : GOG n'est plus essayé (ni page, ni message).
    appels.length = 0;
    toasts.length = 0;
    vi.setSystemTime(T0 + (JOUR_S + 60) * 1000);
    await tourMaintenant();
    expect(passages()).toEqual([]);
    expect(appels).toContain('liste');
    expect(toasts).toEqual([]);
    // Une connexion repérée lève la suspension : il repart.
    await noterConnexion('gog', 'faite', 'seb');
    expect(profil.gratuits.suspendus.gog).toBe(false);
    expect(phraseSuspendu('gog')).toBeNull();
    appels.length = 0;
    vi.setSystemTime(T0 + (2 * JOUR_S + 60) * 1000);
    reponses.gog = async () => ({ etat: 'aucun', obtenus: [], deja: 0, a_finir: 0 });
    await tourMaintenant();
    expect(passages()).toContain('gog:seb:true');
  });

  it('Epic et GOG déconnectés : suspendus aussi, chacun son message', async () => {
    reponses.epic = async () => ({ etat: 'connexion' });
    reponses.gog = async () => ({ etat: 'connexion', obtenus: [], deja: 0, a_finir: 0 });
    demarrerMinuterieGratuits('seb');
    await tourMaintenant();
    expect(profil.gratuits.suspendus).toMatchObject({ epic: true, psplus: false, gog: true });
    expect(toasts).toEqual([
      [MESSAGES_SUSPENDU.epic, 'alerte'],
      [MESSAGES_SUSPENDU.gog, 'alerte'],
    ]);
    // Une connexion vue pour un autre profil ne lève rien.
    etatSimule.profilOuvert = { id: 'flip' };
    await noterConnexion('epic', 'connecte', 'seb');
    expect(profil.gratuits.suspendus.epic).toBe(true);
  });

  it('un échec muet : gardé dans le profil, la chaîne s’arrête, pas de nouvel essai avant 6 h (I3 c)', async () => {
    reponses.gog = async () => {
      throw { sorte: 'disque', motif: 'réseau' };
    };
    demarrerMinuterieGratuits('seb');
    await tourMaintenant();
    expect(passages()).toEqual(['epic:jeu-a:seb:true', 'gog:seb:true']);
    expect(reglages).toContainEqual(['gratuits.essais.gog', S0]);
    expect(reglages.map(([c]) => c)).not.toContain('gratuits.gogDernier');
    appels.length = 0;
    vi.setSystemTime(T0 + (REESSAI_S - 60) * 1000);
    await tourMaintenant();
    expect(passages()).toEqual([]);
    appels.length = 0;
    reponses.gog = async () => ({ etat: 'aucun', obtenus: [], deja: 0, a_finir: 0 });
    const t = T0 + REESSAI_S * 1000;
    vi.setSystemTime(t);
    await tourMaintenant();
    expect(passages()).toEqual(['gog:seb:true']);
    // Réussi : l'échec gardé est effacé.
    expect(reglages).toContainEqual(['gratuits.essais.gog', 0]);
  });

  it('une liste Epic illisible : échec gardé, la chaîne s’arrête (I3 d)', async () => {
    const { api } = await import('$lib/api');
    const avant = api.gratuitsListe;
    (api as { gratuitsListe: unknown }).gratuitsListe = async () => {
      throw new Error('hors ligne');
    };
    try {
      demarrerMinuterieGratuits('seb', { lireGog });
      await tourMaintenant();
      expect(reglages.map(([c]) => c)).not.toContain('gratuits.derniere');
      expect(reglages).toContainEqual(['gratuits.essais.epic', S0]);
      expect(passages()).toEqual([]);
      expect(lireGog).not.toHaveBeenCalled();
    } finally {
      (api as { gratuitsListe: unknown }).gratuitsListe = avant;
    }
  });

  it('un passage refusé par le cœur (partie) : rien noté, la chaîne s’arrête', async () => {
    reponses.epic = async () => {
      throw { sorte: 'refus', motif: 'passage-reporte:partie' };
    };
    demarrerMinuterieGratuits('seb', { lireGog });
    await tourMaintenant();
    expect(passages()).toEqual(['epic:jeu-a:seb:true']);
    expect(reglages).toEqual([]);
    expect(toasts).toEqual([]);
    expect(lireGog).not.toHaveBeenCalled();
    reponses.epic = async () => ({ etat: 'obtenu' });
    appels.length = 0;
    await tourMaintenant();
    expect(passages()[0]).toBe('epic:jeu-a:seb:true');
  });

  it('refusé par le cœur parce que le profil a changé : rien noté', async () => {
    reponses.gog = async () => {
      throw { sorte: 'refus', motif: 'passage-reporte:profil' };
    };
    demarrerMinuterieGratuits('seb');
    await tourMaintenant();
    expect(reglages.map(([c]) => c).filter((c) => c.includes('gog'))).toEqual([]);
    expect(toasts).toEqual([[bilanEpic(1), undefined]]);
  });

  it('le cœur dit « occupé » (plein écran) : rien ne part', async () => {
    occupeCoeur.code = 'plein_ecran';
    demarrerMinuterieGratuits('seb', { lireGog });
    await tourMaintenant();
    expect(passages()).toEqual([]);
    expect(appels).not.toContain('verifier:true');
    expect(lireGog).not.toHaveBeenCalled();
  });

  it('Taodbox ou une partie côté interface : rien ne part, pas même la garde du cœur', async () => {
    occupeInterface = true;
    demarrerMinuterieGratuits('seb', { lireGog });
    await tourMaintenant();
    expect(appels).toEqual([]);
    document.documentElement.setAttribute('data-taodbox', '');
    occupeInterface = false;
    await tourMaintenant();
    expect(appels).toEqual([]);
  });

  it('une partie qui commence au milieu : les passages suivants attendent', async () => {
    reponses.epic = async () => {
      occupeInterface = true;
      return { etat: 'obtenu' };
    };
    demarrerMinuterieGratuits('seb', { lireGog });
    await tourMaintenant();
    expect(passages()).toEqual(['epic:jeu-a:seb:true']);
    expect(dates()).toEqual([['gratuits.derniere', S0]]);
    expect(lireGog).not.toHaveBeenCalled();
  });

  it('un profil changé pendant un passage : rien n’est noté dans les réglages de l’autre, la chaîne s’arrête', async () => {
    reponses.gog = async () => {
      etatSimule.profilOuvert = { id: 'flip' };
      return { etat: 'connexion', obtenus: [], deja: 0, a_finir: 0 };
    };
    demarrerMinuterieGratuits('seb');
    await tourMaintenant();
    expect(dates()).toEqual([['gratuits.derniere', S0]]);
    expect(passages()).toEqual(['epic:jeu-a:seb:true', 'gog:seb:true']);
    // Seul le bilan d'Epic (dit à seb, avant le changement) ; rien pour flip.
    expect(toasts).toEqual([[bilanEpic(1), undefined]]);
    expect(nombreToastsEnAttente()).toBe(0);
  });

  it('la vérification Epic programmée : bornée (un « pas sûr » ne se réessaie pas avant 6 h) (I3 e)', async () => {
    profil.gratuits.connectes.epic = true;
    demarrerMinuterieGratuits('seb');
    await tourMaintenant();
    expect(appels.filter((a) => a === 'verifier:true').length).toBe(1);
    appels.length = 0;
    vi.setSystemTime(T0 + (REESSAI_S - 60) * 1000);
    await tourMaintenant();
    expect(appels).not.toContain('verifier:true');
    vi.setSystemTime(T0 + REESSAI_S * 1000);
    await tourMaintenant();
    expect(appels).toContain('verifier:true');
    // Sûre (connecté) : plus jamais pendant cette ouverture.
    reponses.verifier = async () => ({ connecte: true, retenue: true });
    appels.length = 0;
    vi.setSystemTime(T0 + 2 * REESSAI_S * 1000);
    await tourMaintenant();
    expect(appels).toContain('verifier:true');
    appels.length = 0;
    vi.setSystemTime(T0 + 4 * REESSAI_S * 1000);
    await tourMaintenant();
    expect(appels).not.toContain('verifier:true');
  });

  it('rien en mode simulé', async () => {
    etatSimule.pc.firehouse.simule = true;
    demarrerMinuterieGratuits('seb', { lireGog });
    expect(profilDeLaMinuterie()).toBeNull();
    await vi.advanceTimersByTimeAsync(PERIODE_TOUR_MS * 3);
    expect(appels).toEqual([]);
  });

  it('les jeux du compte GOG ne sont relus qu’une fois par ouverture', async () => {
    demarrerMinuterieGratuits('seb', { lireGog });
    await tourMaintenant();
    await tourMaintenant();
    expect(lireGog).toHaveBeenCalledTimes(1);
    demarrerMinuterieGratuits('seb', { lireGog });
    await tourMaintenant();
    expect(lireGog).toHaveBeenCalledTimes(2);
  });
});

describe('les profils et l’état relus au bon moment (M11, I1, T23, T26)', () => {
  it('le profil change pendant l’écriture d’un réglage du passage : la date n’est pas notée chez l’autre', async () => {
    // Le passage GOG se finit normalement, mais le profil change pendant `noterConnexion` (après la réponse).
    surReglage.f = (c) => {
      if (c === 'gratuits.connectes.gog') etatSimule.profilOuvert = { id: 'flip' };
    };
    demarrerMinuterieGratuits('seb');
    await tourMaintenant();
    expect(dates()).toEqual([['gratuits.derniere', S0]]);
    expect(passages()).toEqual(['epic:jeu-a:seb:true', 'gog:seb:true']);
  });
  it('« Tout obtenir » : le profil change entre deux jeux (pendant l’écriture du premier) : le jeu 2 n’est jamais demandé', async () => {
    reponses.liste = [
      { slug: 'un', titre: 'Un', obtenu: false },
      { slug: 'deux', titre: 'Deux', obtenu: false },
    ];
    surReglage.f = (c) => {
      if (c === 'gratuits.connectes.epic') etatSimule.profilOuvert = { id: 'flip' };
    };
    expect(await obtenirTout(false)).toBe('reporte');
    expect(passages()).toEqual(['epic:un:seb:false']);
  });
  it('le mode simulé posé après le démarrage : rien ne part', async () => {
    demarrerMinuterieGratuits('seb');
    etatSimule.pc.firehouse.simule = true;
    await tourMaintenant();
    expect(appels).toEqual([]);
  });
  it('le profil change pendant la garde du cœur : rien ne part pour personne', async () => {
    // Le compte Epic vu connecté : la vérification Epic ne doit pas partir pour flip.
    profil.gratuits.connectes.epic = true;
    occupeCoeur.pendant = () => {
      etatSimule.profilOuvert = { id: 'flip' };
    };
    demarrerMinuterieGratuits('seb');
    await tourMaintenant();
    expect(passages()).toEqual([]);
    expect(appels).toEqual(['garde']);
  });
  it('un tour demandé pendant la chaîne : il repart 2 min après la fin de celle-ci', async () => {
    let finir: () => void = () => {};
    reponses.epic = () => new Promise((r) => (finir = () => r({ etat: 'obtenu' })));
    demarrerMinuterieGratuits('seb');
    const premier = tourMaintenant();
    await vider();
    const second = tourMaintenant();
    finir();
    await premier;
    await second;
    appels.length = 0;
    await vi.advanceTimersByTimeAsync(DELAI_REPRISE_MS - 1);
    await vider();
    expect(appels).toEqual([]);
    await vi.advanceTimersByTimeAsync(1);
    await vider();
    expect(appels).toContain('garde');
  });
});

describe('la minuterie', () => {
  it('le premier tour 10 s après l’ouverture, puis toutes les 30 min (rien de dû : rien ne part)', async () => {
    demarrerMinuterieGratuits('seb');
    await vi.advanceTimersByTimeAsync(DELAI_PREMIER_TOUR_MS - 1);
    expect(passages()).toEqual([]);
    await vi.advanceTimersByTimeAsync(1);
    await vider();
    expect(passages()).toEqual(['epic:jeu-a:seb:true', 'gog:seb:true']);
    appels.length = 0;
    await vi.advanceTimersByTimeAsync(PERIODE_TOUR_MS - DELAI_PREMIER_TOUR_MS);
    await vider();
    expect(passages()).toEqual([]);
    Object.assign(profil.gratuits, { derniere: S0 - JOUR_S, gogDernier: S0 - JOUR_S });
    await vi.advanceTimersByTimeAsync(PERIODE_TOUR_MS);
    await vider();
    expect(passages()).toEqual(['epic:jeu-a:seb:true', 'gog:seb:true']);
  });

  it('une seule minuterie : deux ouvertures n’en font qu’une, la sortie l’arrête', async () => {
    demarrerMinuterieGratuits('seb');
    demarrerMinuterieGratuits('seb');
    await vi.advanceTimersByTimeAsync(DELAI_PREMIER_TOUR_MS);
    await vider();
    expect(passages()).toEqual(['epic:jeu-a:seb:true', 'gog:seb:true']);
    expect(vi.getTimerCount()).toBe(1);
    arreterMinuterieGratuits();
    expect(profilDeLaMinuterie()).toBeNull();
    expect(vi.getTimerCount()).toBe(0);
    appels.length = 0;
    Object.assign(profil.gratuits, { derniere: 0, psplusDernier: 0, gogDernier: 0 });
    await vi.advanceTimersByTimeAsync(PERIODE_TOUR_MS * 4);
    expect(appels).toEqual([]);
  });

  it('la sortie du profil vide aussi les messages en attente', () => {
    demarrerMinuterieGratuits('seb');
    occupeInterface = true;
    toastAuBureau('seb', 'x');
    expect(nombreToastsEnAttente()).toBe(1);
    arreterMinuterieGratuits();
    expect(nombreToastsEnAttente()).toBe(0);
  });

  it('le seuil de sortie de veille : la période + 2 min', () => {
    expect(SEUIL_VEILLE_MS).toBe(PERIODE_TOUR_MS + DELAI_REPRISE_MS);
  });

  it('une sortie de veille (tic très en retard) : un tour 2 min plus tard, pas tout de suite', async () => {
    demarrerMinuterieGratuits('seb');
    await vi.advanceTimersByTimeAsync(DELAI_PREMIER_TOUR_MS);
    await vider();
    appels.length = 0;
    Object.assign(profil.gratuits, { derniere: 0 });
    vi.setSystemTime(Date.now() + 10 * 3600 * 1000);
    await vi.advanceTimersByTimeAsync(PERIODE_TOUR_MS - DELAI_PREMIER_TOUR_MS);
    await vider();
    expect(passages()).toEqual([]);
    await vi.advanceTimersByTimeAsync(DELAI_REPRISE_MS);
    await vider();
    expect(passages()).toEqual(['epic:jeu-a:seb:true']);
  });

  it('un tic un peu en retard (moins de 2 min) : le tour part tout de suite', async () => {
    demarrerMinuterieGratuits('seb');
    await vi.advanceTimersByTimeAsync(DELAI_PREMIER_TOUR_MS);
    await vider();
    appels.length = 0;
    Object.assign(profil.gratuits, { derniere: 0 });
    vi.setSystemTime(Date.now() + DELAI_REPRISE_MS - 1000);
    await vi.advanceTimersByTimeAsync(PERIODE_TOUR_MS - DELAI_PREMIER_TOUR_MS);
    await vider();
    expect(passages()).toEqual(['epic:jeu-a:seb:true']);
  });

  it('au retour au bureau : messages gardés montrés, un tour 2 min plus tard', async () => {
    occupeInterface = true;
    demarrerMinuterieGratuits('seb');
    await vi.advanceTimersByTimeAsync(DELAI_PREMIER_TOUR_MS);
    await vider();
    expect(passages()).toEqual([]);
    toastAuBureau('seb', '🎁 en attente');
    occupeInterface = false;
    retourAuBureauGratuits();
    expect(toasts).toEqual([[`${PREFIXE_GARDE}🎁 en attente`, undefined, { jusquaFermeture: false }]]);
    await vi.advanceTimersByTimeAsync(DELAI_REPRISE_MS - 1);
    await vider();
    expect(passages()).toEqual([]);
    await vi.advanceTimersByTimeAsync(1);
    await vider();
    expect(passages()).toEqual(['epic:jeu-a:seb:true', 'gog:seb:true']);
  });

  it('une seule chaîne : un tour pendant qu’une autre tourne ne relance rien en parallèle', async () => {
    let finir: () => void = () => {};
    reponses.epic = () => new Promise((r) => (finir = () => r({ etat: 'obtenu' })));
    demarrerMinuterieGratuits('seb');
    const premier = tourMaintenant();
    await vider();
    const second = tourMaintenant();
    await vider();
    expect(passages()).toEqual(['epic:jeu-a:seb:true']);
    finir();
    await premier;
    await second;
    expect(passages()).toEqual(['epic:jeu-a:seb:true', 'gog:seb:true']);
  });
});

describe('ce que +layout.svelte appelle (L1-L3)', () => {
  it('minuterieDuProfil : seulement après le démarrage, et pour un profil ouvert', async () => {
    expect(minuterieDuProfil(false, 'seb')).toBeNull();
    expect(profilDeLaMinuterie()).toBeNull();
    expect(minuterieDuProfil(true, null)).toBeNull();
    expect(profilDeLaMinuterie()).toBeNull();
    const arret = minuterieDuProfil(true, 'seb', { lireGog });
    expect(profilDeLaMinuterie()).toBe('seb');
    await tourMaintenant();
    expect(lireGog).toHaveBeenCalledWith('seb');
    arret?.();
    expect(profilDeLaMinuterie()).toBeNull();
    expect(vi.getTimerCount()).toBe(0);
  });
  it('suiviRetourAuBureau : un retour (occupé → libre, profil ouvert) montre les messages et planifie un tour', async () => {
    demarrerMinuterieGratuits('seb');
    await tourMaintenant();
    appels.length = 0;
    toasts.length = 0;
    Object.assign(profil.gratuits, { derniere: 0 });
    const suivi = suiviRetourAuBureau();
    occupeInterface = true;
    toastAuBureau('seb', 'gardé');
    suivi(false, true); // libre → libre : rien
    suivi(true, true); // occupé : rien
    expect(toasts).toEqual([]);
    occupeInterface = false;
    suivi(false, false); // libre, mais sans profil : rien
    expect(toasts).toEqual([]);
    suivi(true, true);
    suivi(false, true); // le retour
    expect(toasts.length).toBe(1);
    await vi.advanceTimersByTimeAsync(DELAI_REPRISE_MS);
    await vider();
    expect(passages()).toEqual(['epic:jeu-a:seb:true']);
  });
});

describe('+layout.svelte branche la garde, la minuterie et le retour au bureau (source)', () => {
  it('les lignes exactes', async () => {
    const { readFileSync } = await import('node:fs');
    const { resolve } = await import('node:path');
    const s = readFileSync(resolve(process.cwd(), 'src/routes/+layout.svelte'), 'utf-8');
    const lignes = s.split('\n').map((l) => l.trim());
    const a = (l: string) => expect(lignes).toContain(l);
    // L1 : la garde de l'interface voit Taodbox ET une partie (lancement, émulateur seul, serveur).
    a('if (!estMenuJeu) poserGardeInterface(() => enTaodbox || lancementImpossible());');
    // L2 : le retour au bureau suit le même « occupé », et seulement avec un profil ouvert.
    a('const occupe = enTaodbox || lancementImpossible();');
    a('const ouvert = idProfilGratuits !== null;');
    a('untrack(() => retourAuBureau(occupe, ouvert));');
    // L3 : la minuterie attend la fin du démarrage, ne dépend que du numéro du profil, et s'arrête au nettoyage.
    a('const idProfilGratuits = $derived(etat.profilOuvert?.id ?? null);');
    a('const fini = demarrageFini;');
    a('const profil = idProfilGratuits;');
    a('return untrack(() => minuterieDuProfil(fini, profil, { lireGog: (p) => gogAuDemarrage(p).catch(() => {}) })) ?? undefined;');
    // `demarrageFini` ne passe à vrai qu'APRÈS la page de `--taodbox`.
    const taodbox = s.indexOf("await goto('/taodbox');");
    const fin = s.indexOf('demarrageFini = true;');
    expect(taodbox).toBeGreaterThan(0);
    expect(fin).toBeGreaterThan(taodbox);
    expect(s.split('demarrageFini = true;').length).toBe(2);
    // Plus aucun appel direct (tout passe par les fonctions testées).
    expect(s).not.toContain('demarrerMinuterieGratuits(');
    expect(s).not.toContain('retourAuBureauGratuits(');
  });
});

describe('contre-relecture : fenêtres déjà ouvertes, clics et profils (N1, M1, M5, M8, T13, T14, T24, T26)', () => {
  it('N1 : un « Obtenir » cliqué en route : le passage automatique attend, sans rien demander ni noter', async () => {
    gratuits.enCours = 'clic';
    expect(await obtenirTout(true)).toBe('reporte');
    expect(appels).toEqual([]);
    demarrerMinuterieGratuits('seb');
    await tourMaintenant();
    // Reporté : la chaîne s'arrête là (elle repartira au tour suivant), rien n'est noté.
    expect(passages()).toEqual([]);
    expect(reglages).toEqual([]);
    expect(reglages.map(([c]) => c)).not.toContain('gratuits.essais.epic');
  });
  it('N1 : un second « Obtenir » cliqué pendant le premier est refusé avec un message clair', async () => {
    gratuits.enCours = 'autre';
    expect(await obtenir(jeu('x'), false)).toBe(false);
    expect(toasts).toEqual([[MESSAGE_OBTENTION_EPIC_EN_COURS, 'alerte']]);
    expect(passages()).toEqual([]);
  });
  it('N1 : la fenêtre de la boutique est déjà ouverte (refus « fenetre_ouverte » du cœur) : rien noté, rien dit', async () => {
    expect(motifReport({ sorte: 'refus', motif: 'passage-reporte:fenetre_ouverte' })).toBe('fenetre_ouverte');
    reponses.gog = async () => {
      throw { sorte: 'refus', motif: 'passage-reporte:fenetre_ouverte' };
    };
    demarrerMinuterieGratuits('seb');
    await tourMaintenant();
    expect(passages()).toEqual(['epic:jeu-a:seb:true', 'gog:seb:true']);
    expect(reglages.map(([c]) => c).filter((c) => c.includes('gog'))).toEqual([]);
    expect(toasts).toEqual([[bilanEpic(1), undefined]]);
  });
  it('M1 : un clic sur « Tout obtenir » avec une liste illisible le dit', async () => {
    const { api } = await import('$lib/api');
    const avant = api.gratuitsListe;
    (api as { gratuitsListe: unknown }).gratuitsListe = async () => {
      throw new Error('hors ligne');
    };
    try {
      expect(await obtenirTout(false)).toBe('echec');
      expect(toasts).toEqual([[MESSAGE_LISTE_EPIC_ILLISIBLE, 'alerte']]);
    } finally {
      (api as { gratuitsListe: unknown }).gratuitsListe = avant;
    }
  });
  it('M5 : décocher « tout seul » efface la phrase et oublie la suspension ; cocher n’y touche pas', async () => {
    profil.gratuits.suspendus.gog = true;
    expect(phraseSuspendu('gog')).toBe(PHRASES_SUSPENDU.gog);
    profil.gratuits.gog = false;
    expect(phraseSuspendu('gog')).toBeNull();
    profil.gratuits.gog = true;
    await reglerToutSeul('gog', true);
    expect(reglages).toEqual([['gratuits.gog', true]]);
    expect(profil.gratuits.suspendus.gog).toBe(true);
    await reglerToutSeul('gog', false);
    expect(reglages).toEqual([
      ['gratuits.gog', true],
      ['gratuits.gog', false],
      ['gratuits.suspendus.gog', false],
    ]);
    await reglerToutSeul('epic', false);
    expect(reglages.at(-1)).toEqual(['gratuits.auto', false]);
    await reglerToutSeul('psplus', true);
    expect(reglages.at(-1)).toEqual(['gratuits.psplus', true]);
  });
  it('T13/T14 : un clic PS Plus ou GOG fini après un changement de profil : B ne voit pas le bilan de A', async () => {
    reponses.psplus = async () => {
      etatSimule.profilOuvert = { id: 'flip' };
      return { etat: 'faite', ajoutes: 1, deja: 0, vus: 1 };
    };
    expect(await recolterPsPlus(false)).toBe('reporte');
    etatSimule.profilOuvert = { id: 'seb' };
    reponses.gog = async () => {
      etatSimule.profilOuvert = { id: 'flip' };
      return { etat: 'faite', obtenus: ['A'], deja: 0, a_finir: 0 };
    };
    expect(await recuperer('gog', false)).toBe('reporte');
    expect(toasts).toEqual([]);
    expect(reglages).toEqual([]);
  });
  it('M8 : un refus du cœur après un changement de profil, sur un clic : rien n’est dit à B', async () => {
    for (const lancer of [() => recolterPsPlus(false), () => recuperer('gog', false), () => obtenir(jeu('x'), false)]) {
      etatSimule.profilOuvert = { id: 'seb' };
      const refus = async () => {
        etatSimule.profilOuvert = { id: 'flip' };
        throw { sorte: 'refus', motif: 'Le profil ouvert a changé : Frogtend s’est arrêté là.' };
      };
      reponses.psplus = refus;
      reponses.gog = refus;
      reponses.epic = refus;
      await lancer();
    }
    expect(toasts).toEqual([]);
  });
  it('T24 : une issue « connexion » ne lève jamais la suspension', async () => {
    profil.gratuits.suspendus.gog = true;
    await noterConnexion('gog', 'connexion', 'seb');
    await noterConnexion('gog', 'erreur', 'seb');
    expect(profil.gratuits.suspendus.gog).toBe(true);
  });
  it('T26 : PS Plus reporté par le cœur en programmé : jamais compté échec, jamais montré en code brut', async () => {
    reponses.psplus = async () => {
      throw { sorte: 'refus', motif: 'passage-reporte:partie' };
    };
    expect(await recolterPsPlus(true)).toBe('reporte');
    expect(toasts).toEqual([]);
    expect(nombreToastsEnAttente()).toBe(0);
    demarrerMinuterieGratuits('seb');
    await tourMaintenant();
    expect(reglages.map(([c]) => c).filter((c) => c.includes('psplus'))).toEqual([]);
    expect(toasts.flat().join(' ')).not.toContain('passage-reporte');
  });
});

// ───────────────────────────── 0.281.0 (Seb 26/12) : Epic, état honnête, confirmation, relance ─────────────────────────────

/** Une promesse qu'on résout à la main. */
function differee<T>() {
  let resoudre!: (v: T) => void;
  const p = new Promise<T>((r) => (resoudre = r));
  return { p, resoudre };
}
const REPORT_FENETRE = { sorte: 'refus', motif: 'passage-reporte:fenetre_ouverte' };

describe('le constat du 26/12 rejoué (vérification de 🛒 Boutiques en route quand le tour part)', () => {
  it('AVANT 0.281.0, la séquence du journal : l’obtention partait pendant la vérification, qui disait « pas sûr »', async () => {
    // La forme corrigée : la vérification de la chaîne ATTEND celle de 🛒 Boutiques (une seule page cachée), puis
    // l'obtention ne part qu'APRÈS ; jamais les deux fenêtres d'Epic à la fois.
    profil.gratuits.connectes.epic = true;
    const page = differee<unknown>();
    let enRoute = 0;
    const ordre: string[] = [];
    reponses.verifier = async () => {
      enRoute++;
      ordre.push('verifier:debut');
      const r = await page.p;
      ordre.push('verifier:fin');
      enRoute--;
      return r;
    };
    reponses.epic = async () => {
      ordre.push(`obtention (vérifications en route : ${enRoute})`);
      return { etat: 'connexion' };
    };
    // 18:37:1x : 🛒 Boutiques vérifie (clic, non programmé) ; 10 s plus tard le premier tour part.
    const v = verifierEpic();
    demarrerMinuterieGratuits('seb');
    const tour = tourMaintenant();
    await vider();
    expect(ordre).toEqual(['verifier:debut']);
    expect(appels.filter((a) => a.startsWith('epic:'))).toEqual([]);
    // La page de la vérification répond : pas connecté, « Se souvenir de moi » présent.
    page.resoudre({ connecte: false, retenue: null, confirmable: true });
    await v;
    await tour;
    expect(ordre).toEqual(['verifier:debut', 'verifier:fin']);
    expect(appels.filter((a) => a.startsWith('verifier:'))).toEqual(['verifier:false']);
    // L'état est honnête : déconnecté, à confirmer, une seule phrase, un seul message.
    expect(profil.gratuits.connectes.epic).toBe(false);
    expect(gratuits.epicExpiree).toBe('seb');
    expect(etatEpicDuProfil().etat).toBe('a_confirmer');
    expect(toasts).toEqual([[MESSAGE_EPIC_A_CONFIRMER, 'alerte']]);
    // Le passage d'Epic n'a pas rouvert de page pour le redire : suspendu tout de suite (case « tout seul » cochée).
    expect(appels.filter((a) => a.startsWith('epic:'))).toEqual([]);
    expect(profil.gratuits.suspendus.epic).toBe(true);
    expect(etatEpicDuProfil().phrase).toBe(`${PHRASE_EPIC_A_CONFIRMER} ${SUFFIXE_REPRISE_EPIC}`);
  });

  it('le cœur REPORTE (fenêtre d’Epic ouverte) : rien n’est compté, la vérification programmée repart au tour suivant', async () => {
    profil.gratuits.connectes.epic = true;
    reponses.verifier = async () => {
      throw REPORT_FENETRE;
    };
    await verifierEpic({ programme: true });
    expect(appels).toEqual(['verifier:true']);
    expect(profil.gratuits.connectes.epic).toBe(true);
    expect(toasts).toEqual([]);
    // Pas de fenêtre de 6 h consommée : un nouvel essai, tout de suite.
    reponses.verifier = async () => ({ connecte: false, retenue: null, confirmable: false });
    await verifierEpic({ programme: true });
    expect(appels).toEqual(['verifier:true', 'verifier:true']);
    expect(profil.gratuits.connectes.epic).toBe(false);
    expect(etatEpicDuProfil()).toEqual({ etat: 'deconnecte', phrase: PHRASE_EPIC_EXPIREE });
  });

  it('un vrai « pas sûr » consomme les 6 h (jamais une boucle)', async () => {
    profil.gratuits.connectes.epic = true;
    await verifierEpic({ programme: true });
    await verifierEpic({ programme: true });
    expect(appels).toEqual(['verifier:true']);
  });

  it('une obtention qui commence pendant la vérification : le résultat sûr de la vérification est GARDÉ', async () => {
    profil.gratuits.connectes.epic = false;
    profil.gratuits.auto = false;
    const page = differee<unknown>();
    reponses.verifier = () => page.p;
    const v = verifierEpic();
    const o = obtenir(jeu('jeu-b'), false);
    await vider();
    // L'obtention attend la fin de la vérification (jamais les deux pages à la fois).
    expect(appels).toEqual(['verifier:false']);
    page.resoudre({ connecte: true, retenue: true, confirmable: false });
    await v;
    expect(profil.gratuits.connectes.epic).toBe(true);
    expect(await o).toBe(true);
    expect(appels).toEqual(['verifier:false', 'epic:jeu-b:seb:false']);
  });

  it('pas de vérification pendant une obtention (son résultat dira l’état) ; rien n’est compté', async () => {
    profil.gratuits.connectes.epic = true;
    gratuits.enCours = 'jeu-a';
    await verifierEpic({ programme: true });
    expect(appels).toEqual([]);
    gratuits.enCours = null;
    await verifierEpic({ programme: true });
    expect(appels).toEqual(['verifier:true']);
    await attendreVerificationEpic();
  });
});

describe('un passage « Connexion » : état expiré, un seul message', () => {
  it('le passage pose aussi l’expiration ; la vérification du même tour ne redit rien', async () => {
    reponses.epic = async () => ({ etat: 'connexion' });
    profil.gratuits.psplus = false;
    profil.gratuits.gog = false;
    // Un compte connu connecté (m-b : seul un compte qui l'a été « expire »).
    profil.gratuits.connectes.epic = true;
    demarrerMinuterieGratuits('seb');
    await tourMaintenant();
    expect(profil.gratuits.connectes.epic).toBe(false);
    expect(gratuits.epicExpiree).toBe('seb');
    expect(etatEpicDuProfil()).toEqual({ etat: 'deconnecte', phrase: `${PHRASE_EPIC_EXPIREE} ${SUFFIXE_REPRISE_EPIC}` });
    expect(toasts).toEqual([[MESSAGES_SUSPENDU.epic, 'alerte']]);
    // Une vérification qui trouve ensuite le compte déconnecté ne redit rien (même expiration).
    profil.gratuits.connectes.epic = true;
    reponses.verifier = async () => ({ connecte: false, retenue: null, confirmable: false });
    await verifierEpic({ forcer: true });
    expect(toasts).toEqual([[MESSAGES_SUSPENDU.epic, 'alerte']]);
  });

  it('un autre profil ouvert pendant le passage ne reçoit rien', async () => {
    reponses.epic = async () => {
      etatSimule.profilOuvert = { id: 'flip' };
      return { etat: 'connexion' };
    };
    expect(await obtenir(jeu('jeu-a'), true)).toBe(false);
    expect(gratuits.epicExpiree).toBeNull();
    expect(reglages).toEqual([]);
  });

  it('une reconnexion rend le message possible à la PROCHAINE expiration', async () => {
    profil.gratuits.connectes.epic = true;
    reponses.verifier = async () => ({ connecte: false, retenue: null, confirmable: false });
    await verifierEpic({ forcer: true });
    await noterConnexion('epic', 'connecte', 'seb');
    await verifierEpic({ forcer: true });
    expect(toasts).toEqual([
      [MESSAGE_SESSION_EPIC_PERDUE, 'alerte'],
      [MESSAGE_SESSION_EPIC_PERDUE, 'alerte'],
    ]);
  });

  it('un clic « Tout obtenir » qui tombe sur « Connexion » ouvre la fenêtre de connexion visible (confirmation si Epic se souvient)', async () => {
    reponses.epic = async () => ({ etat: 'connexion' });
    expect(await obtenirTout(false)).toBe('connexion');
    await vider();
    // I2 : « Se souvenir de moi » relu par le cœur (sans contacter Epic), L4 : la garde du bureau, PUIS la fenêtre.
    expect(appels.filter((a) => /^(confirmable|garde|connexion-epic)/.test(a))).toEqual(['confirmable:seb:false', 'garde', 'connexion-epic:' + appels.find((a) => a.startsWith('connexion-epic:'))!.split(':')[1]]);
    expect(toasts).toEqual([[MESSAGE_CONNEXION_EPIC, undefined, { jusquaFermeture: true }]]);
    appels.length = 0;
    toasts.length = 0;
    reponses.confirmable = async () => true;
    expect(await obtenirTout(false)).toBe('connexion');
    await vider();
    expect(appels.some((a) => a.startsWith('connexion-epic:'))).toBe(true);
    expect(toasts).toEqual([[MESSAGE_CONFIRMATION_EPIC, undefined, { jusquaFermeture: true }]]);
    expect(appels.some((a) => a.startsWith('confirmer:'))).toBe(false);
  });

  it('I2 : connecté (rien de lu), un clic qui tombe sur « Connexion » avec un compte dont Epic se souvient : « à confirmer »', async () => {
    profil.gratuits.connectes.epic = true;
    gratuits.epicConfirmable = null;
    reponses.epic = async () => ({ etat: 'connexion' });
    reponses.confirmable = async () => true;
    expect(await obtenir(jeu('jeu-a'), false)).toBe(false);
    await vider();
    expect(etatEpicDuProfil().etat).toBe('a_confirmer');
    expect(epicConfirmableDuProfil()).toBe(true);
    expect(toasts).toEqual([[MESSAGE_CONFIRMATION_EPIC, undefined, { jusquaFermeture: true }]]);
  });

  it('I2 : la page du jeu tout juste fermée compte encore : une seule nouvelle lecture, puis la fenêtre', async () => {
    reponses.epic = async () => ({ etat: 'connexion' });
    let n = 0;
    reponses.confirmable = async () => {
      if (++n === 1) throw REPORT_FENETRE;
      return true;
    };
    const fini = obtenir(jeu('jeu-a'), false);
    await vider();
    await vi.advanceTimersByTimeAsync(500);
    await fini;
    await vider();
    expect(appels.filter((a) => a.startsWith('confirmable:'))).toEqual(['confirmable:seb:false', 'confirmable:seb:false']);
    expect(toasts).toEqual([[MESSAGE_CONFIRMATION_EPIC, undefined, { jusquaFermeture: true }]]);
  });

  it('L4 : un clic qui tombe sur « Connexion » pendant qu’un jeu démarre : aucune fenêtre, le message attend le bureau', async () => {
    reponses.epic = async () => ({ etat: 'connexion' });
    reponses.confirmable = async () => true;
    occupeCoeur.code = 'lancement';
    expect(await obtenir(jeu('jeu-a'), false)).toBe(false);
    await vider();
    // Le cœur voit un lancement : aucune fenêtre, seulement le message (l'interface voit le bureau libre).
    expect(appels.some((a) => a.startsWith('connexion-epic:'))).toBe(false);
    expect(toasts).toEqual([[MESSAGE_EPIC_A_CONFIRMER, 'alerte']]);
    toasts.length = 0;
    // Une partie (vue des deux côtés) : le message attend le retour au bureau.
    occupeCoeur.code = 'partie';
    occupeInterface = true;
    expect(await obtenir(jeu('jeu-a'), false)).toBe(false);
    await vider();
    expect(appels.some((a) => a.startsWith('connexion-epic:'))).toBe(false);
    expect(toasts).toEqual([]);
    expect(nombreToastsEnAttente()).toBe(1);
    occupeInterface = false;
    occupeCoeur.code = null;
    montrerToastsEnAttente();
    expect(toasts.map((t) => t[0])).toEqual([`${PREFIXE_GARDE}${MESSAGE_EPIC_A_CONFIRMER}`]);
  });

  it('m-a : un CLIC n’est refusé que pour une partie, un lancement ou Taodbox (serveur, émulateur seul, plein écran, illisible : la fenêtre s’ouvre)', async () => {
    reponses.epic = async () => ({ etat: 'connexion' });
    for (const code of ['serveur', 'emulateur_seul', 'plein_ecran']) {
      occupeCoeur.code = code;
      appels.length = 0;
      expect(await obtenir(jeu('jeu-a'), false)).toBe(false);
      await vider();
      expect(appels.some((a) => a.startsWith('connexion-epic:')), code).toBe(true);
    }
    for (const code of ['partie', 'lancement', 'taodbox']) expect(connexionRefuseeAuClic(false, code), code).toBe(true);
    for (const code of [null, 'serveur', 'emulateur_seul', 'plein_ecran', 'illisible']) expect(connexionRefuseeAuClic(false, code), String(code)).toBe(false);
    expect(connexionRefuseeAuClic(true, null)).toBe(true);
    // Une garde illisible (le cœur ne répond pas) : la fenêtre s'ouvre aussi.
    occupeCoeur.code = null;
    occupeCoeur.pendant = () => {
      throw new Error('cœur muet');
    };
    appels.length = 0;
    expect(await obtenir(jeu('jeu-a'), false)).toBe(false);
    await vider();
    expect(appels.some((a) => a.startsWith('connexion-epic:'))).toBe(true);
  });

  it('m-b : un compte JAMAIS connecté qui tombe sur « Connexion » n’est pas dit « expiré »', async () => {
    reponses.epic = async () => ({ etat: 'connexion' });
    expect(await obtenir(jeu('jeu-a'), true)).toBe(false);
    expect(gratuits.epicExpiree).toBe(null);
    expect(etatEpicDuProfil().etat).toBe('inconnu');
    // Connu connecté : « expiré ».
    profil.gratuits.connectes.epic = true;
    expect(await obtenir(jeu('jeu-a'), true)).toBe(false);
    expect(gratuits.epicExpiree).toBe('seb');
    // Jamais connecté, mais Epic se souvient du compte (lu après un clic) : « à confirmer ».
    gratuits.epicExpiree = null;
    gratuits.epicConfirmable = null;
    reponses.confirmable = async () => true;
    expect(await obtenir(jeu('jeu-a'), false)).toBe(false);
    await vider();
    expect(etatEpicDuProfil().etat).toBe('a_confirmer');
  });

  it('en programmé, « Connexion » n’ouvre jamais de fenêtre', async () => {
    reponses.epic = async () => ({ etat: 'connexion' });
    expect(await obtenirTout(true)).toBe('connexion');
    await vider();
    expect(appels.some((a) => a.startsWith('connexion-epic:'))).toBe(false);
  });
});

describe('la confirmation automatique (chaîne programmée seulement)', () => {
  /** Le compte vu déconnecté par un passage, case « tout seul » cochée (le cas du 26/12). */
  function deconnecte() {
    gratuits.epicExpiree = 'seb';
    profil.gratuits.suspendus.epic = true;
    Object.assign(profil.gratuits, { psplus: false, gog: false });
  }

  it('« Se souvenir de moi » lu (sans contacter Epic), puis UNE confirmation ; jamais deux pendant l’ouverture', async () => {
    deconnecte();
    reponses.confirmable = async () => true;
    demarrerMinuterieGratuits('seb');
    await tourMaintenant();
    expect(appels.filter((a) => /^(confirmable|confirmer|garde)/.test(a))).toEqual(['garde', 'garde', 'confirmable:seb:true', 'garde', 'confirmer:seb']);
    expect(etatEpicDuProfil().etat).toBe('a_confirmer');
    appels.length = 0;
    await tourMaintenant();
    expect(appels.filter((a) => /^(confirmable|confirmer)/.test(a))).toEqual([]);
  });

  it('jamais si la case « tout seul » est décochée, si Epic ne se souvient pas, ou si le compte est connecté', async () => {
    deconnecte();
    profil.gratuits.auto = false;
    reponses.confirmable = async () => true;
    demarrerMinuterieGratuits('seb');
    await tourMaintenant();
    expect(appels.filter((a) => /^(confirmable|confirmer)/.test(a))).toEqual([]);
    profil.gratuits.auto = true;
    reponses.confirmable = async () => false;
    await tourMaintenant();
    expect(appels.filter((a) => /^(confirmable|confirmer)/.test(a))).toEqual(['confirmable:seb:true']);
    appels.length = 0;
    gratuits.epicConfirmable = { profil: 'seb', valeur: true };
    profil.gratuits.connectes.epic = true;
    profil.gratuits.suspendus.epic = false;
    gratuits.epicExpiree = null;
    await tourMaintenant();
    expect(appels.filter((a) => /^(confirmable|confirmer)/.test(a))).toEqual([]);
  });

  it('jamais pendant une partie ou dans Taodbox (la garde avant chaque appel), ni pendant une obtention', async () => {
    deconnecte();
    reponses.confirmable = async () => true;
    occupeInterface = true;
    demarrerMinuterieGratuits('seb');
    await tourMaintenant();
    expect(appels.filter((a) => /^(confirmable|confirmer)/.test(a))).toEqual([]);
    occupeInterface = false;
    // La garde du cœur dit « occupé » entre la lecture et le relevé : pas de relevé.
    let n = 0;
    occupeCoeur.pendant = () => {
      if (++n === 3) occupeCoeur.code = 'partie';
    };
    await tourMaintenant();
    expect(appels.filter((a) => /^(confirmable|confirmer)/.test(a))).toEqual(['confirmable:seb:true']);
    occupeCoeur.pendant = null;
    occupeCoeur.code = null;
    gratuits.enCours = 'un-jeu';
    appels.length = 0;
    await tourMaintenant();
    expect(appels.filter((a) => /^(confirmable|confirmer)/.test(a))).toEqual([]);
  });

  it('un « reporté » du cœur : réessayé au tour suivant ; un autre refus : pas cette fois', async () => {
    deconnecte();
    gratuits.epicConfirmable = { profil: 'seb', valeur: true };
    reponses.confirmer = async () => {
      throw REPORT_FENETRE;
    };
    demarrerMinuterieGratuits('seb');
    await tourMaintenant();
    await tourMaintenant();
    expect(appels.filter((a) => a.startsWith('confirmer:'))).toEqual(['confirmer:seb', 'confirmer:seb']);
    reponses.confirmer = async () => {
      throw { sorte: 'disque', motif: 'x' };
    };
    await tourMaintenant();
    await tourMaintenant();
    expect(appels.filter((a) => a.startsWith('confirmer:'))).toEqual(['confirmer:seb', 'confirmer:seb', 'confirmer:seb']);
  });
});

describe('0.282.0 : l’issue de la confirmation automatique', () => {
  /** Le compte vu déconnecté par un passage, case « tout seul » cochée, Epic qui se souvient du compte. */
  function aConfirmer() {
    gratuits.epicExpiree = 'seb';
    profil.gratuits.suspendus.epic = true;
    gratuits.epicConfirmable = { profil: 'seb', valeur: true };
    Object.assign(profil.gratuits, { psplus: false, gog: false });
  }
  const confirmations = () => appels.filter((a) => a.startsWith('confirmer:'));

  it('la liste fermée et les textes : un code inconnu compte comme « page inconnue », jamais comme une réussite', () => {
    expect([...ISSUES_CONFIRMATION_EPIC]).toEqual([
      'confirme',
      'fait_apres_connexion',
      'defi',
      'page_inconnue',
      'plusieurs_comptes',
      'delai',
      'reporte',
      'non_tente',
      'coupe',
      'interrompu',
      'a_verifier',
      'sans_souvenir',
      'deja_connecte',
      'pas_reconnecte',
      'pas_reconnecte_sign_in',
    ]);
    for (const c of ISSUES_CONFIRMATION_EPIC) expect(lireIssueConfirmationEpic(c)).toBe(c);
    for (const v of ['confirmé', '', null, undefined, 1, { k: 'confirme' }, 'CONFIRME']) expect(lireIssueConfirmationEpic(v)).toBe('page_inconnue');
    expect(PHRASE_CONFIRMATION_EPIC_EN_COURS).toBe('⏳ Frogtend confirme ton compte Epic (deux minutes au plus).');
    expect(PREFIXE_ECHEC_CONFIRMATION_EPIC).toBe('⚠ Frogtend n’a pas pu confirmer ton compte tout seul.');
    expect(MESSAGES_ECHEC_CONFIRMATION_EPIC.coupe).toBe(
      '🔑 Frogtend n’a pas pu confirmer ton compte Epic tout seul, deux fois de suite : il attend que tu le fasses toi-même une fois. Va dans 🛒 Boutiques et clique « Confirmer mon compte Epic ».',
    );
    expect(PHRASES_ECHEC_CONFIRMATION_EPIC.coupe).toBe(
      '⚠ Frogtend ne confirme plus ton compte Epic tout seul (deux essais sans succès). Clique « Confirmer mon compte Epic » ; si Epic demande ton mot de passe ou un code, tape-le toi-même : Frogtend ne voit jamais ni l’un ni l’autre. Ensuite, il le refera tout seul.',
    );
    expect(PHRASES_ECHEC_CONFIRMATION_EPIC.page_inconnue).toBe(`${PREFIXE_ECHEC_CONFIRMATION_EPIC} Epic demande de confirmer que c’est bien toi. En général, c’est un clic sur ton compte (ou sur « Continuer »), sans mot de passe : clique « Confirmer mon compte Epic ».`);
    expect(PHRASES_ECHEC_CONFIRMATION_EPIC.delai).toBe(PHRASES_ECHEC_CONFIRMATION_EPIC.page_inconnue);
    for (const t of [...Object.values(MESSAGES_ECHEC_CONFIRMATION_EPIC), ...Object.values(PHRASES_ECHEC_CONFIRMATION_EPIC)]) {
      expect(t).toContain('« Confirmer mon compte Epic »');
      expect(t.toLowerCase()).not.toContain('session');
      expect(t).not.toContain("'");
    }
    for (const t of Object.values(MESSAGES_ECHEC_CONFIRMATION_EPIC)) expect(t.startsWith('🔑 ')).toBe(true);
  });

  it('la ligne de la réussite : aujourd’hui, hier, sinon la date', () => {
    const quand = new Date(2026, 11, 27, 14, 2).getTime();
    expect(phraseReussiteConfirmationEpic(quand, new Date(2026, 11, 27, 23, 59).getTime())).toBe('Epic a demandé de confirmer ton compte aujourd’hui à 14 h 02 : Frogtend l’a fait tout seul.');
    expect(phraseReussiteConfirmationEpic(quand, new Date(2026, 11, 28, 0, 1).getTime())).toBe('Epic a demandé de confirmer ton compte hier à 14 h 02 : Frogtend l’a fait tout seul.');
    expect(phraseReussiteConfirmationEpic(new Date(2026, 11, 26, 9, 5).getTime(), new Date(2026, 11, 28, 10).getTime())).toBe('Epic a demandé de confirmer ton compte le 26/12 à 9 h 05 : Frogtend l’a fait tout seul.');
  });

  it('réussie : AUCUN message, la ligne discrète, le compte noté connecté, la suspension levée et les jeux relancés', async () => {
    aConfirmer();
    reponses.confirmer = async () => 'confirme';
    demarrerMinuterieGratuits('seb');
    await tourMaintenant();
    expect(confirmations()).toEqual(['confirmer:seb']);
    // Aucun message de la confirmation (seul celui du jeu obtenu ensuite, dans le même tour : la suspension est levée).
    expect(toasts).toEqual([['🎁 1 jeu offert obtenu sur Epic.', undefined]]);
    expect(appels).toContain('epic:jeu-a:seb:true');
    expect(profil.gratuits.connectes.epic).toBe(true);
    expect(profil.gratuits.suspendus.epic).toBe(false);
    expect(gratuits.epicExpiree).toBe(null);
    expect(reussiteConfirmationEpicDuProfil()).toMatch(/^Epic a demandé de confirmer ton compte aujourd’hui à \d{1,2} h \d{2} : Frogtend l’a fait tout seul\.$/);
    expect(etatEpicDuProfil()).toEqual({ etat: 'connecte', phrase: null });
    // Vu déconnecté plus tard : la ligne disparaît ; un autre profil ne la voit jamais.
    etatSimule.profilOuvert = { id: 'flip' };
    expect(reussiteConfirmationEpicDuProfil()).toBe(null);
  });

  it('0.285.0 : réussie APRÈS « Sign in » : traitée comme une réussite (aucun message, le compte noté connecté)', async () => {
    aConfirmer();
    reponses.confirmer = async () => 'fait_apres_connexion';
    demarrerMinuterieGratuits('seb');
    await tourMaintenant();
    expect(confirmations()).toEqual(['confirmer:seb']);
    expect(toasts).toEqual([['🎁 1 jeu offert obtenu sur Epic.', undefined]]);
    expect(profil.gratuits.connectes.epic).toBe(true);
    expect(profil.gratuits.suspendus.epic).toBe(false);
    expect(reussiteConfirmationEpicDuProfil()).toMatch(/Frogtend l’a fait tout seul\.$/);
  });

  it('relecture : « pas reconnecté » a sa cause à part (jamais « délai ») ; la parenthèse « Sign in » seulement s’il a été cliqué', async () => {
    expect(MESSAGES_ECHEC_CONFIRMATION_EPIC.pas_reconnecte_sign_in).toBe(
      '🔑 Frogtend a cliqué sur ton compte Epic (puis sur « Sign in »), mais Epic ne t’a pas reconnecté : va dans 🛒 Boutiques et clique « Confirmer mon compte Epic ».',
    );
    expect(MESSAGES_ECHEC_CONFIRMATION_EPIC.pas_reconnecte).toBe(
      '🔑 Frogtend a cliqué sur ton compte Epic, mais Epic ne t’a pas reconnecté : va dans 🛒 Boutiques et clique « Confirmer mon compte Epic ».',
    );
    for (const cause of ['pas_reconnecte', 'pas_reconnecte_sign_in'] as const) {
      oublierVerificationsEpic();
      toasts.length = 0;
      appels.length = 0;
      gratuits.causeConfirmationEpic = null;
      aConfirmer();
      reponses.confirmer = async () => cause;
      reponses.verifier = async () => ({ connecte: false, retenue: null, confirmable: true });
      demarrerMinuterieGratuits('seb');
      await tourMaintenant();
      // La vérification passe d'abord (la boutique a pu se tromper), puis UN message, celui de sa cause.
      expect(appels, cause).toContain('verifier:true');
      expect(toasts, cause).toEqual([[MESSAGES_ECHEC_CONFIRMATION_EPIC[cause], 'alerte', { jusquaFermeture: true }]]);
      expect(causeConfirmationEpicDuProfil()).toBe(cause);
      expect(etatEpicDuProfil()).toEqual({ etat: 'a_confirmer', phrase: `${PHRASES_ECHEC_CONFIRMATION_EPIC[cause]} ${SUFFIXE_REPRISE_EPIC}` });
      expect(reussiteConfirmationEpicDuProfil()).toBe(null);
      await tourMaintenant();
      expect(confirmations(), cause).toEqual(['confirmer:seb']);
      expect(toasts.length, cause).toBe(1);
    }
    // La vérification dit « connecté » : c'est la réussite, aucun message.
    oublierVerificationsEpic();
    toasts.length = 0;
    appels.length = 0;
    gratuits.causeConfirmationEpic = null;
    aConfirmer();
    reponses.confirmer = async () => 'pas_reconnecte_sign_in';
    reponses.verifier = async () => ({ connecte: true, retenue: true, confirmable: false });
    demarrerMinuterieGratuits('seb');
    await tourMaintenant();
    expect(toasts.filter((t) => String(t[0]).includes('compte'))).toEqual([]);
    expect(reussiteConfirmationEpicDuProfil()).toMatch(/Frogtend l’a fait tout seul\.$/);
  });

  it('ratée (chaque cause) : UN message au bureau qui reste jusqu’à ce qu’on le ferme, la phrase de sa cause, jamais redemandée', async () => {
    for (const cause of ['defi', 'page_inconnue', 'plusieurs_comptes', 'delai', 'coupe'] as const) {
      oublierVerificationsEpic();
      toasts.length = 0;
      appels.length = 0;
      gratuits.causeConfirmationEpic = null;
      aConfirmer();
      reponses.confirmer = async () => cause;
      demarrerMinuterieGratuits('seb');
      await tourMaintenant();
      expect(confirmations(), cause).toEqual(['confirmer:seb']);
      expect(toasts, cause).toEqual([[MESSAGES_ECHEC_CONFIRMATION_EPIC[cause], 'alerte', { jusquaFermeture: true }]]);
      expect(causeConfirmationEpicDuProfil()).toBe(cause);
      expect(etatEpicDuProfil()).toEqual({ etat: 'a_confirmer', phrase: `${PHRASES_ECHEC_CONFIRMATION_EPIC[cause]} ${SUFFIXE_REPRISE_EPIC}` });
      await tourMaintenant();
      expect(confirmations(), cause).toEqual(['confirmer:seb']);
      expect(toasts.length, cause).toBe(1);
    }
  });

  it('B1 : vu déconnecté par la vérification, case cochée : AUCUN message avant la tentative, puis UN seul (celui de l’échec)', async () => {
    profil.gratuits.connectes.epic = true;
    Object.assign(profil.gratuits, { psplus: false, gog: false });
    reponses.verifier = async () => ({ connecte: false, retenue: null, confirmable: true });
    let vusPendant: unknown[][] = [];
    let enCours: boolean | null = null;
    reponses.confirmer = async () => {
      vusPendant = toasts.map((t) => [...t]);
      enCours = confirmationEpicEnCoursDuProfil();
      return 'defi';
    };
    demarrerMinuterieGratuits('seb');
    await tourMaintenant();
    expect(vusPendant).toEqual([]);
    expect(enCours).toBe(true);
    expect(confirmationEpicEnCoursDuProfil()).toBe(false);
    expect(toasts).toEqual([[MESSAGES_ECHEC_CONFIRMATION_EPIC.defi, 'alerte', { jusquaFermeture: true }]]);
    // Le passage d'Epic suspendu ensuite ne redit rien.
    expect(profil.gratuits.suspendus.epic).toBe(true);
  });

  it('B1 : case décochée, le message de 0.281.0 tout de suite (rien n’est tenté)', async () => {
    profil.gratuits.connectes.epic = true;
    profil.gratuits.auto = false;
    reponses.verifier = async () => ({ connecte: false, retenue: null, confirmable: true });
    demarrerMinuterieGratuits('seb');
    await tourMaintenant();
    expect(confirmations()).toEqual([]);
    expect(toasts).toEqual([[MESSAGE_EPIC_A_CONFIRMER, 'alerte']]);
  });

  it('« reporte » : rien de noté ni de dit, réessayé au tour suivant ; « non_tente » : le message tu se dit (une fois), pas avant 6 h', async () => {
    aConfirmer();
    reponses.confirmer = async () => 'reporte';
    demarrerMinuterieGratuits('seb');
    await tourMaintenant();
    expect(toasts).toEqual([]);
    expect(causeConfirmationEpicDuProfil()).toBe(null);
    reponses.confirmer = async () => 'non_tente';
    await tourMaintenant();
    expect(confirmations()).toEqual(['confirmer:seb', 'confirmer:seb']);
    expect(toasts).toEqual([[MESSAGE_EPIC_A_CONFIRMER, 'alerte']]);
    expect(causeConfirmationEpicDuProfil()).toBe(null);
    await tourMaintenant();
    expect(confirmations().length).toBe(2);
    vi.setSystemTime(T0 + REESSAI_S * 1000 + 1000);
    await tourMaintenant();
    expect(confirmations().length).toBe(3);
    expect(toasts.length).toBe(1);
  });

  it('le profil change pendant la confirmation : rien n’est noté ni dit pour celui qui arrive', async () => {
    aConfirmer();
    reponses.confirmer = async () => {
      etatSimule.profilOuvert = { id: 'flip' };
      return 'defi';
    };
    demarrerMinuterieGratuits('seb');
    await tourMaintenant();
    expect(toasts).toEqual([]);
    expect(gratuits.causeConfirmationEpic).toBe(null);
    expect(gratuits.reussiteConfirmationEpic).toBe(null);
  });

  it('T01 : une expiration déjà dite : un échec ensuite ne redit rien (sa phrase seulement)', async () => {
    aConfirmer();
    reponses.confirmer = async () => 'non_tente';
    demarrerMinuterieGratuits('seb');
    await tourMaintenant();
    expect(toasts).toEqual([[MESSAGE_EPIC_A_CONFIRMER, 'alerte']]);
    vi.setSystemTime(T0 + REESSAI_S * 1000 + 1000);
    reponses.confirmer = async () => 'defi';
    await tourMaintenant();
    expect(confirmations()).toEqual(['confirmer:seb', 'confirmer:seb']);
    expect(toasts.length).toBe(1);
    expect(causeConfirmationEpicDuProfil()).toBe('defi');
  });

  it('T06 : un refus du cœur qui n’est pas « reporté » : plus jamais redemandé pendant l’ouverture, même après 6 h', async () => {
    aConfirmer();
    reponses.confirmer = async () => {
      throw { sorte: 'disque', motif: 'x' };
    };
    demarrerMinuterieGratuits('seb');
    await tourMaintenant();
    vi.setSystemTime(T0 + REESSAI_S * 1000 + 1000);
    await tourMaintenant();
    expect(confirmations()).toEqual(['confirmer:seb']);
  });

  it('U1 : un échec pendant une partie : rien montré ; au retour au bureau, montré avec PREFIXE_GARDE, jusqu’à ce qu’on le ferme', async () => {
    aConfirmer();
    reponses.confirmer = async () => {
      occupeInterface = true;
      return 'plusieurs_comptes';
    };
    demarrerMinuterieGratuits('seb');
    await tourMaintenant();
    expect(toasts).toEqual([]);
    expect(nombreToastsEnAttente()).toBe(1);
    occupeInterface = false;
    montrerToastsEnAttente();
    expect(toasts).toEqual([[`${PREFIXE_GARDE}${MESSAGES_ECHEC_CONFIRMATION_EPIC.plusieurs_comptes}`, 'alerte', { jusquaFermeture: true }]]);
  });

  it('« interrompu » (après le clic) : traité comme « non_tente » (le message tu se dit, pas avant 6 h)', async () => {
    aConfirmer();
    reponses.confirmer = async () => 'interrompu';
    demarrerMinuterieGratuits('seb');
    await tourMaintenant();
    await tourMaintenant();
    expect(confirmations()).toEqual(['confirmer:seb']);
    expect(toasts).toEqual([[MESSAGE_EPIC_A_CONFIRMER, 'alerte']]);
    expect(causeConfirmationEpicDuProfil()).toBe(null);
    vi.setSystemTime(T0 + REESSAI_S * 1000 + 1000);
    await tourMaintenant();
    expect(confirmations().length).toBe(2);
  });

  it('L1 : « a_verifier » (cookies apparus, boutique muette) : rien dit ni compté ; la vérification dit « connecté » : c’est la réussite', async () => {
    aConfirmer();
    reponses.confirmer = async () => 'a_verifier';
    reponses.verifier = async () => ({ connecte: true, retenue: true, confirmable: false });
    demarrerMinuterieGratuits('seb');
    await tourMaintenant();
    expect(appels.filter((a) => /^(confirmer|verifier)/.test(a))).toEqual(['confirmer:seb', 'verifier:true']);
    expect(toasts.filter((t) => String(t[0]).includes('compte'))).toEqual([]);
    expect(causeConfirmationEpicDuProfil()).toBe(null);
    expect(profil.gratuits.connectes.epic).toBe(true);
    expect(reussiteConfirmationEpicDuProfil()).toMatch(/Frogtend l’a fait tout seul\.$/);
  });

  it('L1 : « a_verifier » et la vérification ne dit pas « connecté » : un vrai clic a eu lieu, UN message, celui de « delai »', async () => {
    aConfirmer();
    reponses.confirmer = async () => 'a_verifier';
    reponses.verifier = async () => ({ connecte: null, retenue: null, confirmable: false });
    demarrerMinuterieGratuits('seb');
    await tourMaintenant();
    expect(appels).toContain('verifier:true');
    expect(toasts).toEqual([[MESSAGES_ECHEC_CONFIRMATION_EPIC.delai, 'alerte', { jusquaFermeture: true }]]);
    expect(causeConfirmationEpicDuProfil()).toBe('delai');
    expect(etatEpicDuProfil()).toEqual({ etat: 'a_confirmer', phrase: `${PHRASES_ECHEC_CONFIRMATION_EPIC.delai} ${SUFFIXE_REPRISE_EPIC}` });
    expect(reussiteConfirmationEpicDuProfil()).toBe(null);
    // L'épisode est pris : jamais redemandé, jamais redit.
    await tourMaintenant();
    expect(confirmations()).toEqual(['confirmer:seb']);
    expect(toasts.length).toBe(1);
  });

  it('u3 : « sans_souvenir » : plus « à confirmer », le message de l’expiration (jamais « sans mot de passe »)', async () => {
    aConfirmer();
    reponses.confirmer = async () => 'sans_souvenir';
    demarrerMinuterieGratuits('seb');
    await tourMaintenant();
    expect(gratuits.epicConfirmable).toEqual({ profil: 'seb', valeur: false });
    expect(toasts).toEqual([[MESSAGE_SESSION_EPIC_PERDUE, 'alerte']]);
    expect(String(toasts[0][0])).not.toContain('sans mot de passe');
    expect(etatEpicDuProfil().etat).toBe('deconnecte');
  });

  it('u3 : « deja_connecte » : la vérification forcée, aucun message', async () => {
    aConfirmer();
    reponses.confirmer = async () => 'deja_connecte';
    reponses.verifier = async () => ({ connecte: true, retenue: true, confirmable: false });
    demarrerMinuterieGratuits('seb');
    await tourMaintenant();
    expect(appels.filter((a) => /^(confirmer|verifier)/.test(a))).toEqual(['confirmer:seb', 'verifier:true']);
    expect(toasts.filter((t) => String(t[0]).includes('confirmer'))).toEqual([]);
    expect(profil.gratuits.connectes.epic).toBe(true);
    expect(reussiteConfirmationEpicDuProfil()).toBe(null);
  });

  it('une connexion vue ensuite oublie la cause et la tentative (la prochaine déconnexion repart de zéro)', async () => {
    aConfirmer();
    reponses.confirmer = async () => 'delai';
    demarrerMinuterieGratuits('seb');
    await tourMaintenant();
    expect(causeConfirmationEpicDuProfil()).toBe('delai');
    await noterConnexion('epic', 'connecte', 'seb');
    expect(causeConfirmationEpicDuProfil()).toBe(null);
    await noterConnexion('epic', 'connexion', 'seb');
    aConfirmer();
    appels.length = 0;
    await tourMaintenant();
    expect(confirmations()).toEqual(['confirmer:seb']);
  });
});

describe('les jeux offerts en attente partent juste après une reconnexion', () => {
  it('UN tour court (2 min) après déconnecté → connecté, seulement case cochée, pour la minuterie de ce profil', async () => {
    gratuits.epicExpiree = 'seb';
    profil.gratuits.suspendus.epic = true;
    demarrerMinuterieGratuits('seb');
    await vi.advanceTimersByTimeAsync(DELAI_PREMIER_TOUR_MS);
    await vider();
    appels.length = 0;
    await noterConnexion('epic', 'connecte', 'seb');
    expect(profil.gratuits.suspendus.epic).toBe(false);
    await vi.advanceTimersByTimeAsync(DELAI_REPRISE_MS - 1);
    expect(passages()).toEqual([]);
    await vi.advanceTimersByTimeAsync(1);
    await vider();
    expect(passages()).toContain('epic:jeu-a:seb:true');
    // Pas de boucle : une 2e connexion vue (sans déconnexion entre-temps) ne planifie rien.
    appels.length = 0;
    await noterConnexion('epic', 'connecte', 'seb');
    await vi.advanceTimersByTimeAsync(DELAI_REPRISE_MS);
    await vider();
    expect(passages()).toEqual([]);
  });

  it('rien sans déconnexion vue, case décochée, autre profil, ou sans minuterie', async () => {
    demarrerMinuterieGratuits('seb');
    // Jamais vu déconnecté (premier passage d'un compte) : pas une reconnexion.
    expect(relancerApresReconnexion('flip')).toBe(false);
    profil.gratuits.auto = false;
    expect(relancerApresReconnexion('seb')).toBe(false);
    profil.gratuits.auto = true;
    expect(relancerApresReconnexion('seb')).toBe(true);
    arreterMinuterieGratuits();
    expect(relancerApresReconnexion('seb')).toBe(false);
  });
});

describe('0.284.0 : la confirmation part 2 min après la vérification qui voit Epic « à confirmer »', () => {
  const confirmations = () => appels.filter((a) => a.startsWith('confirmer:'));
  /** Le premier tour passe sans rien savoir d'Epic (l'étape « confirmation » n'a rien à faire), puis la vérification de
   * 🛒 Boutiques voit le compte « pas connecté, à confirmer » (le constat du 27/12). */
  async function premierTourPuisVerification(o: { confirmable?: boolean } = {}) {
    Object.assign(profil.gratuits, { psplus: false, gog: false, derniere: S0 });
    demarrerMinuterieGratuits('seb');
    await vi.advanceTimersByTimeAsync(DELAI_PREMIER_TOUR_MS);
    await vider();
    expect(confirmations()).toEqual([]);
    reponses.verifier = async () => ({ connecte: false, retenue: null, confirmable: o.confirmable ?? true });
    await verifierEpic();
    appels.length = 0;
  }

  it('UN tour 2 min après la vérification confirme le compte ; ensuite rien jusqu’au tic suivant (jamais une boucle)', async () => {
    reponses.confirmer = async () => 'page_inconnue';
    await premierTourPuisVerification();
    await vi.advanceTimersByTimeAsync(DELAI_REPRISE_MS - 1);
    await vider();
    expect(appels).toEqual([]);
    await vi.advanceTimersByTimeAsync(1);
    await vider();
    expect(confirmations()).toEqual(['confirmer:seb']);
    // Une nouvelle vérification « à confirmer » après la tentative ne replanifie rien (déjà tentée pendant cette
    // ouverture) ; plus aucun tour jusqu'au tic suivant (30 min après le démarrage).
    await verifierEpic({ forcer: true });
    expect(relancerApresVerification('seb')).toBe(false);
    appels.length = 0;
    await vi.advanceTimersByTimeAsync(PERIODE_TOUR_MS - DELAI_PREMIER_TOUR_MS - DELAI_REPRISE_MS - 1000);
    await vider();
    expect(appels).toEqual([]);
  });

  it('rien si Epic ne se souvient pas du compte (pas « à confirmer »)', async () => {
    await premierTourPuisVerification({ confirmable: false });
    await vi.advanceTimersByTimeAsync(DELAI_REPRISE_MS);
    await vider();
    expect(appels).toEqual([]);
  });

  it('rien si la case « tout seul » d’Epic est décochée', async () => {
    profil.gratuits.auto = false;
    await premierTourPuisVerification();
    await vi.advanceTimersByTimeAsync(DELAI_REPRISE_MS);
    await vider();
    expect(appels).toEqual([]);
    expect(relancerApresVerification('seb')).toBe(false);
  });

  it('relecture M4 : une vérification DE la chaîne (programmée) ne planifie rien : la confirmation suit dans le même tour', async () => {
    Object.assign(profil.gratuits, { psplus: false, gog: false, derniere: S0 });
    profil.gratuits.connectes.epic = true;
    reponses.verifier = async () => ({ connecte: false, retenue: null, confirmable: true });
    reponses.confirmer = async () => 'page_inconnue';
    demarrerMinuterieGratuits('seb');
    await vi.advanceTimersByTimeAsync(DELAI_PREMIER_TOUR_MS);
    await vider();
    expect(appels.filter((a) => a.startsWith('verifier:') || a.startsWith('confirmer:'))).toEqual(['verifier:true', 'confirmer:seb']);
    appels.length = 0;
    await vi.advanceTimersByTimeAsync(DELAI_REPRISE_MS + 60_000);
    await vider();
    expect(appels).toEqual([]);
    expect(relancerApresVerification('flip', false)).toBe(false);
    expect(relancerApresVerification('seb', true)).toBe(false);
  });

  it('relecture M4 : une vérification de 🛒 Boutiques qui finit PENDANT une chaîne : un tour 2 min après la fin de la chaîne', async () => {
    Object.assign(profil.gratuits, { psplus: false, gog: true, gogDernier: 0, derniere: S0 });
    let finirGog: (v: unknown) => void = () => {};
    reponses.gog = () => new Promise((r) => (finirGog = r));
    reponses.confirmer = async () => 'page_inconnue';
    demarrerMinuterieGratuits('seb');
    await vi.advanceTimersByTimeAsync(DELAI_PREMIER_TOUR_MS);
    await vider();
    expect(appels).toContain('gog:seb:true');
    // La chaîne attend GOG ; la vérification de 🛒 Boutiques voit Epic « à confirmer » pendant ce temps.
    reponses.verifier = async () => ({ connecte: false, retenue: null, confirmable: true });
    await verifierEpic();
    appels.length = 0;
    await vi.advanceTimersByTimeAsync(DELAI_REPRISE_MS);
    await vider();
    expect(confirmations()).toEqual([]);
    finirGog({ etat: 'aucun', obtenus: [], deja: 0, a_finir: 0 });
    await vider();
    await vi.advanceTimersByTimeAsync(DELAI_REPRISE_MS - 1);
    await vider();
    expect(confirmations()).toEqual([]);
    await vi.advanceTimersByTimeAsync(1);
    await vider();
    expect(confirmations()).toEqual(['confirmer:seb']);
  });

  it('relecture M5 : une vérification qui voit le compte CONNECTÉ ne planifie rien, même « confirmable »', async () => {
    Object.assign(profil.gratuits, { psplus: false, gog: false, derniere: S0 });
    demarrerMinuterieGratuits('seb');
    await vi.advanceTimersByTimeAsync(DELAI_PREMIER_TOUR_MS);
    await vider();
    reponses.verifier = async () => ({ connecte: true, retenue: true, confirmable: true });
    await verifierEpic();
    appels.length = 0;
    await vi.advanceTimersByTimeAsync(DELAI_REPRISE_MS);
    await vider();
    expect(appels).toEqual([]);
  });

  it('jamais pour un autre profil, ni sans minuterie ; un seul tour planifié même appelé deux fois', async () => {
    demarrerMinuterieGratuits('seb');
    expect(relancerApresVerification('flip')).toBe(false);
    expect(relancerApresVerification('seb')).toBe(true);
    expect(relancerApresVerification('seb')).toBe(true);
    Object.assign(profil.gratuits, { psplus: false, gog: false, derniere: S0 });
    appels.length = 0;
    await vi.advanceTimersByTimeAsync(DELAI_REPRISE_MS);
    await vider();
    expect(appels.filter((a) => a === 'garde').length).toBe(1);
    arreterMinuterieGratuits();
    expect(relancerApresVerification('seb')).toBe(false);
  });
});

describe('0.281.0, corrections des relectures : boutons, attentes et états', () => {
  it('I1 : pendant une obtention (un clic ou « Tout obtenir »), « Se connecter » et « Confirmer » sont refusés', async () => {
    gratuits.enCours = 'jeu-a';
    await connexionEpic();
    await confirmerCompteEpic();
    gratuits.enCours = null;
    gratuits.toutEpic = true;
    await connexionEpic();
    expect(appels.some((a) => a.startsWith('connexion-epic:'))).toBe(false);
    expect(toasts).toEqual([
      [MESSAGE_OBTENTION_EPIC_EN_COURS, 'alerte'],
      [MESSAGE_OBTENTION_EPIC_EN_COURS, 'alerte'],
      [MESSAGE_OBTENTION_EPIC_EN_COURS, 'alerte'],
    ]);
    gratuits.toutEpic = false;
    await connexionEpic();
    expect(appels.some((a) => a.startsWith('connexion-epic:'))).toBe(true);
  });

  it('m1 : « Tout obtenir » se voit d’un bout à l’autre (même entre deux jeux)', async () => {
    reponses.liste = [
      { slug: 'jeu-a', titre: 'Jeu A', obtenu: false },
      { slug: 'jeu-b', titre: 'Jeu B', obtenu: false },
    ];
    const vus: boolean[] = [];
    reponses.epic = async () => {
      vus.push(gratuits.toutEpic);
      return { etat: 'obtenu' };
    };
    const fini = obtenirTout(false);
    expect(gratuits.toutEpic).toBe(true);
    await fini;
    expect(vus).toEqual([true, true]);
    expect(gratuits.toutEpic).toBe(false);
  });

  it('I4 : la lecture de « Se souvenir de moi » passe par l’attente commune : un « Obtenir » attend sa fin', async () => {
    gratuits.epicExpiree = 'seb';
    let finir: (v: boolean | null) => void = () => {};
    reponses.confirmable = () => new Promise((r) => (finir = r));
    const lecture = lireConfirmableEpic(true);
    await vider();
    expect(verificationEpicEnCoursDuProfil()).toBe(true);
    const clic = obtenir(jeu('jeu-a'), false);
    await vider();
    expect(passages()).toEqual([]);
    finir(true);
    await lecture;
    await clic;
    expect(appels.filter((a) => /^(confirmable|epic):/.test(a))).toEqual(['confirmable:seb:true', 'epic:jeu-a:seb:false']);
    expect(verificationEpicEnCoursDuProfil()).toBe(false);
  });

  it('l’attente de la vérification se voit (profil ouvert seulement), avec le jeu qui attend', async () => {
    let finir: (v: unknown) => void = () => {};
    reponses.verifier = () => new Promise((r) => (finir = r));
    const v = verifierEpic();
    await vider();
    expect(gratuits.verificationEpic).toBe('seb');
    expect(verificationEpicEnCoursDuProfil()).toBe(true);
    etatSimule.profilOuvert = { id: 'flip' };
    expect(verificationEpicEnCoursDuProfil()).toBe(false);
    etatSimule.profilOuvert = { id: 'seb' };
    finir({ connecte: null, retenue: null, confirmable: false });
    await v;
    expect(gratuits.verificationEpic).toBe(null);
    expect(phraseAttenteEpic(false, 'Jeu A')).toBe(null);
    expect(phraseAttenteEpic(true, 'Jeu A')).toBe('⏳ Frogtend vérifie ton compte Epic (30 secondes au plus), puis il obtient « Jeu A » tout seul.');
    expect(phraseAttenteEpic(true, null)).toBe('⏳ Frogtend vérifie ton compte Epic (30 secondes au plus).');
  });

  it('L6 : une vérification qui échoue ne fait jamais échouer l’obtention qui l’attend', async () => {
    // La 1re écriture d'un réglage échoue : la vérification (qui note « connecté ») est rejetée.
    let fois = 0;
    surReglage.f = () => {
      if (fois++ === 0) throw new Error('disque');
    };
    reponses.verifier = async () => ({ connecte: true, retenue: true, confirmable: false });
    const v = verifierEpic().catch(() => 'rejetée');
    const clic = obtenir(jeu('jeu-a'), false);
    expect(await v).toBe('rejetée');
    expect(await clic).toBe(true);
    expect(passages()).toEqual(['epic:jeu-a:seb:false']);
    expect(toasts.some((t) => String(t[0]).startsWith('Impossible'))).toBe(false);
    await expect(attendreVerificationEpic()).resolves.toBeUndefined();
  });

  it('L3 : la chaîne ne demande jamais la confirmation pendant une vérification en route', async () => {
    gratuits.epicExpiree = 'seb';
    profil.gratuits.suspendus.epic = true;
    Object.assign(profil.gratuits, { psplus: false, gog: false });
    gratuits.epicConfirmable = { profil: 'seb', valeur: true };
    let finir: (v: unknown) => void = () => {};
    reponses.verifier = () => new Promise((r) => (finir = r));
    const v = verifierEpic({ forcer: true });
    await vider();
    demarrerMinuterieGratuits('seb');
    await tourMaintenant();
    expect(appels.some((a) => a.startsWith('confirmer:'))).toBe(false);
    finir({ connecte: null, retenue: null, confirmable: false });
    await v;
    await tourMaintenant();
    expect(appels.filter((a) => a.startsWith('confirmer:'))).toEqual(['confirmer:seb']);
  });

  it('T3 : « Se souvenir de moi » lu pour un autre profil ne vaut rien pour le profil ouvert', () => {
    gratuits.epicConfirmable = { profil: 'flip', valeur: true };
    gratuits.epicExpiree = 'seb';
    expect(epicConfirmableDuProfil()).toBe(null);
    expect(etatEpicDuProfil().etat).toBe('deconnecte');
    gratuits.epicConfirmable = { profil: 'seb', valeur: true };
    expect(epicConfirmableDuProfil()).toBe(true);
  });

  it('T6 : le bureau n’est plus libre juste avant le relevé : la chaîne s’arrête (aucun passage lancé)', async () => {
    gratuits.epicExpiree = 'seb';
    profil.gratuits.suspendus.epic = false;
    profil.gratuits.connectes.epic = false;
    gratuits.epicConfirmable = { profil: 'seb', valeur: true };
    // Occupé SEULEMENT à la garde de l'étape (2e appel), libre ensuite : la chaîne doit s'arrêter là (sinon PS Plus et
    // GOG partiraient au tour suivant de la garde).
    let n = 0;
    occupeCoeur.pendant = () => {
      n++;
      occupeCoeur.code = n === 2 ? 'partie' : null;
    };
    demarrerMinuterieGratuits('seb');
    await tourMaintenant();
    expect(n).toBe(2);
    expect(appels.some((a) => a.startsWith('confirmer:'))).toBe(false);
    expect(passages()).toEqual([]);
  });

  it('m9 : la fenêtre de connexion annonce « connecté » d’un compte vu expiré (sans suspension) : c’est une reconnexion', async () => {
    gratuits.epicExpiree = 'seb';
    profil.gratuits.suspendus.epic = false;
    // Le passage d'Epic n'est pas dû au premier tour (il suspendrait Epic : la reconnexion se verrait par là).
    Object.assign(profil.gratuits, { psplus: false, gog: false, derniere: S0 });
    demarrerMinuterieGratuits('seb');
    await vi.advanceTimersByTimeAsync(DELAI_PREMIER_TOUR_MS);
    await vider();
    expect(profil.gratuits.suspendus.epic).toBe(false);
    profil.gratuits.derniere = 0;
    await connexionEpic();
    appels.length = 0;
    ecoutes.get('gratuits-connecte')!({ payload: { boutique: 'epic', profil: 'seb' } });
    await vider();
    expect(gratuits.epicExpiree).toBe(null);
    await vi.advanceTimersByTimeAsync(DELAI_REPRISE_MS);
    await vider();
    expect(passages()).toContain('epic:jeu-a:seb:true');
  });
});

describe('les textes de 0.281.0', () => {
  it('le préfixe des messages gardés est juste aussi après Taodbox sans partie', () => {
    expect(PREFIXE_GARDE).toBe('Gardé pour ton retour au bureau : ');
    expect(PREFIXE_GARDE).not.toContain('partie');
  });
});
