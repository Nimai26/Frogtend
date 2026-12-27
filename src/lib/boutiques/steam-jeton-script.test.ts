// Le script de la fenêtre cachée ouverte sur la boutique Steam (src-tauri/ressources/gratuits/steam-jeton.js, 0.283.0,
// lot « C2 bis »), essayé sur des pages SIMULÉES : il ne remet au cœur que l'état du compte affiché (connecté,
// déconnecté, sans configuration), sans jamais rien demander à Steam ni remettre un jeton, même présent dans la page.
// La remise (`location.replace`) est remplacée par une capture.
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { afterEach, describe, expect, it, vi } from 'vitest';

const SCRIPT = readFileSync(resolve(process.cwd(), 'src-tauri/ressources/gratuits/steam-jeton.js'), 'utf8');
const dom = (globalThis as unknown as { jsdom: { reconfigure(o: { url: string }): void } }).jsdom;
const fenetre = window as unknown as Record<string, unknown>;
const JETON = 'eyJhbGciOiJFZERTQSJ9.eyJzdWIiOiI3NjU2MTE5Nzk2MDI4NzkzMCJ9.SECRET';

function attr(v: string) {
  return v.replace(/&/g, '&amp;').replace(/"/g, '&quot;');
}

/** La configuration de la page, avec (par défaut) un jeton dans `data-store_user_config` qui ne doit JAMAIS sortir. */
function config(userinfo: unknown, magasin: unknown = { webapi_token: JETON }) {
  return `<div id="application_config" data-userinfo="${attr(JSON.stringify(userinfo))}" data-store_user_config="${attr(JSON.stringify(magasin))}"></div>`;
}

type Espion = ReturnType<typeof vi.fn>;

/** Lance le script sur cette page (à cette adresse), et rend les adresses remises au cœur et les espions des sorties. */
function essayer(
  html: string,
  url = 'https://store.steampowered.com/',
): { remis: string[]; fetch: Espion; xhr: Espion; image: Espion; balise: Espion; cookie: Espion; ouvrir: Espion } {
  dom.reconfigure({ url });
  document.body.innerHTML = html;
  delete fenetre.__frogtendSteamJeton;
  const remis: string[] = [];
  fenetre.__remettre = (u: string) => remis.push(u);
  const f = vi.fn(async () => ({ status: 200, redirected: false, json: async () => ({ success: 1, data: { webapi_token: JETON } }) }));
  const xhr = vi.fn();
  // Toute autre sortie possible : une image (adresse chargée), une balise (`sendBeacon`), une fenêtre, et la lecture
  // des cookies de la page (`document.cookie`, même par un nom masqué).
  const image = vi.fn(class {
    src = '';
  });
  const balise = vi.fn(() => true);
  const ouvrir = vi.fn();
  const cookie = vi.fn(() => 'steamLoginSecure=SECRET');
  vi.stubGlobal('fetch', f);
  vi.stubGlobal('XMLHttpRequest', xhr);
  vi.stubGlobal('Image', image);
  vi.stubGlobal('open', ouvrir);
  Object.defineProperty(navigator, 'sendBeacon', { value: balise, configurable: true, writable: true });
  Object.defineProperty(document, 'cookie', { get: cookie, set: cookie, configurable: true });
  new Function(SCRIPT.replace(/location\.replace\(/g, 'window.__remettre('))();
  return { remis, fetch: f, xhr, image, balise, cookie, ouvrir };
}

afterEach(() => {
  vi.unstubAllGlobals();
  delete (document as unknown as Record<string, unknown>).cookie;
  delete (navigator as unknown as Record<string, unknown>).sendBeacon;
});

describe('steam-jeton.js (état du compte seulement)', () => {
  it('connecté selon la page : « connecte », sans rien demander à Steam ni remettre le jeton de la page', () => {
    const r = essayer(config({ logged_in: true, steamid: '76561197960287930' }));
    expect(r.remis).toEqual(['https://frogtend.invalid/steam-etat#connecte']);
    expect(r.fetch).not.toHaveBeenCalled();
    expect(r.xhr).not.toHaveBeenCalled();
  });

  it('déconnecté selon la page : « deconnecte »', () => {
    expect(essayer(config({ logged_in: false })).remis).toEqual(['https://frogtend.invalid/steam-etat#deconnecte']);
    // `logged_in` qui n'est pas exactement `true` : déconnecté.
    expect(essayer(config({ logged_in: 'true' })).remis).toEqual(['https://frogtend.invalid/steam-etat#deconnecte']);
    expect(essayer(config({})).remis).toEqual(['https://frogtend.invalid/steam-etat#deconnecte']);
  });

  it('plus de configuration (maintenance, page changée, configuration illisible) : « sans-configuration »', () => {
    const sans = ['https://frogtend.invalid/steam-etat#sans-configuration'];
    expect(essayer('<main>Maintenance</main>').remis).toEqual(sans);
    expect(essayer('<div id="application_config"></div>').remis).toEqual(sans);
    expect(essayer('<div id="application_config" data-userinfo="{pas du json"></div>').remis).toEqual(sans);
  });

  it('aucun jeton ni morceau de la page ne sort, quel que soit l’état, par aucune voie', () => {
    for (const html of [config({ logged_in: true }), config({ logged_in: false }), `<main>${JETON}</main>`]) {
      const r = essayer(html);
      expect(r.remis).toHaveLength(1);
      expect(r.remis[0]).toMatch(/^https:\/\/frogtend\.invalid\/steam-etat#(connecte|deconnecte|sans-configuration)$/);
      expect(r.remis[0]).not.toContain('SECRET');
      for (const sortie of [r.fetch, r.xhr, r.image, r.balise, r.cookie, r.ouvrir]) expect(sortie).not.toHaveBeenCalled();
    }
  });

  it('hors de la boutique en HTTPS : rien n’est remis', () => {
    expect(essayer(config({ logged_in: true }), 'https://steamcommunity.com/').remis).toEqual([]);
    expect(essayer(config({ logged_in: true }), 'http://store.steampowered.com/').remis).toEqual([]);
  });

  it('une seule remise, même si le script est injecté deux fois', () => {
    const r = essayer(config({ logged_in: true }));
    new Function(SCRIPT.replace(/location\.replace\(/g, 'window.__remettre('))();
    expect(r.remis).toHaveLength(1);
  });

  it('le texte du script ne contient ni requête, ni cookie, ni jeton de la page', () => {
    for (const interdit of ['fetch', 'ajaxgetasyncconfig', 'document.cookie', 'document.title', 'webapi_token', 'store_user_config', 'XMLHttpRequest', 'Image', 'sendBeacon', 'document[']) {
      expect(SCRIPT).not.toContain(interdit);
    }
    expect(SCRIPT.toLowerCase()).not.toContain('cookie');
  });
});
