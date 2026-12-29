// 0.282.0 (Seb 27/12) : le CLIC sur la carte du compte de la page « choix de compte » d'Epic
// (src-tauri/ressources/gratuits/epic-reconnaissance.js + epic-clic.js, collés par le cœur), essayé sur une page
// SIMULÉE qui imite la page vue chez Seb, toujours APRÈS le relevé dans le même document (comme le cœur) : il clique UNE
// fois sur la carte, jamais sur « Utiliser un autre compte » ni sur « Gérer les comptes », et refuse au moindre doute.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { boutiqueEpic, carteEpic, CLIC, CONNEXION, INTERDITS_COMMUNS, interditsRenforces, monter, pageEpic, SCRIPT_CLIC, SCRIPT_CONNEXION, SCRIPT_RELEVE, squelette } from './epic-confirmation-factice';

const PREFIXE = 'FROGTEND-CLIC:';
/** 0.284.0 : l'adresse vue chez Seb le 27/12 au soir (la même page que /id/login). */
const SWITCH = 'https://www.epicgames.com/id/login/switch-account?redirectUrl=https%3A%2F%2Fstore.epicgames.com%2Fen-US%2F';

/** Les clics reçus, par identifiant d'élément (écouteurs posés sur la page). */
let recus: string[] = [];
function ecouter() {
  recus = [];
  for (const e of document.querySelectorAll('[id]')) e.addEventListener('click', () => recus.push(e.id));
}

/** Monte la page, lance le relevé (3,5 s : page stable), puis, après `avant` (une page qui change), le clic. */
async function cliquer(html: string, o: { releve?: boolean; avant?: () => void; lang?: string; url?: string } = {}): Promise<{ k: string; d: string[] } | null> {
  monter(html, { lang: o.lang, url: o.url });
  ecouter();
  if (o.releve !== false) {
    new Function(SCRIPT_RELEVE)();
    await vi.advanceTimersByTimeAsync(4000);
    expect(document.title.startsWith('FROGTEND-RELEVE:')).toBe(true);
  }
  o.avant?.();
  new Function(SCRIPT_CLIC)();
  await vi.advanceTimersByTimeAsync(0);
  return document.title.startsWith(PREFIXE) ? JSON.parse(document.title.slice(PREFIXE.length)) : null;
}

let clics: ReturnType<typeof vi.spyOn>;
beforeEach(() => {
  vi.useFakeTimers();
  clics = vi.spyOn(HTMLElement.prototype, 'click');
});
afterEach(() => {
  vi.restoreAllMocks();
  vi.useRealTimers();
});

describe('epic-clic.js : il clique sur la carte, une fois', () => {
  it('la page vue chez Seb : UN clic, sur la carte ; jamais « autre compte », « gérer », le bandeau ni le pied de page', async () => {
    expect(await cliquer(pageEpic())).toEqual({ k: 'clique', d: [] });
    expect(clics).toHaveBeenCalledTimes(1);
    expect((clics.mock.instances[0] as unknown as HTMLElement).id).toBe('carte0');
    expect(recus).toEqual(['carte0']);
  });

  it('« gérer » glissé entre la carte et « autre compte », un bandeau de cookies : toujours la carte', async () => {
    const html = pageEpic({ enPlus: '<div><button id="refuser">Tout refuser</button></div>' }).replace('<ul class="comptes">', '<a href="/id/manage" id="gerer2">Gérer les comptes</a><ul class="comptes">');
    expect(await cliquer(html)).toEqual({ k: 'clique', d: [] });
    expect(recus).toEqual(['carte0']);
  });

  it('0.285.0 : la carte EXACTE relevée chez Seb (div de rôle bouton, chevron en image), à switch-account : UN clic, et il BOUILLONNE jusqu’à la racine (là où React écoute)', async () => {
    const racine: { cible: string; bulle: boolean; reel: boolean }[] = [];
    const ecouteRacine = (e: Event) => racine.push({ cible: (e.target as HTMLElement).id, bulle: e.bubbles, reel: e.type === 'click' });
    document.addEventListener('click', ecouteRacine);
    try {
      expect(await cliquer(pageEpic(), { url: SWITCH })).toEqual({ k: 'clique', d: [] });
    } finally {
      document.removeEventListener('click', ecouteRacine);
    }
    expect(clics).toHaveBeenCalledTimes(1);
    expect((clics.mock.instances[0] as unknown as HTMLElement).getAttribute('role')).toBe('button');
    expect(recus).toEqual(['carte0']);
    expect(racine).toEqual([{ cible: 'carte0', bulle: true, reel: true }]);
    // Aucun texte de la page dans le titre rendu (faux nom, fausse adresse, libellé d'accessibilité).
    expect(document.title).not.toMatch(/seb|exemple|s\*\*\*|avatar|ravis|utiliser|gérer/i);
  });

  it('0.285.0 : une carte en LIEN (même forme) : refus, aucun clic (la forme exige un bouton ou un rôle bouton)', async () => {
    const lien = carteEpic(0).replace('<div role="button" tabindex="0"', '<a href="/id/login/choisir"').replace(/<\/div>$/, '</a>');
    expect(await cliquer(pageEpic({ cartes: 0 }).replace('<ul class="comptes"></ul>', `<ul class="comptes">${lien}</ul>`), { url: SWITCH })).toEqual({ k: 'refus', d: [] });
    expect(clics).not.toHaveBeenCalled();
    expect(recus).toEqual([]);
  });

  it('en anglais (non vérifié chez Seb) : la même forme, le même clic', async () => {
    expect(await cliquer(pageEpic({ titre: 'Welcome back', autre: 'Use another account' }), { lang: 'en' })).toEqual({ k: 'clique', d: [] });
    expect(recus).toEqual(['carte0']);
  });

  it('0.284.0 : à /id/login/switch-account (la même page vue chez Seb), la carte bouton : UN clic, sur la carte', async () => {
    expect(await cliquer(pageEpic(), { url: SWITCH })).toEqual({ k: 'clique', d: [] });
    expect(clics).toHaveBeenCalledTimes(1);
    expect(recus).toEqual(['carte0']);
  });

  it('0.284.0 : à switch-account, un « Continuer » présent : refus, aucun clic (ni sur lui, ni sur la carte)', async () => {
    expect(await cliquer(pageEpic({ dansLaBoite: '<button id="continuer" type="submit">Continuer</button>' }), { url: SWITCH })).toEqual({ k: 'refus', d: [] });
    expect(clics).not.toHaveBeenCalled();
    expect(recus).toEqual([]);
  });

  it('0.284.0 : une carte en div cliquable (ni bouton, ni rôle) : refus, aucun clic (la forme n’est pas élargie)', async () => {
    const html = pageEpic({ cartes: 0 }).replace(
      '<ul class="comptes"></ul>',
      '<div class="comptes"><div id="carteDiv" tabindex="0" style="cursor: pointer"><img alt=""><div><p>Seb</p><p>s***@exemple.fr</p></div><svg viewBox="0 0 8 8"></svg></div></div>',
    );
    expect(await cliquer(html, { url: SWITCH })).toEqual({ k: 'refus', d: [] });
    expect(clics).not.toHaveBeenCalled();
    expect(recus).toEqual([]);
  });

  it('une deuxième injection dans le même document : aucun second clic', async () => {
    await cliquer(pageEpic());
    document.title = 'Epic Games';
    new Function(SCRIPT_CLIC)();
    await vi.advanceTimersByTimeAsync(0);
    expect(clics).toHaveBeenCalledTimes(1);
    expect(document.title).toBe('Epic Games');
  });

  it('aucun focus, aucune touche, aucun champ rempli, aucun formulaire envoyé', async () => {
    const vus: string[] = [];
    for (const t of ['focus', 'focusin', 'keydown', 'input', 'submit']) document.addEventListener(t, () => vus.push(t), true);
    const focus = vi.spyOn(HTMLElement.prototype, 'focus');
    const envoi = vi.spyOn(HTMLFormElement.prototype, 'requestSubmit');
    await cliquer(pageEpic());
    expect(vus).toEqual([]);
    expect(focus).not.toHaveBeenCalled();
    expect(envoi).not.toHaveBeenCalled();
  });
});

describe('epic-clic.js : au moindre doute, pas de clic', () => {
  const sansClic = () => {
    expect(clics).not.toHaveBeenCalled();
    expect(recus).toEqual([]);
  };

  it('deux comptes retenus (ou aucun) : refus', async () => {
    expect(await cliquer(pageEpic({ cartes: 2 }))).toEqual({ k: 'refus', d: [] });
    sansClic();
    expect(await cliquer(pageEpic({ cartes: 0 }))).toEqual({ k: 'refus', d: [] });
    sansClic();
  });

  it('un champ de saisie, un mot de passe, un captcha : défi', async () => {
    expect(await cliquer(pageEpic({ dansLaBoite: '<input type="text" name="q">' }))).toEqual({ k: 'defi', d: ['saisie'] });
    sansClic();
    expect(await cliquer(pageEpic({ dansLaBoite: '<input type="password">' }))).toEqual({ k: 'defi', d: ['mdp'] });
    sansClic();
    expect(await cliquer(pageEpic({ enPlus: '<iframe src="https://newassets.hcaptcha.com/captcha"></iframe>' }))).toEqual({ k: 'defi', d: ['hcaptcha'] });
    sansClic();
    expect(await cliquer(pageEpic({ enPlus: '<iframe id="talon_frame_login_prod"></iframe>' }))).toEqual({ k: 'defi', d: ['talon'] });
    sansClic();
  });

  it('un autre titre, un titre approché, « autre compte » absent ou en double : refus', async () => {
    expect((await cliquer(pageEpic({ titre: 'Connexion' }), { releve: false }))?.k).toBe('change');
    sansClic();
    for (const html of [pageEpic({ titre: 'Ravis de vous retrouver !' }), pageEpic({ autre: 'Utiliser un autre compte Epic' }), pageEpic({ dansLaBoite: '<button>Utiliser un autre compte</button>' })]) {
      monter(html);
      ecouter();
      new Function(SCRIPT_RELEVE)();
      await vi.advanceTimersByTimeAsync(26_000);
      new Function(SCRIPT_CLIC)();
      expect(JSON.parse(document.title.slice(PREFIXE.length)).k).toBe('refus');
      sansClic();
    }
  });

  it('le relevé n’a pas tourné dans ce document : changé, aucun clic', async () => {
    expect(await cliquer(pageEpic(), { releve: false })).toEqual({ k: 'change', d: [] });
    sansClic();
  });

  it('la page a changé depuis le relevé (une carte de plus, une carte devenue lien) : changé, aucun clic', async () => {
    const deuxieme = () => document.querySelector('.comptes')!.insertAdjacentHTML('beforeend', '<button id="carte9"><span>a</span><span>b</span><svg viewBox="0 0 8 8"></svg></button>');
    expect(await cliquer(pageEpic(), { avant: deuxieme })).toEqual({ k: 'change', d: [] });
    sansClic();
    const enLien = () => {
      const c = document.getElementById('carte0')!;
      const a = document.createElement('a');
      a.setAttribute('href', '/x');
      a.id = 'carte0';
      a.setAttribute('data-testid', 'account-card');
      a.innerHTML = '<span>a</span><span>b</span><svg viewBox="0 0 8 8"></svg>';
      c.replaceWith(a);
    };
    expect(await cliquer(pageEpic(), { avant: enLien })).toEqual({ k: 'change', d: [] });
    sansClic();
  });

  it('une carte placée APRÈS « autre compte » n’est pas une carte', async () => {
    const html = pageEpic({ cartes: 0 }).replace('<a id="gerer"', '<button id="apres"><span>a</span><span>b</span><svg viewBox="0 0 8 8"></svg></button><a id="gerer"');
    expect(await cliquer(html)).toEqual({ k: 'refus', d: [] });
    sansClic();
  });
});

describe('relecture de sécurité (B1, I3, M3, M4) : jamais autre chose que la carte', () => {
  const sansClic = () => {
    expect(clics).not.toHaveBeenCalled();
    expect(recus).toEqual([]);
  };
  it('P1 : aucune carte, un bouton « Continuer » dans la boîte : refus, aucun clic', async () => {
    expect(await cliquer(pageEpic({ cartes: 0, dansLaBoite: '<button id="continuer" type="submit">Continuer</button>' }))).toEqual({ k: 'refus', d: [] });
    sansClic();
    // Même habillé comme une carte (chevron et trois éléments), « Continuer » n'est jamais une carte.
    const habille = pageEpic({ cartes: 0 }).replace('<ul class="comptes"></ul>', '<ul class="comptes"><button id="continuer"><span>Continuer</span><span></span><span></span><svg viewBox="0 0 8 8"></svg></button></ul>');
    expect(await cliquer(habille)).toEqual({ k: 'refus', d: [] });
    sansClic();
    // Une vraie carte ET un « Continuer » visible : la page n'est pas celle vue chez Seb.
    expect(await cliquer(pageEpic({ dansLaBoite: '<button id="continuer">Continuer</button>' }))).toEqual({ k: 'refus', d: [] });
    sansClic();
  });

  it('P2 : aucune carte, un lien « Mot de passe oublié ? » dans la boîte : refus, aucun clic', async () => {
    expect(await cliquer(pageEpic({ cartes: 0, dansLaBoite: '<a id="oubli" href="/id/forgot-password">Mot de passe oublié ?</a>' }))).toEqual({ k: 'refus', d: [] });
    sansClic();
  });

  it('P4 : la vraie carte retirée du rendu, un « Retour » visible : refus, aucun clic', async () => {
    const html = pageEpic({ dansLaBoite: '<button id="retour">Retour</button>' }).replace('class="carte"', 'class="carte" style="display:none"');
    expect(await cliquer(html)).toEqual({ k: 'refus', d: [] });
    sansClic();
  });

  it('un « Retour » avec une icône svg seule (sans la forme d’une carte) : refus, aucun clic', async () => {
    const html = pageEpic({ cartes: 0 }).replace('<ul class="comptes"></ul>', '<ul class="comptes"><button id="retour"><svg viewBox="0 0 8 8"><path d="M0 0"></path></svg></button></ul>');
    expect(await cliquer(html)).toEqual({ k: 'refus', d: [] });
    sansClic();
  });

  it('contre-relecture I-A : les tracés d’un svg ne comptent pas dans la forme d’une carte', async () => {
    // A1 : un « Retour » dont l'icône a deux tracés (3 éléments en tout, dont 2 DANS le svg).
    expect(await cliquer(pageEpic({ cartes: 0, dansLaBoite: '<button id="retour"><svg><path/><path/></svg></button>' }))).toEqual({ k: 'refus', d: [] });
    sansClic();
    // A2 : un « Retour » avec une icône et un libellé.
    expect(await cliquer(pageEpic({ cartes: 0, dansLaBoite: '<button id="retour"><svg><path/></svg><span>Retour</span></button>' }))).toEqual({ k: 'refus', d: [] });
    sansClic();
    // C1 : un bouton de cookies « Accepter » à icône (deux tracés) dans la boîte, sans carte.
    expect(await cliquer(pageEpic({ cartes: 0, dansLaBoite: '<div id="cookies2"><p>Cookies</p><button id="accepter2"><svg><path/><path/></svg></button></div>' }))).toEqual({ k: 'refus', d: [] });
    sansClic();
  });

  it('une carte sans chevron (trois éléments, pas de svg) : refus', async () => {
    const html = pageEpic({ cartes: 0 }).replace('<ul class="comptes"></ul>', '<ul class="comptes"><button id="carte0"><span>a</span><span>b</span><span>c</span></button></ul>');
    expect(await cliquer(html)).toEqual({ k: 'refus', d: [] });
    sansClic();
  });

  it('I3 : un cliquable qui ENVELOPPE « autre compte » ou « gérer » n’est jamais une carte ; 0.285.0 : il compte comme un second cliquable (refus)', async () => {
    const autour = (id: string, cible: RegExp) =>
      pageEpic().replace(cible, (m) => `<div role="button" tabindex="0" id="${id}"><span>x</span><span>y</span><span>a</span><span>b</span><svg viewBox="0 0 8 8"></svg>${m}</div>`);
    expect(await cliquer(autour('env-autre', /<button id="autre"[^>]*>.*?<\/button>/))).toEqual({ k: 'refus', d: [] });
    sansClic();
    // « Gérer » est APRÈS « autre compte » : ce qui l'enveloppe n'est pas entre le titre et lui (ni carte, ni compté).
    expect(await cliquer(autour('env-gerer', /<a id="gerer"[^>]*>.*?<\/a>/))).toEqual({ k: 'clique', d: [] });
    expect(recus).toEqual(['carte0']);
  });

  it('0.285.0 : variantes de la vraie carte refusées : chevron absent, 2 ou 4 enfants, un lien dedans, « gérer » absent', async () => {
    const vraie = carteEpic(0);
    const avec = (carte: string) => pageEpic({ cartes: 0 }).replace('<ul class="comptes"></ul>', `<ul class="comptes">${carte}</ul>`);
    for (const carte of [
      vraie.replace(/<img[^>]*>/, ''),
      vraie.replace('<div class="avatar"></div>', ''),
      vraie.replace('<div class="avatar"></div>', '<div class="avatar"></div><div></div>'),
      vraie.replace('<p>s***@exemple.fr</p>', '<p>s***@exemple.fr</p><a href="/x" id="lien">x</a>'),
    ]) {
      expect(await cliquer(avec(carte), { url: SWITCH })).toEqual({ k: 'refus', d: [] });
      sansClic();
    }
    expect(await cliquer(pageEpic().replace('<a id="gerer" href="/id/manage">Gérer les comptes</a>', ''), { url: SWITCH })).toEqual({ k: 'refus', d: [] });
    sansClic();
  });

  it('M3 : deux titres (même dans deux langues) : refus', async () => {
    expect(await cliquer(pageEpic({ dansLaBoite: '<h1>Ravis de vous retrouver</h1>' }))).toEqual({ k: 'refus', d: [] });
    sansClic();
    expect(await cliquer(pageEpic().replace('<main', '<h1>Welcome back</h1><main'))).toEqual({ k: 'refus', d: [] });
    sansClic();
  });

  it('M4 : le titre et « autre compte » posés à même la page (le conteneur serait body) : refus', async () => {
    const html = `<h1>Ravis de vous retrouver</h1><button id="carte0" data-testid="account-card"><span>a</span><span>b</span><svg viewBox="0 0 8 8"></svg></button><button id="autre">Utiliser un autre compte</button>`;
    expect(await cliquer(html)).toEqual({ k: 'refus', d: [] });
    sansClic();
  });

  it('M4 : une carte placée AVANT le titre, dans la boîte : pas une carte', async () => {
    const html = pageEpic({ cartes: 0 }).replace('<h1', '<button id="avant"><span>a</span><span>b</span><svg viewBox="0 0 8 8"></svg></button><h1');
    expect(await cliquer(html)).toEqual({ k: 'refus', d: [] });
    sansClic();
  });
});

// 0.284.0 (relecture de sécurité I1 e), repris en 0.285.0 : les scénarios S1 à S4 du relecteur, AVEC la vraie carte
// relevée le 29/12. Chaque scénario est relevé ici ; ses codes sont repris par le test Rust
// `les_scenarios_s1_a_s4_de_la_relecture` : S1 refusé par l'unicité (u = 2), et S1 seul (sans la vraie carte) par la
// forme (k = 0) ; S2 par « gérer » ; S3 et S4 par « Continuer ». Aucun clic dans aucun cas.
describe('relecture de sécurité I1 : les scénarios S1 à S4 (switch-account, vraie carte)', () => {
  const avec = (intrus: string, o: { sansGerer?: boolean; sansCarte?: boolean } = {}) => {
    const html = pageEpic({ cartes: o.sansCarte ? 0 : 1, dansLaBoite: intrus });
    return o.sansGerer ? html.replace('<a id="gerer" href="/id/manage">Gérer les comptes</a>', '') : html;
  };
  const relevePuisClic = async (html: string) => {
    const k = await cliquer(html, { url: SWITCH });
    // Le relevé a été écrasé par le titre du clic : on relit la signature posée par le relevé (mêmes codes).
    return { clic: k, sig: JSON.parse(String((window as unknown as Record<string, unknown>).__frogtendSignature)) };
  };
  const sansClic = () => {
    expect(clics).not.toHaveBeenCalled();
    expect(recus).toEqual([]);
  };
  const S1 = '<a id="retour" href="/id/login"><svg viewBox="0 0 8 8"></svg><span>Retour</span><span></span></a>';

  it('S1 « Retour » en lien à icône, avec la vraie carte : u = 2, refus ; seul : k = 0, refus ; aucun clic', async () => {
    const { clic, sig } = await relevePuisClic(avec(S1));
    expect(sig).toMatchObject({ c: 'id_login_switch_account', k: 1, u: 2, ct: 'role', g: true, a: 1, cn: true });
    expect(clic).toEqual({ k: 'refus', d: [] });
    sansClic();
    const seul = await relevePuisClic(avec(S1, { sansCarte: true }));
    expect(seul.sig).toMatchObject({ k: 0, u: 1, ct: 'aucune' });
    expect(seul.clic).toEqual({ k: 'refus', d: [] });
    sansClic();
  });

  it('S2 « Gérer vos comptes » à icône, sans le vrai « Gérer les comptes » : g faux, u = 2, refus, aucun clic', async () => {
    const { clic, sig } = await relevePuisClic(avec('<button id="gerer3"><svg viewBox="0 0 8 8"></svg><span>Gérer</span><span>vos comptes</span></button>', { sansGerer: true }));
    expect(sig).toMatchObject({ c: 'id_login_switch_account', k: 1, u: 2, g: false });
    expect(clic).toEqual({ k: 'refus', d: [] });
    sansClic();
  });

  it('S3 « Continuer → » d’envoi à icône : compté comme « Continuer » (b = 1), refus, aucun clic', async () => {
    const intrus = '<button id="cont" type="submit"><span>Continuer</span><span>→</span><svg viewBox="0 0 8 8"></svg></button>';
    monter(avec(intrus), { url: SWITCH });
    new Function(SCRIPT_RELEVE)();
    await vi.advanceTimersByTimeAsync(4000);
    expect(JSON.parse(document.title.slice('FROGTEND-RELEVE:'.length))).toMatchObject({ b: 1, r: ['id', 'submit'], k: 1, u: 2, g: true });
    expect((await relevePuisClic(avec(intrus))).clic).toEqual({ k: 'refus', d: [] });
    sansClic();
  });

  it('S4 « Continuer en tant que Seb » à icône : compté comme « Continuer » (b = 1), refus, aucun clic', async () => {
    const intrus = '<button id="cont2"><span>Continuer en tant que Seb</span><span></span><svg viewBox="0 0 8 8"></svg></button>';
    monter(avec(intrus), { url: SWITCH });
    new Function(SCRIPT_RELEVE)();
    await vi.advanceTimersByTimeAsync(4000);
    expect(JSON.parse(document.title.slice('FROGTEND-RELEVE:'.length))).toMatchObject({ b: 1, r: ['id'], k: 1, u: 2, g: true });
    expect((await relevePuisClic(avec(intrus))).clic).toEqual({ k: 'refus', d: [] });
    sansClic();
  });
});

describe('epic-clic.js : après le clic, 10 s d’observation', () => {
  it('un mot de passe demandé juste après le clic : « défi », rendu une seule fois, sans second clic', async () => {
    monter(pageEpic());
    document.getElementById('carte0')!.addEventListener('click', () =>
      setTimeout(() => document.querySelector('.boite')!.insertAdjacentHTML('beforeend', '<input type="password" id="mdp">'), 2000),
    );
    new Function(SCRIPT_RELEVE)();
    await vi.advanceTimersByTimeAsync(4000);
    new Function(SCRIPT_CLIC)();
    expect(JSON.parse(document.title.slice(PREFIXE.length))).toEqual({ k: 'clique', d: [] });
    await vi.advanceTimersByTimeAsync(2500);
    expect(JSON.parse(document.title.slice(PREFIXE.length))).toEqual({ k: 'defi', d: ['mdp'] });
    document.title = 'Epic Games';
    document.querySelector('.boite')!.insertAdjacentHTML('beforeend', '<iframe src="https://hcaptcha.com/x"></iframe>');
    await vi.advanceTimersByTimeAsync(100);
    expect(document.title).toBe('Epic Games');
    expect(clics).toHaveBeenCalledTimes(1);
  });

  it('au-delà de 10 s, plus rien n’est regardé', async () => {
    await cliquer(pageEpic());
    await vi.advanceTimersByTimeAsync(10_100);
    document.title = 'Epic Games';
    document.body.insertAdjacentHTML('beforeend', '<input type="password">');
    await vi.advanceTimersByTimeAsync(100);
    expect(document.title).toBe('Epic Games');
  });
});

describe('epic-clic.js : seulement des formes permises (source)', () => {
  it('UN seul « .click( », sur la seule variable carte, juste après sa seule affectation, après « if (!ok) { »', () => {
    expect(SCRIPT_CLIC.split('.click(').length - 1).toBe(1);
    const lignes = SCRIPT_CLIC.split('\n');
    const i = lignes.findIndex((l) => l.includes('.click('));
    expect(lignes[i]).toBe('  carte.click();');
    expect(lignes[i - 1]).toBe('  const carte = page.cartes.at(0);');
    expect(SCRIPT_CLIC.split('const carte').length - 1).toBe(1);
    expect(SCRIPT_CLIC.indexOf('  if (!ok) {')).toBeGreaterThan(0);
    expect(SCRIPT_CLIC.indexOf('  if (!ok) {')).toBeLessThan(SCRIPT_CLIC.indexOf('  carte.click();'));
    expect(SCRIPT_CLIC).toContain(
      "const ok = page.titre !== null && page.autres.length === 1 && page.gerer.length > 0 && page.cartes.length === 1 && page.cliquables.length === 1 && page.cliquables.at(0) === page.cartes.at(0) && page.defis.length === 0 && page.continuer.length === 0 && signatureIdentique && aPart(page.cartes.at(0));",
    );
  });

  it('aucun texte lu, aucune action fabriquée, aucune navigation ; le titre ne porte que FROGTEND-CLIC', () => {
    for (const interdit of INTERDITS_COMMUNS) expect(SCRIPT_CLIC.includes(interdit), interdit).toBe(false);
    // 0.284.0 (relecture I2) : les interdits renforcés valent aussi pour le clic.
    expect(interditsRenforces(SCRIPT_CLIC)).toEqual([]);
    // Le bout du clic ne touche jamais à l'adresse (la reconnaissance ne fait que LIRE l'hôte et le chemin).
    expect(CLIC.includes('location')).toBe(false);
    expect(SCRIPT_CLIC.split('document.title =').length - 1).toBe(1);
    expect(SCRIPT_CLIC).toContain("document.title = 'FROGTEND-CLIC:' + JSON.stringify({ k: k, d: d });");
    const sq = squelette(SCRIPT_CLIC);
    expect([...sq.matchAll(/([\w$)\]'/])\s*\[/g)].map((m) => sq.slice(Math.max(0, m.index! - 20), m.index! + 10))).toEqual([]);
  });

  it('une seule fois par document, et le relevé exigé dans ce document', () => {
    const debut = CLIC.split('\n').filter((l) => l.trim() && !l.trim().startsWith('//'));
    expect(debut.slice(0, 2).map((l) => l.trim())).toEqual(['if (window.__frogtendClic) return;', 'window.__frogtendClic = true;']);
    expect(CLIC).toContain("if (!window.__frogtendReleve || typeof vue !== 'string') {");
    expect(CLIC).toContain('const signatureIdentique = signature(page) === vue;');
    expect(CLIC).toContain('setTimeout(() => observateur.disconnect(), 10000);');
  });
});

// 0.285.0 (Seb 29/12) : le clic « Sign in » de la boutique (epic-reconnaissance.js + epic-connexion.js), seulement si le
// clic sur la carte n'a pas suffi (le cœur décide quand ; ce script ne fait que revérifier et cliquer UNE fois).
describe('epic-connexion.js : « Sign in », une fois, sur la seule boutique', () => {
  const BOUTIQUE = 'https://store.epicgames.com/fr/';
  const PREFIXE_C = 'FROGTEND-CONNEXION:';
  const signIn = async (html: string, url = BOUTIQUE, preparer?: () => void) => {
    monter(html, { url });
    preparer?.();
    ecouter();
    new Function(SCRIPT_CONNEXION)();
    await vi.advanceTimersByTimeAsync(0);
    return document.title.startsWith(PREFIXE_C) ? JSON.parse(document.title.slice(PREFIXE_C.length)) : null;
  };
  const sansClic = () => {
    expect(clics).not.toHaveBeenCalled();
    expect(recus).toEqual([]);
  };

  it('la boutique non connectée (vue chez Seb le 28/12) : UN clic, sur « Sign in » ; la barre de recherche ne gêne pas', async () => {
    expect(await signIn(boutiqueEpic())).toEqual({ k: 'clique', d: [], n: 1, o: 'doc' });
    expect(clics).toHaveBeenCalledTimes(1);
    expect(recus).toEqual(['signin']);
    expect(document.title).not.toMatch(/sign|rechercher|jeu|store/i);
  });

  it('« Se connecter » en bouton, en capitales : reconnu ; un libellé approché ne l’est pas', async () => {
    expect(await signIn(boutiqueEpic({ signIn: '<button id="sc" style="text-transform: uppercase">SE CONNECTER</button>' }))).toEqual({ k: 'clique', d: [], n: 1, o: 'doc' });
    expect(recus).toEqual(['sc']);
    clics.mockClear();
    for (const l of ['<a href="/x" id="g">Sign in with Google</a>', '<a href="/x" id="g">Sign</a>', '<span id="g">Sign in</span>']) {
      expect(await signIn(boutiqueEpic({ signIn: l }))).toEqual({ k: 'absent', d: [], n: 0, o: 'absent' });
      sansClic();
    }
  });

  it('deux « Sign in » visibles : aucun clic ; un second caché ne compte pas', async () => {
    const deux = boutiqueEpic({ enPlus: '<div><a href="/id/login" id="signin2">Sign in</a></div>' });
    expect(await signIn(deux)).toEqual({ k: 'plusieurs', d: [], n: 2, o: 'doc' });
    sansClic();
    expect(await signIn(boutiqueEpic({ enPlus: '<div style="display:none"><a href="/id/login" id="signin2">Sign in</a></div>' }))).toEqual({ k: 'clique', d: [], n: 1, o: 'doc' });
    expect(recus).toEqual(['signin']);
  });

  // Relecture m3 : un « Sign in » en rôle de bouton ou de lien (pas une balise button / a) est reconnu aussi.
  it('« Sign in » en role=button et « Se connecter » en role=link : reconnus, un clic', async () => {
    for (const [html, id] of [
      ['<div role="button" tabindex="0" id="rb">Sign in</div>', 'rb'],
      ['<span role="link" tabindex="0" id="rl">Se connecter</span>', 'rl'],
    ]) {
      clics.mockClear();
      expect(await signIn(boutiqueEpic({ signIn: html })), id).toEqual({ k: 'clique', d: [], n: 1, o: 'doc' });
      expect(clics).toHaveBeenCalledTimes(1);
      expect(recus).toEqual([id]);
    }
  });

  // Relecture m1 : l'en-tête de la boutique est un composant (<egs-navigation>) ; son « Sign in » peut être dans une
  // racine fantôme OUVERTE : cherché là aussi, par la même égalité, l'unicité comptée sur le tout.
  describe('dans une racine fantôme ouverte', () => {
    let dansOmbre: string[] = [];
    const ombre = (contenu: string, o: { cache?: boolean; ferme?: boolean } = {}) => () => {
      const hote = document.createElement('egs-navigation');
      if (o.cache) hote.setAttribute('style', 'display:none');
      document.body.prepend(hote);
      const racine = hote.attachShadow({ mode: o.ferme ? 'closed' : 'open' });
      racine.innerHTML = contenu;
      dansOmbre = [];
      for (const e of racine.querySelectorAll('[id]')) e.addEventListener('click', () => dansOmbre.push(e.id));
    };
    const SANS = boutiqueEpic({ signIn: '' });
    const SIGN_IN_OMBRE = '<nav><div class="droite"><a href="https://www.epicgames.com/id/login" id="sombre"><span>Sign in</span></a></div></nav>';

    it('le seul « Sign in » est dans l’ombre : UN clic, sur lui ; « o » dit « shadow »', async () => {
      expect(await signIn(SANS, BOUTIQUE, ombre(SIGN_IN_OMBRE))).toEqual({ k: 'clique', d: [], n: 1, o: 'shadow' });
      expect(clics).toHaveBeenCalledTimes(1);
      expect(dansOmbre).toEqual(['sombre']);
      expect(document.title).not.toMatch(/sign/i);
    });

    it('un élément de premier niveau de la racine peut être le bouton lui-même', async () => {
      expect(await signIn(SANS, BOUTIQUE, ombre('<button id="sb">SE CONNECTER</button>'))).toEqual({ k: 'clique', d: [], n: 1, o: 'shadow' });
      expect(dansOmbre).toEqual(['sb']);
    });

    it('un dans le document ET un dans l’ombre : aucun clic (« mixte ») ; deux dans l’ombre : aucun clic', async () => {
      expect(await signIn(boutiqueEpic(), BOUTIQUE, ombre(SIGN_IN_OMBRE))).toEqual({ k: 'plusieurs', d: [], n: 2, o: 'mixte' });
      sansClic();
      expect(dansOmbre).toEqual([]);
      expect(await signIn(SANS, BOUTIQUE, ombre(SIGN_IN_OMBRE + '<a href="/x" id="s2">Sign in</a>'))).toEqual({ k: 'plusieurs', d: [], n: 2, o: 'shadow' });
      sansClic();
      expect(dansOmbre).toEqual([]);
    });

    it('un hôte caché, un « Sign in » caché dans l’ombre, un libellé approché, une racine fermée : rien', async () => {
      for (const prep of [
        ombre(SIGN_IN_OMBRE, { cache: true }),
        ombre('<a href="/x" id="sc" style="display:none">Sign in</a>'),
        ombre('<a href="/x" id="sg">Sign in with Google</a>'),
        ombre(SIGN_IN_OMBRE, { ferme: true }),
      ]) {
        expect(await signIn(SANS, BOUTIQUE, prep)).toEqual({ k: 'absent', d: [], n: 0, o: 'absent' });
        sansClic();
        expect(dansOmbre).toEqual([]);
      }
      // Le « Sign in » du document reste seul compté quand l'ombre n'en a qu'un caché.
      expect(await signIn(boutiqueEpic(), BOUTIQUE, ombre('<a href="/x" id="sc" style="display:none">Sign in</a>'))).toEqual({ k: 'clique', d: [], n: 1, o: 'doc' });
      expect(recus).toEqual(['signin']);
    });

    it('l’ombre sur un autre hôte : aucun clic', async () => {
      expect((await signIn(SANS, 'https://www.epicgames.com/id/login', ombre(SIGN_IN_OMBRE)))?.k).toBe('hote');
      sansClic();
      expect(dansOmbre).toEqual([]);
    });
  });

  it('« Sign in » sur un autre hôte (connexion d’Epic, sosie, autre site) : aucun clic', async () => {
    // Relecture m2 : un sosie qui FINIT par « store.epicgames.com », et un sous-domaine de la boutique.
    for (const url of [
      'https://www.epicgames.com/id/login',
      'https://store.epicgames.com.evil.com/',
      'https://evil.com/',
      'https://epicgames.com/store',
      'https://evilstore.epicgames.com/',
      'https://www.store.epicgames.com/',
    ]) {
      expect((await signIn(boutiqueEpic(), url))?.k, url).toBe('hote');
      sansClic();
    }
  });

  it('un défi sur la page (mot de passe, code, captcha, adresse) : aucun clic', async () => {
    for (const [d, html] of [
      ['mdp', '<input type="password">'],
      ['code', '<input autocomplete="one-time-code">'],
      ['hcaptcha', '<iframe src="https://hcaptcha.com/x"></iframe>'],
      ['email', '<input type="email">'],
    ]) {
      expect(await signIn(boutiqueEpic({ enPlus: html }))).toEqual({ k: 'defi', d: [d], n: 1, o: 'doc' });
      sansClic();
    }
  });

  it('une seule fois par document : jamais un second clic', async () => {
    await signIn(boutiqueEpic());
    document.title = 'Epic Games';
    new Function(SCRIPT_CONNEXION)();
    await vi.advanceTimersByTimeAsync(0);
    expect(clics).toHaveBeenCalledTimes(1);
    expect(document.title).toBe('Epic Games');
  });

  it('source : un seul « .click( » sur le seul bouton, après les gardes ; mêmes interdits que le clic de la carte', () => {
    expect(SCRIPT_CONNEXION.split('.click(').length - 1).toBe(1);
    const lignes = SCRIPT_CONNEXION.split('\n');
    const i = lignes.findIndex((l) => l.includes('.click('));
    expect(lignes[i]).toBe('  bouton.click();');
    expect(lignes[i - 1]).toBe('  const bouton = boutons.at(0);');
    for (const g of ["  if (hote() !== 'store') {", '  if (d.length) {', '  if (boutons.length !== 1) {']) expect(SCRIPT_CONNEXION.indexOf(g)).toBeLessThan(SCRIPT_CONNEXION.indexOf('  bouton.click();'));
    for (const interdit of INTERDITS_COMMUNS) expect(SCRIPT_CONNEXION.includes(interdit), interdit).toBe(false);
    expect(interditsRenforces(SCRIPT_CONNEXION)).toEqual([]);
    expect(CONNEXION.includes('location')).toBe(false);
    expect(SCRIPT_CONNEXION.split('document.title =').length - 1).toBe(1);
    const sq = squelette(SCRIPT_CONNEXION);
    expect([...sq.matchAll(/([\w$)\]'/])\s*\[/g)].map((m) => sq.slice(Math.max(0, m.index! - 20), m.index! + 10))).toEqual([]);
    expect(sq.split('click').length - 1).toBe(1);
    // Relecture m1 : deux recherches seulement, l'une sur le document, l'autre (relative) dans chaque racine ouverte.
    expect([...CONNEXION.matchAll(/noeuds\(([^)]*)\)/g)].map((m) => m[1])).toEqual(['X_SE_CONNECTER', 'X_SE_CONNECTER_OMBRE, c']);
  });
});
