// 0.282.0 : les aides des tests jsdom du relevé et du clic de la confirmation Epic (scripts du cœur collés comme par
// `concat!`, page factice qui imite la page vue chez Seb, squelette du code, interdits communs). Pas un fichier de test :
// importé par epic-releve-script.test.ts et epic-clic-script.test.ts.
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { vi } from 'vitest';

const lire = (f: string) => readFileSync(resolve(process.cwd(), 'src-tauri/ressources/gratuits', f), 'utf8');
export const RECONNAISSANCE = lire('epic-reconnaissance.js');
export const RELEVE = lire('epic-releve.js');
/** Comme `concat!(include_str!(…), include_str!(…))` du cœur. */
export const SCRIPT_RELEVE = RECONNAISSANCE + RELEVE;
export const CLIC = lire('epic-clic.js');
/** Le script du clic, comme le cœur (`concat!`). */
export const SCRIPT_CLIC = RECONNAISSANCE + CLIC;
export const CONNEXION = lire('epic-connexion.js');
/** 0.285.0 : le script « Sign in », comme le cœur (`concat!`). */
export const SCRIPT_CONNEXION = RECONNAISSANCE + CONNEXION;
const dom = (globalThis as unknown as { jsdom: { reconfigure(o: { url: string }): void } }).jsdom;
const fenetre = window as unknown as Record<string, unknown>;
export const ADRESSE = 'https://www.epicgames.com/id/login?redirectUrl=https%3A%2F%2Fstore.epicgames.com%2Fen-US%2F';

/** 0.285.0 : la carte EXACTE relevée chez Seb le 29/12 (structure seulement : le nom et l'adresse sont FAUX) : un div de
 * rôle bouton, tabindex 0, libellé d'accessibilité et identifiant présents, trois enfants : l'avatar (vide), le bloc nom
 * + adresse (span > p, p), le chevron (une IMAGE dans un div). Le curseur « main » vient d'une feuille de style. */
export function carteEpic(i = 0): string {
  return (
    `<div role="button" tabindex="0" aria-label="Seb${i} Exemple s***@exemple.fr" id="carte${i}" class="carte">` +
    `<div class="avatar"></div><div class="noms"><span><p>Seb${i} Exemple</p></span><p>s***@exemple.fr</p></div>` +
    `<div class="chevron"><img src="data:image/gif;base64,R0lGODlhAQABAAAAACw=" alt="Avatar"></div></div>`
  );
}

/** Le bloc des comptes vide (pour y poser une autre carte). */
export const COMPTES_VIDES = '<ul class="comptes"></ul>';

/** La page « Ravis de vous retrouver » vue chez Seb (27/12 et 29/12) : la liste des comptes (ul) et la carte relevée,
 * puis une ligne de texte non cliquable, « Utiliser un autre compte » (en capitales par CSS), « Gérer les comptes » ;
 * plus un bandeau de cookies, un en-tête et un pied de page (jamais vus, probables). Le nom et l'adresse du compte sont
 * DANS la carte : jamais lus. */
export function pageEpic(o: { cartes?: number; titre?: string; autre?: string; enPlus?: string; dansLaBoite?: string } = {}): string {
  const cartes = Array.from({ length: o.cartes ?? 1 }, (_, i) => carteEpic(i)).join('');
  return `<style>.carte, .carte * { cursor: pointer; }</style><header><a href="/" id="logo">Epic Games</a><button id="langue">Français</button></header>
<div id="cookies"><p>Nous utilisons des cookies.</p><button id="accepter">Accepter</button><a href="/site/fr/privacypolicy">Politique</a></div>
<main><div class="boite"><div class="tete"><h1>${o.titre ?? 'Ravis de vous retrouver'}</h1></div>
<ul class="comptes">${cartes}</ul><div class="mention"><div><p id="mention">Ton compte est mémorisé sur cet appareil.</p></div></div>${o.dansLaBoite ?? ''}
<button id="autre" style="text-transform: uppercase">${o.autre ?? 'Utiliser un autre compte'}</button>
<a id="gerer" href="/id/manage">Gérer les comptes</a></div></main>${o.enPlus ?? ''}
<footer><a href="/site/fr/privacypolicy" id="privee">Confidentialité</a><a href="/help">Aide</a></footer>`;
}

/** 0.285.0 : la boutique d'Epic vue chez Seb le 28/12 (non connectée) : un « Sign in » dans l'en-tête, une barre de
 * recherche (un champ ordinaire), des jeux. */
export function boutiqueEpic(o: { signIn?: string; enPlus?: string } = {}): string {
  return `<header><a href="/fr/" id="logo">Store</a><input type="search" id="chercher" placeholder="Rechercher">
${o.signIn ?? '<a href="https://www.epicgames.com/id/login?lang=fr" id="signin"><span>Sign in</span></a>'}</header>
<main><a href="/fr/p/jeu" id="jeu">Un jeu</a></main>${o.enPlus ?? ''}`;
}

/** Monte une page (le document « commence » maintenant : `performance.now()` part de 0). */
export function monter(html: string, o: { url?: string; lang?: string } = {}) {
  dom.reconfigure({ url: o.url ?? ADRESSE });
  document.title = 'Epic Games';
  document.documentElement.setAttribute('lang', o.lang ?? 'fr');
  document.body.innerHTML = html;
  delete fenetre.__frogtendReleve;
  delete fenetre.__frogtendSignature;
  delete fenetre.__frogtendClic;
  delete fenetre.__frogtendConnexion;
  const debut = Date.now();
  vi.spyOn(performance, 'now').mockImplementation(() => Date.now() - debut);
}

/** Le code sans ses commentaires, ses chaînes ni ses expressions régulières (même règle que le test Rust du module). */
export function squelette(src: string): string {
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

/** 0.284.0 (relecture de sécurité I2) : les interdits renforcés (le même contrôle que `interdits_renforces` du cœur ;
 * liste vide = sain) : partout, espaces retirés, ni mise en page, ni texte CSS, ni navigation, ni envoi de formulaire ;
 * « :: » seulement dans les constantes XPath ; `getComputedStyle(` toujours à UN argument, un nom simple. */
export function interditsRenforces(src: string): string[] {
  const fautes: string[] = [];
  const colle = src.replace(/\s+/g, '');
  for (const i of [
    'offset',
    'clientWidth',
    'clientHeight',
    'clientTop',
    'clientLeft',
    'scroll',
    'getBoundingClientRect',
    'getClientRects',
    'getPropertyValue',
    '.content',
    'history',
    'reload',
    '.submit',
    'submit(',
    'location.assign',
    'location.replace',
    'location.href=',
  ]) {
    if (colle.includes(i)) fautes.push(i);
  }
  for (const l of src.split('\n')) {
    const t = l.trimStart();
    if (l.includes('::') && !(t.startsWith('const X_') || t.startsWith('const CLIQUABLE'))) fautes.push(`« :: » hors XPath : ${t}`);
  }
  for (const m of colle.matchAll(/getComputedStyle\(/g)) {
    const suite = colle.slice(m.index! + 'getComputedStyle('.length);
    if (!/^[A-Za-z0-9_]+\)/.test(suite)) fautes.push(`getComputedStyle à plusieurs arguments : ${suite.slice(0, 30)}`);
  }
  return fautes;
}

/** Les interdits communs du relevé et du clic (source collée, comme le cœur). */
export const INTERDITS_COMMUNS = [
  'textContent',
  'innerText',
  'innerHTML',
  'outerHTML',
  'eval(',
  'Function(',
  'requestSubmit',
  'new Image',
  '.src',
  'postMessage',
  "setTimeout('",
  'setTimeout("',
  'setInterval',
  'import(',
  'globalThis',
  'Reflect',
  'prototype',
  'opener',
  'WebSocket',
  'EventSource',
  'Worker',
  'navigator',
  '`',
  '\\x',
  '\\u',
  'fromCharCode',
  'atob',
  'dispatchEvent',
  '.focus',
  '.value',
  'document.cookie',
  'localStorage',
  'sessionStorage',
  'fetch(',
  'XMLHttpRequest',
  'sendBeacon',
  'window.open',
  'submit(',
  'MouseEvent',
  'PointerEvent',
  'KeyboardEvent',
  "getAttribute('href')",
  "getAttribute('aria-label')",
  "getAttribute('title')",
  "getAttribute('value')",
  '.alt',
  'location.href',
  'location.assign',
  'location.replace',
  'contentDocument',
];
