// 0.282.0 (Seb 27/12) : le RELEVÉ V2 de la page « choix de compte » d'Epic (src-tauri/ressources/gratuits/
// epic-reconnaissance.js + epic-releve.js, collés par le cœur), essayé sur des pages SIMULÉES qui imitent la vraie page vue
// chez Seb : il ne rend que des codes d'une liste fermée et des nombres, ne clique sur rien, ne donne le focus à rien, et
// ne lit AUCUN texte de la page (les libellés fixes sont reconnus par XPath constant).
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { INTERDITS_COMMUNS, interditsRenforces, monter, pageEpic, RECONNAISSANCE, RELEVE, SCRIPT_RELEVE, squelette } from './epic-confirmation-factice';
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
  t: string;
  k: number;
  a: number;
  g: boolean;
  cn: boolean;
  ct: string;
  cr: string[];
  v: boolean;
  rs: boolean;
  st: string[];
  sn: number;
}

/** 0.284.0 : la forme EXACTE d'un nœud de la structure (la même que `noeud_valide` du cœur). */
const NOEUD = /^d[1-8]:(div|span|p|button|a|img|svg|li|ul|section|h[1-6]|autre),r(button|link|listitem|option|menuitem|autre|-),t[01],p[01],s[01],i[01],e[0-9],l[01],x[01],n[01],o[01]$/;



/** Monte une page, lance le relevé, laisse passer `ms` ; rend le relevé lu dans le titre (ou null). */
async function relever(html: string, o: { url?: string; lang?: string; ms?: number } = {}): Promise<Releve | null> {
  monter(html, o);
  new Function(SCRIPT_RELEVE)();
  await vi.advanceTimersByTimeAsync(o.ms ?? 4000);
  return document.title.startsWith(PREFIXE) ? (JSON.parse(document.title.slice(PREFIXE.length)) as Releve) : null;
}

beforeEach(() => vi.useFakeTimers());
afterEach(() => {
  vi.restoreAllMocks();
  vi.useRealTimers();
});

describe('epic-releve.js V2 : ce qu’il rend', () => {
  it('la page vue chez Seb : un titre français, UNE carte (bouton, chevron, repères), un « autre compte », « gérer », le conteneur', async () => {
    const r = await relever(pageEpic());
    expect(r).toMatchObject({ h: 'www', c: 'id_login', pl: false, q: true, b: 0, r: [], d: [], l: 'fr', s: true, t: 'fr', k: 1, a: 1, g: true, cn: true, ct: 'button', cr: ['svg', 'id', 'testid'], rs: true });
    expect(typeof r?.v).toBe('boolean');
    // Les clés, dans l'ordre (la même structure que le cœur, deny_unknown_fields).
    expect(Object.keys(r!)).toEqual(['h', 'c', 'pl', 'q', 'b', 'r', 'd', 'l', 's', 't', 'k', 'a', 'g', 'cn', 'ct', 'cr', 'v', 'rs', 'st', 'sn']);
    // La signature (codes seulement) est posée dans la page pour le clic.
    expect(JSON.parse(String(fenetre.__frogtendSignature))).toEqual({ h: 'www', c: 'id_login', pl: false, t: 'fr', k: 1, a: 1, g: true, cn: true, ct: 'button', cr: ['svg', 'id', 'testid'] });
  });

  it('le titre ne porte AUCUN texte de la page (ni nom, ni adresse, ni libellé)', async () => {
    await relever(pageEpic());
    expect(document.title).not.toMatch(/seb|exemple|ravis|retrouver|utiliser|autre compte|gérer|cookies|confidentialit|redirect/i);
  });

  it('les libellés : ÉGALITÉ sans casse ni espaces en trop (insécable comprise) ; un titre approché ne compte pas', async () => {
    expect((await relever(pageEpic({ titre: '  RAVIS de&nbsp;vous   <span>retrouver</span> ', autre: 'utiliser UN autre compte' })))?.t).toBe('fr');
    expect(await relever(pageEpic({ titre: 'Ravis de vous retrouver !' }), { ms: 26_000 })).toMatchObject({ t: 'aucun', s: false, cn: false, k: 0 });
    expect(await relever(pageEpic({ autre: 'Utiliser un autre compte Epic' }))).toMatchObject({ t: 'fr', a: 0, cn: false, k: 0 });
    // En anglais (non vérifié chez Seb) : reconnu, marqué « en ».
    const en = await relever(pageEpic({ titre: 'Welcome back', autre: 'Use another account' }), { lang: 'en-US' });
    expect(en).toMatchObject({ t: 'en', l: 'en', a: 1, k: 1 });
  });

  it('deux comptes retenus : k = 2 ; le bandeau de cookies, l’en-tête et le pied de page ne comptent jamais', async () => {
    expect(await relever(pageEpic({ cartes: 2 }))).toMatchObject({ k: 2, ct: 'aucune', cr: [] });
    expect((await relever(pageEpic({ enPlus: '<div><button>Tout refuser</button><a href="/x">Paramètres</a></div>' })))?.k).toBe(1);
  });

  it('« gérer » placé entre la carte et « autre compte », et la politique de confidentialité : exclus', async () => {
    const r = await relever(pageEpic({ dansLaBoite: '<a href="/id/manage">GÉRER LES COMPTES</a><a href="/site/privacypolicy">Politique</a>' }));
    expect(r).toMatchObject({ k: 1, g: true });
  });

  it('un cliquable placé APRÈS « autre compte » n’est jamais une carte (seuls ceux entre le titre et lui comptent)', async () => {
    const html = pageEpic({ cartes: 0 }).replace('<a id="gerer"', '<button id="apres" class="carte"><span>a</span><span>b</span><svg viewBox="0 0 8 8"></svg></button><a id="gerer"');
    expect(await relever(html)).toMatchObject({ k: 0, a: 1, cn: true, ct: 'aucune' });
    // 0.284.0 : la structure non plus ne décrit rien après « autre compte » (seule la boîte des comptes, vide).
    expect(await relever(html)).toMatchObject({ st: ['d1:div,r-,t0,p0,s0,i0,e0,l0,x0,n0,o0'], sn: 1 });
  });

  it('relecture B1 : « Continuer » compté (b) et jamais une carte ; un lien ou un « Retour » sans la forme d’une carte : k = 0', async () => {
    expect(await relever(pageEpic({ cartes: 0, dansLaBoite: '<button type="submit">Continuer</button>' }))).toMatchObject({ k: 0, b: 1, ct: 'aucune' });
    expect(await relever(pageEpic({ cartes: 0, dansLaBoite: '<a href="/id/forgot-password">Mot de passe oublié ?</a>' }))).toMatchObject({ k: 0 });
    expect(await relever(pageEpic({ cartes: 0, dansLaBoite: '<button><svg viewBox="0 0 8 8"><path d="M0 0"></path></svg></button>' }))).toMatchObject({ k: 0 });
    expect(await relever(pageEpic({ dansLaBoite: '<button>Retour</button>' }).replace('class="carte"', 'class="carte" style="display:none"'))).toMatchObject({ k: 0 });
  });

  it('relecture B1 : « Continuer » habillé comme une carte (chevron, trois éléments) n’est jamais une carte', async () => {
    const html = pageEpic({ cartes: 0 }).replace(
      '<div class="comptes"></div>',
      '<div class="comptes"><button><span>Continuer</span><span></span><span></span><svg viewBox="0 0 8 8"></svg></button></div>',
    );
    expect(await relever(html)).toMatchObject({ k: 0, b: 1, ct: 'aucune' });
  });

  it('contre-relecture I-A : un « Retour » ou un « Accepter » à icône n’est jamais une carte (les tracés du svg ne comptent pas)', async () => {
    expect(await relever(pageEpic({ cartes: 0, dansLaBoite: '<button><svg><path/><path/></svg></button>' }))).toMatchObject({ k: 0, ct: 'aucune' });
    expect(await relever(pageEpic({ cartes: 0, dansLaBoite: '<button><svg><path/></svg><span>Retour</span></button>' }))).toMatchObject({ k: 0, ct: 'aucune' });
    expect(await relever(pageEpic({ cartes: 0, dansLaBoite: '<div><p>Cookies</p><button><svg><path/><path/></svg></button></div>' }))).toMatchObject({ k: 0, ct: 'aucune' });
    // La vraie carte (deux libellés et le chevron) garde sa forme.
    expect(await relever(pageEpic())).toMatchObject({ k: 1 });
  });

  it('relecture M3 : deux titres : aucun titre retenu', async () => {
    expect(await relever(pageEpic({ dansLaBoite: '<h1>Ravis de vous retrouver</h1>' }))).toMatchObject({ t: 'aucun', k: 0, cn: false });
  });

  it('une carte avec un champ, dans un formulaire qui en a, ou désactivée : pas une carte', async () => {
    expect((await relever(pageEpic().replace('<svg', '<input type="checkbox"><svg')))?.k).toBe(0);
    expect((await relever(pageEpic().replace('<button id="carte0"', '<button disabled id="carte0"')))?.k).toBe(0);
    expect((await relever(pageEpic().replace('<div class="comptes">', '<form><input type="hidden" name="x"><div class="comptes">').replace('<button id="autre"', '</form><button id="autre"')))?.k).toBe(0);
  });

  it('les défis : mot de passe, adresse, code, captchas, Cloudflare, Talon, champ de saisie (repérés par leurs attributs seulement)', async () => {
    const r = await relever(
      '<input type="email"><input type="password"><input autocomplete="one-time-code"><iframe src="https://hcaptcha.com/x"></iframe><iframe src="https://client-api.arkoselabs.com/x"></iframe><div id="challenge-form"></div><iframe id="talon_frame_login"></iframe><textarea></textarea>',
      { ms: 26_000 },
    );
    expect(r).toMatchObject({ c: 'id_login', b: 0, d: ['hcaptcha', 'arkose', 'cloudflare', 'mdp', 'code', 'email', 'talon', 'saisie'], t: 'aucun', s: false });
    expect((await relever(pageEpic({ dansLaBoite: '<input type="text" name="q">' })))?.d).toEqual(['saisie']);
  });

  it('« Continuer » (switch-account des sources libres) : compté par XPath, jamais un lien', async () => {
    const r = await relever('<button id="c" type="submit">Continuer</button><a href="/x" role="button">Continuer</a><button>Continuer avec un autre compte</button>', {
      url: 'https://www.epicgames.com/id/login/switch-account',
      ms: 26_000,
    });
    // 0.284.0 (relecture I1 c) : tout cliquable qui COMMENCE par « continu » compte, lien compris.
    expect(r).toMatchObject({ c: 'id_login_switch_account', b: 3, r: ['id', 'submit'] });
  });

  it('relecture I1 c : « Continuer → », « Continuer en tant que… », « CONTINUE » et tout bouton d’envoi du conteneur comptent ; « Discontinuer » non', async () => {
    const dans = (x: string) => relever(pageEpic({ dansLaBoite: x }));
    expect((await dans('<button><span>Continuer</span> <span>→</span></button>'))?.b).toBe(1);
    expect((await dans('<a href="/x">Continuer en tant que Seb</a>'))?.b).toBe(1);
    expect((await dans('<div role="button">CONTINUE</div>'))?.b).toBe(1);
    expect((await dans('<button type="submit">Valider</button>'))?.b).toBe(1);
    expect((await dans('<button type="SUBMIT"><span>Continuer</span></button>'))?.b).toBe(1);
    expect((await dans('<button>Discontinuer</button>'))?.b).toBe(0);
    // « autre compte » ou « gérer » en bouton d'envoi : déjà reconnus, jamais comptés comme « Continuer ».
    expect((await relever(pageEpic().replace('<button id="autre"', '<button type="submit" id="autre"')))?.b).toBe(0);
    // Un bouton d'envoi hors du conteneur (en-tête, bandeau) ne compte pas.
    expect((await relever(pageEpic({ enPlus: '<form><button type="submit">Chercher</button></form>' })))?.b).toBe(0);
  });

  it('les hôtes et chemins sortent d’une liste fermée (jamais l’adresse elle-même)', async () => {
    const vite = { ms: 26_000 };
    expect(await relever('', { url: 'https://store.epicgames.com/en-US/', ...vite })).toMatchObject({ h: 'store', c: 'autre' });
    expect(await relever('', { url: 'https://www.epicgames.com/id/login/mfa/authenticator', ...vite })).toMatchObject({ h: 'www', c: 'id_login_mfa' });
    expect(await relever('', { url: 'https://www.epicgames.com/id/register', ...vite })).toMatchObject({ c: 'id_autre' });
    expect(await relever('', { url: 'https://www.epicgames.com.evil.com/id/login', ...vite })).toMatchObject({ h: 'autre' });
    expect(await relever('', { url: 'https://evilepicgames.com/id/login', ...vite })).toMatchObject({ h: 'autre' });
    expect(await relever('', { url: 'https://www.epicgames.com/fr/id/login', ...vite })).toMatchObject({ c: 'id_login', pl: true });
    expect(await relever('', { lang: 'de', ...vite })).toMatchObject({ l: 'autre' });
  });
});

describe('0.284.0 : la STRUCTURE du conteneur (codes seulement, jamais un texte)', () => {
  /** La carte telle qu'elle pourrait être chez Epic : un div cliquable (tabindex, curseur « main », gestionnaire en
   * attribut), PAS un bouton ni un rôle : la reconnaissance actuelle ne la voit pas (k = 0, voulu en 0.284.0). */
  const carteDiv =
    '<div id="carte-seb" class="account-card css-1x2y3z" tabindex="0" style="cursor: pointer" aria-label="Seb Exemple" data-testid="account-card-seb" onclick="">' +
    '<img src="data:image/gif;base64,R0lGODlhAQABAAAAACw=" alt="Avatar de Seb"><div class="noms"><p>Seb Exemple</p><p>s***@exemple.fr</p></div>' +
    '<svg viewBox="0 0 8 8"><path d="M0 0"></path><g><path d="M1 1"></path></g></svg></div>';
  const pageDiv = () => pageEpic({ cartes: 0 }).replace('<div class="comptes"></div>', `<div class="comptes">${carteDiv}</div>`);

  it('la page vue chez Seb (carte bouton) : les nœuds entre le titre et « autre compte », hors titre, « autre », « gérer » et intérieur des svg', async () => {
    const r = await relever(pageEpic());
    expect(r?.st).toEqual([
      'd1:div,r-,t0,p0,s1,i0,e1,l0,x0,n0,o0',
      'd2:button,r-,t0,p0,s1,i0,e3,l0,x1,n1,o0',
      'd3:span,r-,t0,p0,s0,i0,e0,l0,x0,n0,o0',
      'd3:span,r-,t0,p0,s0,i0,e0,l0,x0,n0,o0',
      'd3:svg,r-,t0,p0,s0,i0,e0,l0,x0,n0,o0',
    ]);
    expect(r?.sn).toBe(5);
    expect(r?.k).toBe(1);
    // L'intérieur du titre, de « autre compte » et de « gérer » n'est jamais décrit.
    const habille = pageEpic({ titre: 'Ravis de <span>vous</span> <b>retrouver</b>' })
      .replace('>Utiliser un autre compte<', '><span>Utiliser un autre compte</span><')
      .replace('>Gérer les comptes<', '><i>Gérer les comptes</i><');
    const h = await relever(habille);
    expect(h).toMatchObject({ t: 'fr', a: 1, g: true, k: 1, sn: 5 });
    expect(h?.st).toEqual(r?.st);
  });

  it('une carte en DIV cliquable : la structure dit quel élément porte le clic, et k reste 0 (la forme n’est pas élargie)', async () => {
    const r = await relever(pageDiv());
    expect(r).toMatchObject({ t: 'fr', a: 1, g: true, cn: true, k: 0, ct: 'aucune', cr: [], b: 0, d: [] });
    expect(r?.st).toEqual([
      'd1:div,r-,t0,p0,s1,i1,e1,l0,x0,n0,o0',
      'd2:div,r-,t1,p1,s1,i1,e3,l1,x1,n1,o1',
      'd3:img,r-,t0,p0,s0,i0,e0,l0,x0,n0,o0',
      'd3:div,r-,t0,p0,s0,i0,e2,l0,x0,n0,o0',
      'd4:p,r-,t0,p0,s0,i0,e0,l0,x0,n0,o0',
      'd4:p,r-,t0,p0,s0,i0,e0,l0,x0,n0,o0',
      'd3:svg,r-,t0,p0,s0,i0,e2,l0,x0,n0,o0',
    ]);
    expect(r?.sn).toBe(7);
    for (const n of r!.st) expect(n).toMatch(NOEUD);
  });

  it('AUCUN texte dans la sortie : ni nom, ni adresse, ni libellé, ni classe, ni identifiant, ni adresse d’image, ni valeur d’attribut', async () => {
    await relever(pageDiv());
    const sortie = document.title + String(fenetre.__frogtendSignature);
    expect(sortie).not.toMatch(/seb|exemple|avatar|account|card|css-|noms|carte|data:|base64|gif|M0 0|viewBox|cursor|pointer|ravis|retrouver|utiliser|gérer|cookies|privacy|manage|tabindex|onclick|aria|testid/i);
    // Seules des codes : les clés, des booléens, des nombres, des codes de listes fermées.
    const r = JSON.parse(document.title.slice(PREFIXE.length)) as Releve;
    for (const n of r.st) expect(n).toMatch(NOEUD);
  });

  it('rôles et balises en listes fermées (un rôle inconnu : autre ; une balise inconnue : autre) ; tabindex négatif : t0', async () => {
    const html = pageEpic({ cartes: 0 }).replace(
      '<div class="comptes"></div>',
      '<ul role="listbox"><li role="option" tabindex="-1"><a href="/x" role="link">x</a></li><li role="Bouton"><em>y</em></li></ul><section><h2 role="menuitem">z</h2></section>',
    );
    const r = await relever(html);
    expect(r?.st).toEqual([
      'd1:ul,rautre,t0,p0,s0,i0,e2,l0,x0,n0,o0',
      'd2:li,roption,t0,p0,s0,i0,e1,l0,x0,n0,o0',
      // Un lien a le curseur « main » de la feuille de style par défaut.
      'd3:a,rlink,t0,p1,s0,i0,e0,l0,x0,n0,o0',
      'd2:li,rautre,t0,p0,s0,i0,e1,l0,x0,n0,o0',
      'd3:autre,r-,t0,p0,s0,i0,e0,l0,x0,n0,o0',
      'd1:section,r-,t0,p0,s0,i0,e1,l0,x0,n0,o0',
      'd2:h2,rmenuitem,t0,p0,s0,i0,e0,l0,x0,n0,o0',
    ]);
  });

  it('plafonds : 40 nœuds décrits, tous comptés (99 au plus), profondeur 8 au plus, enfants plafonnés à 9', async () => {
    const beaucoup = '<div>' + '<span></span>'.repeat(60) + '</div>';
    let r = await relever(pageEpic({ cartes: 0 }).replace('<div class="comptes"></div>', beaucoup));
    expect(r?.st.length).toBe(40);
    expect(r?.sn).toBe(61);
    expect(r?.st.at(0)).toBe('d1:div,r-,t0,p0,s0,i0,e9,l0,x0,n0,o0');
    r = await relever(pageEpic({ cartes: 0 }).replace('<div class="comptes"></div>', '<div>' + '<span></span>'.repeat(200) + '</div>'));
    expect(r?.sn).toBe(99);
    // Dix niveaux : seuls les 8 premiers sont décrits (la boîte contient le niveau 1).
    const profond = '<div>'.repeat(10) + '</div>'.repeat(10);
    r = await relever(pageEpic({ cartes: 0 }).replace('<div class="comptes"></div>', profond));
    expect(r?.st.map((n) => n.split(':').at(0))).toEqual(['d1', 'd2', 'd3', 'd4', 'd5', 'd6', 'd7', 'd8']);
    expect(r?.sn).toBe(8);
    // Le titre le plus long tient sous la borne du cœur (2 600).
    expect(document.title.length).toBeLessThan(2600);
  });

  it('sans conteneur (titre absent) : structure vide', async () => {
    expect(await relever(pageEpic({ titre: 'Connexion' }), { ms: 26_000 })).toMatchObject({ cn: false, st: [], sn: 0 });
  });

  it('switch-account (la même page, vue chez Seb le 27/12 au soir) : même relevé, même structure', async () => {
    const r = await relever(pageDiv(), { url: 'https://www.epicgames.com/id/login/switch-account?redirectUrl=x' });
    expect(r).toMatchObject({ c: 'id_login_switch_account', b: 0, k: 0, cn: true, sn: 7 });
  });
});

describe('epic-releve.js V2 : une page STABLE (3 s, 1,5 s de calme, le titre), 25 s au plus', () => {
  it('rien avant 3 s depuis le début du document, même une page calme et complète', async () => {
    monter(pageEpic());
    new Function(SCRIPT_RELEVE)();
    await vi.advanceTimersByTimeAsync(2900);
    expect(document.title).toBe('Epic Games');
    await vi.advanceTimersByTimeAsync(400);
    expect(JSON.parse(document.title.slice(PREFIXE.length)).s).toBe(true);
  });

  it('des nœuds ajoutés sans arrêt : « pas stable » au bout de 25 s ; des attributs qui changent n’empêchent rien', async () => {
    monter(pageEpic());
    new Function(SCRIPT_RELEVE)();
    const bouger = setInterval(() => document.querySelector('.comptes')!.appendChild(document.createElement('i')), 1000);
    await vi.advanceTimersByTimeAsync(24_000);
    expect(document.title).toBe('Epic Games');
    await vi.advanceTimersByTimeAsync(1_500);
    clearInterval(bouger);
    expect(JSON.parse(document.title.slice(PREFIXE.length)).s).toBe(false);
    monter(pageEpic());
    new Function(SCRIPT_RELEVE)();
    const clignoter = setInterval(() => document.getElementById('autre')!.setAttribute('data-n', String(Date.now())), 200);
    await vi.advanceTimersByTimeAsync(3500);
    clearInterval(clignoter);
    expect(JSON.parse(document.title.slice(PREFIXE.length)).s).toBe(true);
  });

  it('sans le titre attendu : rien avant 25 s, puis « pas stable » (le diagnostic)', async () => {
    monter(pageEpic({ titre: 'Connexion' }));
    new Function(SCRIPT_RELEVE)();
    await vi.advanceTimersByTimeAsync(24_900);
    expect(document.title).toBe('Epic Games');
    await vi.advanceTimersByTimeAsync(200);
    expect(JSON.parse(document.title.slice(PREFIXE.length))).toMatchObject({ s: false, t: 'aucun' });
  });

  it('le titre qui arrive tard (l’application se charge) : stable 1,5 s après lui', async () => {
    monter('<main id="app"></main>');
    new Function(SCRIPT_RELEVE)();
    await vi.advanceTimersByTimeAsync(5000);
    expect(document.title).toBe('Epic Games');
    document.getElementById('app')!.innerHTML = pageEpic();
    await vi.advanceTimersByTimeAsync(1400);
    expect(document.title).toBe('Epic Games');
    await vi.advanceTimersByTimeAsync(400);
    expect(JSON.parse(document.title.slice(PREFIXE.length))).toMatchObject({ s: true, k: 1 });
  });
});

describe('epic-releve.js V2 : il ne touche à rien', () => {
  it('aucun clic, aucun focus, aucun événement envoyé, aucun champ modifié', async () => {
    const vus: string[] = [];
    for (const t of ['click', 'focus', 'focusin', 'mousedown', 'pointerdown', 'keydown', 'input']) document.addEventListener(t, () => vus.push(t), true);
    const clic = vi.spyOn(HTMLElement.prototype, 'click');
    const focus = vi.spyOn(HTMLElement.prototype, 'focus');
    await relever(pageEpic({ dansLaBoite: '<input id="m" type="email">' }));
    expect(document.title.startsWith(PREFIXE)).toBe(true);
    expect(vus).toEqual([]);
    expect(clic).not.toHaveBeenCalled();
    expect(focus).not.toHaveBeenCalled();
    expect((document.getElementById('m') as HTMLInputElement).value).toBe('');
  });

  it('aucun formulaire envoyé, aucun message vers l’extérieur', async () => {
    const envois: string[] = [];
    vi.spyOn(HTMLFormElement.prototype, 'requestSubmit').mockImplementation(() => envois.push('requestSubmit'));
    vi.spyOn(HTMLFormElement.prototype, 'submit').mockImplementation(() => envois.push('submit()'));
    const message = vi.spyOn(window, 'postMessage');
    await relever(`<form id="f">${pageEpic()}</form>`);
    expect(document.title.startsWith(PREFIXE)).toBe(true);
    expect(envois).toEqual([]);
    expect(message).not.toHaveBeenCalled();
  });

  it('une seule fois par page (une 2e injection ne relance rien)', async () => {
    await relever(pageEpic());
    document.title = 'Epic Games';
    new Function(SCRIPT_RELEVE)();
    await vi.advanceTimersByTimeAsync(30_000);
    expect(document.title).toBe('Epic Games');
  });
});



describe('epic-releve.js V2 : seulement des formes permises (source)', () => {
  it('aucun accès par crochets : un « [ » n’ouvre qu’un tableau', () => {
    const sq = squelette(SCRIPT_RELEVE);
    const fautes = [...sq.matchAll(/([\w$)\]'/])\s*\[/g)].map((m) => sq.slice(Math.max(0, m.index! - 20), m.index! + 10));
    expect(fautes).toEqual([]);
    expect(/([\w$)\]'/])\s*\[/.test(squelette("b['cli' + 'ck']();"))).toBe(true);
  });

  it('aucun texte lu, aucune action, aucune porte de sortie ; le relevé ne contient pas « click »', () => {
    for (const interdit of INTERDITS_COMMUNS) expect(SCRIPT_RELEVE.includes(interdit), interdit).toBe(false);
    // 0.284.0 : « click » n'apparaît qu'UNE fois, dans la présence de l'attribut « onclick » de la structure.
    expect(SCRIPT_RELEVE.split('click').length - 1).toBe(1);
    expect(RELEVE).toContain("    ',o' + bit(e.hasAttribute('onclick'));\n");
    // 0.284.0 (relecture I2) : ni mise en page, ni texte CSS, ni navigation, ni envoi de formulaire, sous aucune forme.
    expect(interditsRenforces(SCRIPT_RELEVE)).toEqual([]);
  });

  it('relecture I2 : les interdits renforcés voient chaque canal (offset, ::before, .content, submit .call, history…)', () => {
    for (const [mutant, attendu] of [
      ['const x = e.offsetWidth > 180;', 'offset'],
      ['const x = e.clientLeft;', 'clientLeft'],
      ['e.scrollIntoView();', 'scroll'],
      ['e.getBoundingClientRect();', 'getBoundingClientRect'],
      ['e.getClientRects();', 'getClientRects'],
      ["s.getPropertyValue('x');", 'getPropertyValue'],
      ['window.getComputedStyle(e).content.length;', '.content'],
      ['if (f) f.submit .call(f);', '.submit'],
      ['f\n  .submit();', '.submit'],
      ['history.back();', 'history'],
      ['location.reload();', 'reload'],
      ["location.href = 'x';", 'location.href='],
      ["location . replace('x');", 'location.replace'],
    ]) {
      expect(interditsRenforces(mutant), mutant).toContain(attendu);
    }
    expect(interditsRenforces("const x = window.getComputedStyle(e, '::before');").length).toBe(2);
    expect(interditsRenforces('  const CLIQUABLE = "*[self::button]";\n  const s = window.getComputedStyle(n);')).toEqual([]);
  });

  it('chaque XPath est une CONSTANTE X_… : un seul document.evaluate, dans `noeuds`, appelé avec X_ seulement', () => {
    expect(SCRIPT_RELEVE.split('document.evaluate(').length - 1).toBe(1);
    expect(SCRIPT_RELEVE).toContain('const r = document.evaluate(x, document, null, XPathResult.ORDERED_NODE_SNAPSHOT_TYPE, null);');
    const appels = [...SCRIPT_RELEVE.matchAll(/noeuds\(([^)]*)\)/g)].map((m) => m[1]);
    expect(appels.length).toBeGreaterThan(3);
    for (const a of appels) expect(/^X_[A-Z_]+$/.test(a), a).toBe(true);
    expect(SCRIPT_RELEVE).toContain('const noeuds = (x) => {');
    // Les X_ ne sont faits QUE de constantes du fichier (aucun appel, aucune donnée de la page).
    const lignesX = RECONNAISSANCE.split('\n').filter((l) => /^\s*const (X_|NET|CLIQUABLE)/.test(l));
    expect(lignesX).toHaveLength(7);
    for (const l of lignesX) {
      const reste = l.replace(/'[^']*'|"[^"]*"/g, '').replace(/[\s;=+]+/g, ' ').trim().split(' ');
      for (const mot of reste) expect(['const', 'NET', 'CLIQUABLE', 'MAJ', 'MIN'].includes(mot) || /^X_[A-Z_]+$/.test(mot), `${l} : ${mot}`).toBe(true);
    }
  });

  it('le titre ne porte que le relevé ; une seule fois par page ; les plafonds', () => {
    expect(SCRIPT_RELEVE.split('document.title =').length - 1).toBe(1);
    expect(SCRIPT_RELEVE).toContain("document.title = 'FROGTEND-RELEVE:' + JSON.stringify(r);");
    expect(RELEVE.trimStart().split('\n').find((l) => !l.trim().startsWith('//'))?.trim()).toBe('if (window.__frogtendReleve) return;');
    expect(RELEVE).toContain('const PLAFOND_MS = 25000;');
    expect(RELEVE).toContain('const CALME_MS = 1500;');
    expect(RELEVE).toContain('const DEBUT_MIN_MS = 3000;');
    expect(RELEVE).toContain('observateur.observe(document.documentElement, { childList: true, subtree: true });');
  });
});
