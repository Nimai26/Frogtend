// Le script du jeu offert de GOG (src-tauri/ressources/gratuits/gog.js), EXÉCUTÉ avec des réponses de GOG simulées
// (relecture du 30/12) : connexion lue par le seul `isLoggedIn`, `{}` accepté seulement sur un statut OK, jamais un
// morceau de page brute dans le motif, et seul un « déconnecté » dit par GOG vaut « connexion ».
import { describe, expect, it } from 'vitest';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';

const SOURCE = readFileSync(resolve(__dirname, '../../../src-tauri/ressources/gratuits/gog.js'), 'utf-8');

interface Reponse {
  status: number;
  corps: string;
}

/** Lance le script avec `userData` et `claim` simulés ; rend le bilan écrit dans le titre, et les adresses appelées. */
async function lancer(userData: Reponse | 'reseau', claim: Reponse, banniere: string | null = null) {
  const appels: string[] = [];
  const doc = {
    title: '',
    querySelector: (s: string) => {
      if (!banniere) return null;
      if (s === '#giveaway') return { closest: () => ({ innerText: banniere, querySelector: () => null }), parentElement: null };
      if (s === '.giveaway__content-header') return { innerText: banniere };
      return null;
    },
  };
  const repondre = (x: Reponse) => ({ status: x.status, ok: x.status >= 200 && x.status < 300, text: async () => x.corps, json: async () => JSON.parse(x.corps) });
  const fetchSimule = async (adresse: string) => {
    appels.push(adresse);
    if (adresse === '/userData.json') {
      if (userData === 'reseau') throw new Error('réseau');
      return repondre(userData);
    }
    if (adresse === '/giveaway/claim') return repondre(claim);
    throw new Error('adresse inattendue : ' + adresse);
  };
  const tout = (f: () => void) => {
    f();
    return 0;
  };
  new Function('window', 'document', 'location', 'fetch', 'setTimeout', SOURCE)({}, doc, { hostname: 'www.gog.com' }, fetchSimule, tout);
  for (let i = 0; i < 200 && !doc.title; i++) await new Promise((ok) => setImmediate(ok));
  expect(doc.title.startsWith('FROGTEND:')).toBe(true);
  return { bilan: JSON.parse(doc.title.slice('FROGTEND:'.length)), appels };
}

const connecte: Reponse = { status: 200, corps: JSON.stringify({ isLoggedIn: true, username: 'NE-PAS-LIRE', email: 'ne@pas.lire' }) };

describe('le script du jeu offert de GOG', () => {
  it('connecté sans bannière : la récupération part, « {} » = faite, avec un nom neutre', async () => {
    const { bilan, appels } = await lancer(connecte, { status: 200, corps: '{}' });
    expect(appels).toEqual(['/userData.json', '/giveaway/claim']);
    expect(bilan).toEqual({ etat: 'faite', obtenus: ['le jeu offert de GOG'], deja: 0 });
    expect(JSON.stringify(bilan)).not.toMatch(/NE-PAS-LIRE|ne@pas/);
  });

  it('avec la bannière, le jeu est nommé ; « Already claimed » = déjà', async () => {
    const { bilan } = await lancer(connecte, { status: 400, corps: '{"message":"Already claimed"}' }, "Claim Anna's Quest and don't miss the best GOG offers");
    expect(bilan).toEqual({ etat: 'faite', obtenus: [], deja: 1, titres_deja: ["Anna's Quest"] });
  });

  it('« {} » sur un statut d’erreur n’est jamais un faux « faite »', async () => {
    const { bilan } = await lancer(connecte, { status: 500, corps: '{}' });
    expect(bilan.etat).toBe('erreur');
    expect(bilan.motif).toBe('réponse inattendue de GOG (statut 500)');
  });

  it('une page HTML ne finit jamais dans le motif', async () => {
    const { bilan } = await lancer(connecte, { status: 200, corps: '<!DOCTYPE html><html>Bonjour NE-PAS-LIRE</html>' });
    expect(bilan).toEqual({ etat: 'erreur', motif: 'réponse inattendue de GOG (statut 200)' });
  });

  it('« Unauthorized » ou 401 = connexion ; « Giveaway has ended » ou 404 = aucun', async () => {
    expect((await lancer(connecte, { status: 401, corps: '{"message":"Unauthorized"}' })).bilan).toEqual({ etat: 'connexion' });
    expect((await lancer(connecte, { status: 400, corps: '{"message":"Giveaway has ended"}' })).bilan).toEqual({ etat: 'aucun' });
    expect((await lancer(connecte, { status: 404, corps: '' })).bilan).toEqual({ etat: 'aucun' });
  });

  it('GOG dit déconnecté (isLoggedIn faux, ou 401/403) : connexion, sans appeler la récupération', async () => {
    for (const u of [{ status: 200, corps: '{"isLoggedIn":false}' }, { status: 401, corps: '' }, { status: 403, corps: '' }]) {
      const { bilan, appels } = await lancer(u, { status: 200, corps: '{}' });
      expect(bilan).toEqual({ etat: 'connexion' });
      expect(appels).not.toContain('/giveaway/claim');
    }
  });

  it('réseau coupé, 429, 5xx ou JSON sans isLoggedIn : une erreur, jamais « connexion » ni récupération', async () => {
    for (const u of ['reseau' as const, { status: 429, corps: '' }, { status: 503, corps: '' }, { status: 200, corps: '{"autre":1}' }, { status: 200, corps: '<html>' }]) {
      const { bilan, appels } = await lancer(u, { status: 200, corps: '{}' });
      expect(bilan.etat).toBe('erreur');
      expect(appels).not.toContain('/giveaway/claim');
    }
  });
});
