// 0.286.0 (Seb 29/12 « avoir les deux ») : « Ajouter » sous chaque jeu PS Plus du mois, par la même commande, avec un
// seul concept ; la carte dit ensuite « Dans ta bibliothèque » si le bilan le dit.
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const appels: unknown[][] = [];
let reponse: unknown = { etat: 'faite', ajoutes: 1, deja: 0, vus: 1 };
const etatSimule = vi.hoisted(() => ({ profilOuvert: { id: 'seb' } as { id: string } | null, profil: { gratuits: { connectes: { psplus: true }, psplusBiblio: [] as string[] }, boutiquesPc: { possedes: '' } } }));
const ecritures: [string, unknown][] = [];
vi.mock('$lib/api', () => ({ api: { gratuitsPsPlus: async (...a: unknown[]) => (appels.push(a), reponse) } }));
vi.mock('$lib/etat.svelte', () => ({
  etat: etatSimule,
  reglerProfil: async (chemin: string, v: unknown) => {
    ecritures.push([chemin, v]);
    if (chemin === 'gratuits.psplusBiblio') etatSimule.profil.gratuits.psplusBiblio = v as string[];
  },
}));
vi.mock('$lib/dialogues/fenetres.svelte', () => ({ toast: () => {}, confirmer: async () => false, fermerToast: () => {} }));

const { etatConnexionPsPlus, gratuits, messagePsPlus, PSPLUS_BIBLIO_MAX, psplusDansBibliotheque, recolterPsPlus } = await import('./gratuits.svelte');

beforeEach(() => {
  appels.length = 0;
  ecritures.length = 0;
  etatSimule.profil.gratuits.psplusBiblio = [];
  etatSimule.profilOuvert = { id: 'seb' };
  reponse = { etat: 'faite', ajoutes: 1, deja: 0, vus: 1 };
});

describe('PS Plus jeu par jeu', () => {
  it('le bouton d’un jeu passe son concept ; « Ajouter les jeux du mois » n’en passe aucun', async () => {
    await recolterPsPlus(false, '217012');
    await recolterPsPlus(false);
    expect(appels).toEqual([['seb', false, '217012'], ['seb', false]]);
  });

  it('ajouté ou déjà là : « Dans ta bibliothèque », pour CE profil seulement', async () => {
    await recolterPsPlus(false, '217012');
    expect(psplusDansBibliotheque('217012')).toBe(true);
    expect(psplusDansBibliotheque('1')).toBe(false);
    // Gardé dans les réglages du profil (relus à la prochaine ouverture), pas seulement en mémoire.
    expect(ecritures).toEqual([['gratuits.psplusBiblio', ['217012']]]);
    // Un autre profil a ses propres réglages : rien n'y est vu.
    etatSimule.profilOuvert = { id: 'flip' };
    etatSimule.profil.gratuits.psplusBiblio = [];
    expect(psplusDansBibliotheque('217012')).toBe(false);
    etatSimule.profilOuvert = null;
    etatSimule.profil.gratuits.psplusBiblio = ['217012'];
    expect(psplusDansBibliotheque('217012')).toBe(false);
  });

  it('0.286.2 : la liste gardée reste courte et sans doublon (essai de Seb, Amnesia oublié)', async () => {
    etatSimule.profil.gratuits.psplusBiblio = Array.from({ length: PSPLUS_BIBLIO_MAX }, (_, i) => String(i));
    await recolterPsPlus(false, '3');
    await recolterPsPlus(false, '999');
    const l = etatSimule.profil.gratuits.psplusBiblio;
    expect(l.length).toBe(PSPLUS_BIBLIO_MAX);
    expect(l.slice(-2)).toEqual(['3', '999']);
    expect(l.filter((c) => c === '3').length).toBe(1);
    expect(l).not.toContain('0');
  });

  it('rien d’ajouté (aucun bouton, connexion, erreur) : pas de « Dans ta bibliothèque »', async () => {
    for (const r of [{ etat: 'faite', ajoutes: 0, deja: 0, vus: 1 }, { etat: 'connexion' }, { etat: 'aucun' }]) {
      reponse = r;
      await recolterPsPlus(false, '217012');
      expect(psplusDansBibliotheque('217012'), JSON.stringify(r)).toBe(false);
    }
    expect(ecritures.filter(([c]) => c === 'gratuits.psplusBiblio')).toEqual([]);
  });

  it('0.286.1 : une fiche vue sans aucun bouton ne prouve PAS la connexion (essai de Seb, 29/12)', () => {
    expect(etatConnexionPsPlus({ etat: 'faite', ajoutes: 0, deja: 0, vus: 1 } as never)).toBe('inconnu');
    expect(etatConnexionPsPlus({ etat: 'faite', ajoutes: 1, deja: 0, vus: 1 } as never)).toBe('faite');
    expect(etatConnexionPsPlus({ etat: 'faite', ajoutes: 0, deja: 2, vus: 2 } as never)).toBe('faite');
    expect(etatConnexionPsPlus({ etat: 'connexion' } as never)).toBe('connexion');
    expect(messagePsPlus({ etat: 'faite', ajoutes: 0, deja: 0, vus: 1 } as never).texte).toContain('Es-tu connecté ?');
  });

  it('un passage en cours : un second clic ne part pas, et les boutons sont aria-disabled (jamais disabled)', async () => {
    gratuits.psplusEnCours = true;
    expect(await recolterPsPlus(false, '217012')).toBe('reporte');
    expect(appels).toEqual([]);
    gratuits.psplusEnCours = false;
    const page = readFileSync(resolve(process.cwd(), 'src/routes/boutiques/+page.svelte'), 'utf8');
    expect(page).toContain('aria-disabled={gratuits.psplusEnCours} onclick={() => o.ids.ps_concept_id && recolterPsPlus(false, o.ids.ps_concept_id)}');
    expect(page).toContain("onclick={() => recolterPsPlus(false)} aria-disabled={gratuits.psplusEnCours}");
    expect(page).not.toMatch(/\sdisabled=\{gratuits\.psplus/);
  });
});

describe('le partage de la liste Prime : un oui par profil', () => {
  const bloc = readFileSync(resolve(process.cwd(), 'src/lib/boutiques/BlocAmazonLuna.svelte'), 'utf8');
  it('la question, deux boutons, et un lien pour changer d’avis ; jamais de modale native', () => {
    expect(bloc).toContain('Partager avec Firehouse la liste des offres Prime que Frogtend lit (titres, images, dates, liens ; rien de ton compte), pour toute la famille ?');
    expect(bloc).toContain("onclick={() => choisir('oui')}>Oui, partager</button>");
    expect(bloc).toContain("onclick={() => choisir('non')}>Non</button>");
    expect(bloc).toContain("{#if partage === '' || redemander}");
    expect(bloc).toContain('onclick={changerAvis}>Changer d’avis</button>');
    expect(bloc).not.toMatch(/\b(alert|confirm|prompt)\(|onfocus/);
  });
  it('le réglage par défaut est « pas encore demandé » (aucun envoi)', async () => {
    const { DEFAUTS_PROFIL } = await vi.importActual<typeof import('$lib/reglages/reglages')>('$lib/reglages/reglages');
    expect(DEFAUTS_PROFIL.gratuits.partagePrime).toBe('');
  });
});
