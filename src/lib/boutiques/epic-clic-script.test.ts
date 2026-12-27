// 0.282.0 (Seb 27/12) : le CLIC sur la carte du compte de la page « choix de compte » d'Epic
// (src-tauri/ressources/gratuits/epic-reconnaissance.js + epic-clic.js, collés par le cœur), essayé sur une page
// SIMULÉE qui imite la page vue chez Seb, toujours APRÈS le relevé dans le même document (comme le cœur) : il clique UNE
// fois sur la carte, jamais sur « Utiliser un autre compte » ni sur « Gérer les comptes », et refuse au moindre doute.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { CLIC, INTERDITS_COMMUNS, monter, pageEpic, SCRIPT_CLIC, SCRIPT_RELEVE, squelette } from './epic-confirmation-factice';

const PREFIXE = 'FROGTEND-CLIC:';

/** Les clics reçus, par identifiant d'élément (écouteurs posés sur la page). */
let recus: string[] = [];
function ecouter() {
  recus = [];
  for (const e of document.querySelectorAll('[id]')) e.addEventListener('click', () => recus.push(e.id));
}

/** Monte la page, lance le relevé (3,5 s : page stable), puis, après `avant` (une page qui change), le clic. */
async function cliquer(html: string, o: { releve?: boolean; avant?: () => void; lang?: string } = {}): Promise<{ k: string; d: string[] } | null> {
  monter(html, { lang: o.lang });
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

  it('une carte en lien, « gérer » glissé entre la carte et « autre compte », un bandeau de cookies : toujours la carte', async () => {
    const html = pageEpic({ dansLaBoite: '<a href="/id/manage" id="gerer2">Gérer les comptes</a>', enPlus: '<div><button id="refuser">Tout refuser</button></div>' }).replace(
      /<button id="carte0"([^>]*)>(.*?)<\/button>/,
      '<a href="/id/login/choisir" id="carte0"$1>$2</a>',
    );
    expect(await cliquer(html)).toEqual({ k: 'clique', d: [] });
    expect(recus).toEqual(['carte0']);
  });

  it('en anglais (non vérifié chez Seb) : la même forme, le même clic', async () => {
    expect(await cliquer(pageEpic({ titre: 'Welcome back', autre: 'Use another account' }), { lang: 'en' })).toEqual({ k: 'clique', d: [] });
    expect(recus).toEqual(['carte0']);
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
    const habille = pageEpic({ cartes: 0 }).replace('<div class="comptes"></div>', '<div class="comptes"><button id="continuer"><span>Continuer</span><span></span><span></span><svg viewBox="0 0 8 8"></svg></button></div>');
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
    const html = pageEpic({ cartes: 0 }).replace('<div class="comptes"></div>', '<div class="comptes"><button id="retour"><svg viewBox="0 0 8 8"><path d="M0 0"></path></svg></button></div>');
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
    const html = pageEpic({ cartes: 0 }).replace('<div class="comptes"></div>', '<div class="comptes"><button id="carte0"><span>a</span><span>b</span><span>c</span></button></div>');
    expect(await cliquer(html)).toEqual({ k: 'refus', d: [] });
    sansClic();
  });

  it('I3 : un cliquable qui ENVELOPPE « autre compte » ou « gérer » n’est jamais une carte', async () => {
    const autour = (id: string, cible: RegExp) =>
      pageEpic().replace(cible, (m) => `<div role="button" id="${id}"><span>x</span><span>y</span><span>a</span><span>b</span><svg viewBox="0 0 8 8"></svg>${m}</div>`);
    expect(await cliquer(autour('env-autre', /<button id="autre"[^>]*>.*?<\/button>/))).toEqual({ k: 'clique', d: [] });
    expect(recus).toEqual(['carte0']);
    expect(await cliquer(autour('env-gerer', /<a id="gerer"[^>]*>.*?<\/a>/))).toEqual({ k: 'clique', d: [] });
    expect(recus).toEqual(['carte0']);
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
      "const ok = page.titre !== null && page.autres.length === 1 && page.cartes.length === 1 && page.defis.length === 0 && page.continuer.length === 0 && signatureIdentique && aPart(page.cartes.at(0));",
    );
  });

  it('aucun texte lu, aucune action fabriquée, aucune navigation ; le titre ne porte que FROGTEND-CLIC', () => {
    for (const interdit of INTERDITS_COMMUNS) expect(SCRIPT_CLIC.includes(interdit), interdit).toBe(false);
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
