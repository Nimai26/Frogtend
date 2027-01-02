// 0.294.0 (Seb, 30/12 : « le bouton récupéré est loin du jeu ») : le jeu offert GOG a son bouton « 🎁 Récupérer »
// SOUS sa carte (bureau et canapé), « ✅ Dans ta bibliothèque » une fois pris (gardé dans le profil), aucun bouton sans
// jeu offert ; « 🎁 Tout obtenir » d'Epic n'est vert que s'il reste un jeu à obtenir.
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { OffreGratuite, Recolte } from '$lib/api';

const f = vi.hoisted(() => ({
  recolte: null as unknown as Recolte,
  reglages: [] as [string, unknown][],
  profil: { gratuits: { gogBiblio: [] as string[], connectes: { gog: true } } } as { gratuits: Record<string, unknown> & { gogBiblio: string[] } },
}));
vi.mock('$lib/api', () => ({
  api: {
    gratuitsRecuperer: async () => f.recolte,
    gratuitsOffres: async () => null,
  },
}));
vi.mock('$lib/etat.svelte', () => ({
  etat: {
    get profilOuvert() {
      return { id: 'seb' };
    },
    get profil() {
      return f.profil;
    },
  },
  reglerProfil: async (cle: string, v: unknown) => {
    f.reglages.push([cle, v]);
    if (cle === 'gratuits.gogBiblio') f.profil.gratuits.gogBiblio = v as string[];
  },
}));
vi.mock('$lib/dialogues/fenetres.svelte', () => ({ toast: () => 1, confirmer: async () => false, fermerToast: () => {} }));
vi.mock('$lib/taodbox/canape', () => ({ auCanape: () => false }));

const { cleOffreGog, gogDansBibliotheque, gogPrisPar, gratuits, recuperer, resteAObtenir } = await import('./gratuits.svelte');

const offre = (x: Partial<OffreGratuite> = {}): OffreGratuite => ({
  boutique: 'gog',
  titre: 'Anna’s Quest',
  ids: { epic_slug: null, epic_namespace: null, gog_slug: 'annas_quest', ps_concept_id: null },
  url: null,
  debut: null,
  fin: null,
  fin_approx: false,
  jaquette: null,
  type: 'jeu',
  recuperation: 'compte',
  boutique_cible: null,
  abonnement: null,
  plateformes: [],
  a_venir: false,
  coffre: false,
  ...x,
});
const recolte = (x: Partial<Recolte> = {}): Recolte => ({ etat: 'faite', obtenus: [], deja: 0, a_finir: 0, ...x });

const lire = (p: string) => readFileSync(resolve(process.cwd(), p), 'utf8').replace(/\r\n/g, '\n');

beforeEach(() => {
  f.reglages = [];
  f.profil.gratuits.gogBiblio = [];
  gratuits.boutique = null;
  gratuits.lectureGog = false;
  gratuits.offres = { offres: [offre(), offre({ titre: 'Plus tard', ids: { ...offre().ids, gog_slug: 'plus_tard' }, a_venir: true })] } as never;
});

describe('GOG : le jeu offert et sa carte', () => {
  it('la clé : le slug GOG, sinon le titre', () => {
    expect(cleOffreGog(offre())).toBe('annas_quest');
    expect(cleOffreGog(offre({ ids: { ...offre().ids, gog_slug: '  ' } }))).toBe('Anna’s Quest');
  });

  it('un passage qui récupère le jeu, ou le trouve déjà là : pris ; sinon non', () => {
    expect(gogPrisPar(recolte({ obtenus: ['Anna’s Quest'] }))).toBe(true);
    expect(gogPrisPar(recolte({ deja: 1 }))).toBe(true);
    expect(gogPrisPar(recolte())).toBe(false);
    expect(gogPrisPar(recolte({ etat: 'aucun', deja: 1 }))).toBe(false);
    expect(gogPrisPar(recolte({ etat: 'connexion' }))).toBe(false);
  });

  it('« Récupérer » réussi : le jeu offert EN COURS est gardé dans le profil (jamais celui à venir), la carte dit « Dans ta bibliothèque »', async () => {
    expect(gogDansBibliotheque(offre())).toBe(false);
    f.recolte = recolte({ obtenus: ['Anna’s Quest'] });
    await recuperer('gog', false);
    expect(f.reglages).toContainEqual(['gratuits.gogBiblio', ['annas_quest']]);
    expect(gogDansBibliotheque(offre())).toBe(true);
    // Deuxième passage « déjà là » : pas de doublon.
    f.recolte = recolte({ deja: 1 });
    await recuperer('gog', false);
    expect(f.profil.gratuits.gogBiblio).toEqual(['annas_quest']);
  });

  it('une connexion à refaire, ou rien de pris : rien n’est gardé', async () => {
    f.recolte = recolte({ etat: 'connexion' });
    await recuperer('gog', false);
    f.recolte = recolte();
    await recuperer('gog', false);
    expect(f.reglages.filter(([c]) => c === 'gratuits.gogBiblio')).toEqual([]);
  });

  it('bureau et canapé : le bouton est SOUS la carte (dans `gogAction`), plus dans la tête du bloc GOG', () => {
    for (const p of ['src/routes/boutiques/+page.svelte', 'src/routes/taodbox/boutiques/+page.svelte']) {
      const t = lire(p);
      const action = t.slice(t.indexOf('{#snippet gogAction('), t.indexOf('{/snippet}', t.indexOf('{#snippet gogAction(')));
      expect(action, p).toContain('{#if gogDansBibliotheque(o)}');
      expect(action, p).toContain('✅ Dans ta bibliothèque');
      expect(action, p).toContain("recuperer('gog', false)");
      expect(t.match(/recuperer\('gog', false\)/g)?.length, p).toBe(1);
      expect(t, p).toContain('{@render carteOffre(o, gogAction)}');
    }
  });
});

describe('Epic : « 🎁 Tout obtenir » vert seulement s’il reste un jeu à obtenir', () => {
  it('pur', () => {
    expect(resteAObtenir([])).toBe(false);
    expect(resteAObtenir([{ obtenu: true }, { obtenu: true }])).toBe(false);
    expect(resteAObtenir([{ obtenu: true }, { obtenu: false }])).toBe(true);
  });

  it('bureau et canapé : la classe « primary » suit `resteAObtenir`', () => {
    for (const p of ['src/routes/boutiques/+page.svelte', 'src/routes/taodbox/boutiques/+page.svelte']) {
      expect(lire(p), p).toMatch(/<button class="btn" class:primary=\{resteAObtenir\(gratuits\.liste\)\} data-tout-epic/);
    }
  });
});
