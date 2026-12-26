// 0.281.0 (Seb 26/12) : le script du RELEVÉ SANS CLIC de la page « Confirmez votre compte » d'Epic
// (src-tauri/ressources/gratuits/epic-releve.js), essayé sur des pages SIMULÉES : il ne rend que des codes d'une liste
// fermée et des nombres, ne clique sur rien, ne donne le focus à rien, et ne lit aucun texte de compte.
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

const SCRIPT = readFileSync(resolve(process.cwd(), 'src-tauri/ressources/gratuits/epic-releve.js'), 'utf8');
const dom = (globalThis as unknown as { jsdom: { reconfigure(o: { url: string }): void } }).jsdom;
const fenetre = window as unknown as Record<string, unknown>;
const PREFIXE = 'FROGTEND-RELEVE:';

interface Releve {
  h: string;
  c: string;
  pl: boolean;
  q: boolean;
  b: number;
  r: string[];
  d: string[];
  l: string;
  s: boolean;
}

/** Monte une page, lance le script, laisse passer `ms` ; rend le relevé lu dans le titre (ou null). */
async function relever(html: string, o: { url?: string; lang?: string; ms?: number } = {}): Promise<Releve | null> {
  dom.reconfigure({ url: o.url ?? 'https://www.epicgames.com/id/login/switch-account?lang=fr' });
  document.title = 'Epic Games';
  document.documentElement.setAttribute('lang', o.lang ?? 'fr');
  document.body.innerHTML = html;
  delete fenetre.__frogtendReleve;
  new Function(SCRIPT)();
  await vi.advanceTimersByTimeAsync(o.ms ?? 1000);
  return document.title.startsWith(PREFIXE) ? (JSON.parse(document.title.slice(PREFIXE.length)) as Releve) : null;
}

const CONTINUER = '<p>Bonjour <b>seb@exemple.fr</b>, est-ce bien toi ?</p><button id="continue" type="submit">Continuer</button>';

beforeEach(() => vi.useFakeTimers());
afterEach(() => vi.useRealTimers());

describe('epic-releve.js : ce qu’il rend', () => {
  it('la page « Confirmez votre compte » : hôte, chemin, un bouton « Continuer », ses repères, aucun défi, la langue', async () => {
    expect(await relever(CONTINUER)).toEqual({ h: 'www', c: 'id_login_switch_account', pl: false, q: true, b: 1, r: ['id', 'submit'], d: [], l: 'fr', s: true });
  });

  it('en anglais « Continue », sans repère, sans requête, chemin avec barre finale et préfixe de langue', async () => {
    const r = await relever('<div role="button">  Continue </div>', { url: 'https://www.epicgames.com/en-US/id/login/switch-account/', lang: 'en-US' });
    expect(r).toMatchObject({ c: 'id_login_switch_account', pl: true, q: false, b: 1, r: [], l: 'en' });
  });

  it('le libellé doit être EXACT : « Continuer avec un autre compte », « Continue as … » ne comptent pas', async () => {
    const r = await relever('<button>Continuer avec un autre compte</button><button>Continue as Seb</button><button>continuer</button>');
    expect(r?.b).toBe(1);
  });

  it('un lien « Continuer », un bouton caché : jamais comptés ; un bouton désactivé est compté, avec son repère', async () => {
    expect((await relever('<a href="/x" role="button">Continuer</a><button hidden>Continuer</button><button style="display:none">Continuer</button>'))?.b).toBe(0);
    expect(await relever('<button disabled>Continuer</button>')).toMatchObject({ b: 1, r: ['desactive'] });
  });

  it('les défis : mot de passe, adresse, code, captchas, Cloudflare (repérés par leurs attributs seulement)', async () => {
    const r = await relever(
      '<input type="email"><input type="password"><input autocomplete="one-time-code"><iframe src="https://hcaptcha.com/x"></iframe><iframe src="https://client-api.arkoselabs.com/x"></iframe><div id="challenge-form"></div>',
      { url: 'https://www.epicgames.com/id/login' },
    );
    expect(r).toMatchObject({ c: 'id_login', b: 0, d: ['hcaptcha', 'arkose', 'cloudflare', 'mdp', 'code', 'email'] });
  });

  it('les hôtes et chemins sortent d’une liste fermée (jamais l’adresse elle-même)', async () => {
    expect(await relever('', { url: 'https://store.epicgames.com/en-US/' })).toMatchObject({ h: 'store', c: 'autre' });
    expect(await relever('', { url: 'https://www.epicgames.com/id/login/mfa/authenticator' })).toMatchObject({ h: 'www', c: 'id_login_mfa' });
    expect(await relever('', { url: 'https://www.epicgames.com/id/register' })).toMatchObject({ c: 'id_autre' });
    expect(await relever('', { url: 'https://accounts.epicgames.com/id/login' })).toMatchObject({ h: 'epic', c: 'id_login' });
    expect(await relever('', { url: 'https://www.epicgames.com.evil.com/id/login/switch-account' })).toMatchObject({ h: 'autre' });
    // J9 : un suffixe EXACT (« .epicgames.com »), jamais « finit par epicgames.com ».
    expect(await relever('', { url: 'https://evilepicgames.com/id/login' })).toMatchObject({ h: 'autre' });
    expect(await relever('', { url: 'https://epicgames.com/id/login' })).toMatchObject({ h: 'epic' });
    expect(await relever('', { url: 'https://www.epicgames.com/id/login/switch-accounts' })).toMatchObject({ c: 'id_autre' });
    expect(await relever('', { url: 'https://www.epicgames.com/fr/id/login' })).toMatchObject({ c: 'id_login', pl: true });
    expect(await relever('', { url: 'https://www.epicgames.com/id/login' })).toMatchObject({ c: 'id_login', pl: false });
    expect(await relever('', { lang: 'de' })).toMatchObject({ l: 'autre' });
  });

  it('le titre ne porte aucun texte de la page (ni adresse e-mail, ni nom, ni libellé)', async () => {
    await relever(CONTINUER);
    expect(document.title).not.toMatch(/seb|exemple|bonjour|continu|lang=/i);
    expect(Object.keys(JSON.parse(document.title.slice(PREFIXE.length)))).toEqual(['h', 'c', 'pl', 'q', 'b', 'r', 'd', 'l', 's']);
  });
});

describe('epic-releve.js : il attend une page stable, et ne touche à rien', () => {
  it('rien avant 800 ms sans changement ; une page qui change sans arrêt : relevé « pas stable » au bout de 20 s', async () => {
    dom.reconfigure({ url: 'https://www.epicgames.com/id/login/switch-account' });
    document.title = 'Epic Games';
    document.body.innerHTML = '<div id="x"></div>';
    delete fenetre.__frogtendReleve;
    new Function(SCRIPT)();
    let n = 0;
    const bouger = setInterval(() => document.getElementById('x')!.setAttribute('data-n', String(++n)), 300);
    await vi.advanceTimersByTimeAsync(700);
    expect(document.title).toBe('Epic Games');
    await vi.advanceTimersByTimeAsync(18_000);
    expect(document.title).toBe('Epic Games');
    await vi.advanceTimersByTimeAsync(1_500);
    clearInterval(bouger);
    expect(JSON.parse(document.title.slice(PREFIXE.length)).s).toBe(false);
  });

  it('aucun clic, aucun focus, aucun événement envoyé, aucun champ modifié', async () => {
    dom.reconfigure({ url: 'https://www.epicgames.com/id/login/switch-account' });
    document.body.innerHTML = '<button id="b">Continuer</button><input id="m" type="email">';
    const vus: string[] = [];
    for (const t of ['click', 'focus', 'focusin', 'mousedown', 'pointerdown', 'keydown', 'input']) document.addEventListener(t, () => vus.push(t), true);
    const clic = vi.spyOn(HTMLElement.prototype, 'click');
    const focus = vi.spyOn(HTMLElement.prototype, 'focus');
    delete fenetre.__frogtendReleve;
    new Function(SCRIPT)();
    await vi.advanceTimersByTimeAsync(1000);
    expect(document.title.startsWith(PREFIXE)).toBe(true);
    expect(vus).toEqual([]);
    expect(clic).not.toHaveBeenCalled();
    expect(focus).not.toHaveBeenCalled();
    expect((document.getElementById('m') as HTMLInputElement).value).toBe('');
    clic.mockRestore();
    focus.mockRestore();
  });

  it('aucun formulaire envoyé (submit, requestSubmit), aucune image ni message vers l’extérieur', async () => {
    dom.reconfigure({ url: 'https://www.epicgames.com/id/login/switch-account' });
    document.body.innerHTML = '<form id="f" action="/x"><button id="b" type="submit">Continuer</button></form>';
    const envois: string[] = [];
    document.addEventListener('submit', (e) => {
      envois.push('submit');
      e.preventDefault();
    }, true);
    const demande = vi.spyOn(HTMLFormElement.prototype, 'requestSubmit').mockImplementation(() => envois.push('requestSubmit'));
    const soumettre = vi.spyOn(HTMLFormElement.prototype, 'submit').mockImplementation(() => envois.push('submit()'));
    const message = vi.spyOn(window, 'postMessage');
    const imagesAvant = document.images.length;
    delete fenetre.__frogtendReleve;
    new Function(SCRIPT)();
    await vi.advanceTimersByTimeAsync(1000);
    expect(document.title.startsWith(PREFIXE)).toBe(true);
    expect(envois).toEqual([]);
    expect(message).not.toHaveBeenCalled();
    expect(document.images.length).toBe(imagesAvant);
    demande.mockRestore();
    soumettre.mockRestore();
    message.mockRestore();
  });

  it('une seule fois par page (une 2e injection ne relance rien)', async () => {
    await relever(CONTINUER);
    document.title = 'Epic Games';
    new Function(SCRIPT)();
    await vi.advanceTimersByTimeAsync(25_000);
    expect(document.title).toBe('Epic Games');
  });
});

/** Le code sans ses commentaires, ses chaînes ni ses expressions régulières (même règle que le test Rust du module). */
function squelette(src: string): string {
  let o = '';
  let i = 0;
  const precedent = () => o.trimEnd().slice(-1);
  while (i < src.length) {
    const x = src[i];
    if (x === '/' && src[i + 1] === '/') {
      while (i < src.length && src[i] !== '\n') i++;
      continue;
    }
    if (x === "'" || x === '"' || x === '`') {
      i++;
      while (i < src.length && src[i] !== x) i += src[i] === '\\' ? 2 : 1;
      i++;
      o += "''";
      continue;
    }
    if (x === '/' && (precedent() === '' || '=(,:!&|?;{}['.includes(precedent()))) {
      i++;
      let classe = false;
      while (i < src.length && (classe || src[i] !== '/')) {
        if (src[i] === '\\') i++;
        else if (src[i] === '[') classe = true;
        else if (src[i] === ']') classe = false;
        i++;
      }
      i++;
      while (i < src.length && /[a-z]/i.test(src[i])) i++;
      o += '/r/';
      continue;
    }
    o += x;
    i++;
  }
  return o;
}

describe('epic-releve.js : seulement des formes permises (source)', () => {
  it('aucun accès par crochets (b[\'cli\' + \'ck\'], document[\'coo\' + \'kie\']) : un « [ » n’ouvre qu’un tableau', () => {
    const sq = squelette(SCRIPT);
    const fautes = [...sq.matchAll(/([\w$)\]'/])\s*\[/g)].map((m) => sq.slice(Math.max(0, m.index! - 20), m.index! + 10));
    expect(fautes).toEqual([]);
    // La règle voit bien ce qu'elle doit voir.
    expect(/([\w$)\]'/])\s*\[/.test(squelette("b['cli' + 'ck']();"))).toBe(true);
    expect(/([\w$)\]'/])\s*\[/.test(squelette("const a = [...x]; q('iframe[src]'); const r = /^[a-z]/;"))).toBe(false);
  });

  it('ni code construit, ni envoi, ni image, ni message, ni autre fenêtre', () => {
    for (const interdit of ['eval(', 'Function(', 'requestSubmit', 'new Image', '.src', 'postMessage', "setTimeout('", 'setTimeout("', 'setInterval', 'import(', 'globalThis', 'Reflect', 'prototype', 'opener', 'WebSocket', 'EventSource', 'Worker', 'navigator', '`', '\\x', '\\u', 'fromCharCode', 'atob', 'click', 'dispatchEvent', '.focus', 'document.cookie', 'localStorage', 'sessionStorage', 'fetch(', 'XMLHttpRequest', 'sendBeacon', 'window.open', 'submit()']) {
      expect(SCRIPT.includes(interdit), interdit).toBe(false);
    }
  });
});
