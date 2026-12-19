// Le script de la fenêtre cachée qui lit les offres d'Amazon Prime sur Luna (src-tauri/ressources/gratuits/luna.js,
// lot LU1), essayé sur une page Luna SIMULÉE (forme d'après le relevé du 19/12 et les projets libres) : ce qu'il remet
// au cœur (l'en-tête, puis les morceaux demandés un à un, ou l'étape d'un échec), en français ET en anglais, avec les
// trois états et les boutiques ; jamais le nom du compte Amazon ni celui du compte Epic ; jamais un clic sur une offre.
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { afterEach, describe, expect, it, vi } from 'vitest';

const SCRIPT = readFileSync(resolve(process.cwd(), 'src-tauri/ressources/gratuits/luna.js'), 'utf8');
const dom = (globalThis as unknown as { jsdom: { reconfigure(o: { url: string }): void } }).jsdom;
const fenetre = window as unknown as Record<string, unknown>;

const IMAGE = 'https://m.media-amazon.com/images/I/71BlCQMmcSL._FMwebp_.jpg';
/** Les noms des comptes affichés par la page : ils ne doivent JAMAIS sortir. */
const COMPTE_AMAZON = 'Sébastien Secret';
const COMPTE_EPIC = 'SebEpicSecret';

type Action = 'recuperer-bouton' | 'recuperer-lien' | 'recupere' | 'jouer' | 'aucune';
interface Carte {
  titre: string;
  action: Action;
  pastille?: string;
  date?: string;
  slug?: string;
  langue?: 'fr' | 'en';
}

function action(a: Action, en: boolean): string {
  switch (a) {
    case 'recuperer-bouton':
      return `<button data-a-target="FGWPOffer">${en ? 'Claim game' : 'Récupérer le jeu'}</button>`;
    case 'recuperer-lien':
      return `<a data-a-target="FGWPOffer" href="/claims/autre">${en ? 'Claim game' : 'Récupérer le jeu'}</a>`;
    case 'recupere':
      return `<button disabled><span>✔</span> ${en ? 'Claimed' : 'Récupéré'}</button><a data-a-target="item-how-to-play" href="/claims/comment">${en ? 'How to play' : 'Comment jouer'}</a>`;
    case 'jouer':
      return `<button>${en ? 'Play' : 'Jouer'}</button>`;
    default:
      return '';
  }
}

function carte(c: Carte): string {
  const en = c.langue === 'en';
  return `<div class="item-card">
    <a data-a-target="learn-more-card" href="/claims/${c.slug ?? c.titre.toLowerCase().replace(/[^a-z0-9]+/g, '-')}/dp/AMZN1?ref=liste">
      <img src="${IMAGE}" alt="">
      ${c.pastille ?? ''}
    </a>
    <div class="item-card-details__body__primary"><h3>${c.titre}</h3></div>
    ${c.date ? `<p>${c.date}</p>` : ''}
    <div class="item-card__action">${action(c.action, en)}</div>
  </div>`;
}

function page(cartes: Carte[], o: { en?: boolean; connecte?: boolean; extra?: string } = {}): string {
  const en = !!o.en;
  return `<header>${o.connecte === false ? `<button>${en ? 'Sign in' : 'Se connecter'}</button>` : `<span data-a-target="user-dropdown-first-name-text">${COMPTE_AMAZON}</span>`}</header>
  <nav>
    <button role="tab" aria-selected="true">${en ? 'All' : 'Tous'}</button>
    <button role="tab" data-onglet aria-selected="false">${en ? 'Claim Games' : 'Récupérez Des Jeux'}</button>
    <button role="tab" aria-selected="false">${en ? 'Play Now' : 'Jouer Maintenant'}</button>
  </nav>
  ${o.extra ?? ''}
  <main><div data-a-target="offer-list-FGWP_FULL">${cartes.map(carte).join('')}</div></main>`;
}

const fini = (u: string) => /^https:\/\/frogtend\.invalid\/luna-(entete|absent|changee|connecte)#/.test(u);

/** Lance le script sur cette page et rend ses remises, jusqu'à la première remise finale. */
async function lancer(html: string, o: { mode?: string; defilement?: () => void; url?: string } = {}) {
  dom.reconfigure({ url: o.url ?? 'https://luna.amazon.fr/claims/home' });
  document.body.innerHTML = html;
  delete fenetre.__frogtendLunaLance;
  delete fenetre.__frogtendLuna;
  delete fenetre.__frogtendMode;
  if (o.mode) fenetre.__frogtendMode = o.mode;
  const remis: string[] = [];
  fenetre.__remettre = (u: string) => remis.push(u);
  const proto = Element.prototype as unknown as { scrollIntoView?: () => void };
  proto.scrollIntoView = o.defilement;
  // jsdom ne fait pas défiler la fenêtre : un défilement sans effet (et sans message « Not implemented »).
  const scrollTo = window.scrollTo;
  window.scrollTo = (() => {}) as typeof window.scrollTo;
  // Les clics : jamais sur une offre ; l'onglet seulement.
  const clics: string[] = [];
  document.addEventListener('click', (e) => clics.push((e.target as HTMLElement).outerHTML.slice(0, 80)), true);
  vi.useFakeTimers({ toFake: ['setTimeout'] });
  new Function(SCRIPT.replace(/location\.replace\(/g, 'window.__remettre('))();
  for (let i = 0; i < 400 && !remis.some(fini); i++) await vi.advanceTimersByTimeAsync(500);
  vi.useRealTimers();
  delete proto.scrollIntoView;
  window.scrollTo = scrollTo;
  return { remis, clics };
}

/** Décode du base64url (UTF-8). */
function decoder(b: string): unknown {
  const binaire = atob(b.replace(/-/g, '+').replace(/_/g, '/'));
  return JSON.parse(new TextDecoder().decode(Uint8Array.from(binaire, (c) => c.charCodeAt(0))));
}

/** Demande au script le morceau k (comme le cœur) et rend ses offres. */
function morceau(remis: string[], k: number): { k: number; n: number; offres: string[][] } {
  (fenetre.__frogtendLuna as (k: number) => void)(k);
  const u = remis[remis.length - 1];
  expect(u.startsWith('https://frogtend.invalid/luna-offres#')).toBe(true);
  const [kk, n, b] = u.slice('https://frogtend.invalid/luna-offres#'.length).split('/');
  return { k: Number(kk), n: Number(n), offres: decoder(b) as string[][] };
}

/** Aucune remise ne contient un nom de compte (en clair ou décodée). */
function rienDuCompte(remis: string[]) {
  for (const u of remis) {
    const f = u.split('#')[1] ?? '';
    const lisible = (() => {
      try {
        return JSON.stringify(decoder(f.split('/').pop() ?? ''));
      } catch {
        return '';
      }
    })();
    for (const t of [u, decodeURIComponent(u), lisible]) {
      expect(t).not.toContain('Sébastien');
      expect(t).not.toContain('Secret');
    }
  }
}

afterEach(() => {
  vi.useRealTimers();
  document.body.innerHTML = '';
});

const CARTES_FR: Carte[] = [
  { titre: 'Jeu Amazon', action: 'recuperer-bouton', date: 'Disponible via 20 janv. 2027 (en 32 jours)' },
  { titre: 'Jeu Epic', action: 'recuperer-lien', pastille: `<span>EPIC GAMES</span><span>Envoyer dans votre bibliothèque Epic Games Store : ${COMPTE_EPIC}</span>` },
  { titre: 'Jeu GOG', action: 'recupere', pastille: '<span>gog.com</span>' },
  { titre: 'Jeu Legacy', action: 'recuperer-lien', pastille: '<span>Legacy Games</span>', date: 'Disponible via 3 févr. 2027' },
  { titre: 'Arcadia Fallen', action: 'jouer', pastille: '<svg aria-label="Couronne"></svg>' },
];

describe('luna.js — la lecture des offres', () => {
  it('en français : les trois états, les quatre boutiques et Luna, la date ; seul l’onglet est cliqué', async () => {
    const { remis, clics } = await lancer(page(CARTES_FR));
    expect(remis.filter((u) => u.includes('/luna-progres#')).length).toBeGreaterThan(2);
    expect(remis[remis.length - 1]).toBe('https://frogtend.invalid/luna-entete#1-1-5-5');
    const m = morceau(remis, 0);
    expect([m.k, m.n]).toEqual([0, 1]);
    expect(m.offres).toEqual([
      ['Jeu Amazon', IMAGE, 'amazon', 'a_recuperer', 'https://luna.amazon.fr/claims/jeu-amazon/dp/AMZN1?ref=liste', '2027-01-20'],
      ['Jeu Epic', IMAGE, 'epic', 'a_recuperer', 'https://luna.amazon.fr/claims/jeu-epic/dp/AMZN1?ref=liste', ''],
      ['Jeu GOG', IMAGE, 'gog', 'recupere', 'https://luna.amazon.fr/claims/jeu-gog/dp/AMZN1?ref=liste', ''],
      ['Jeu Legacy', IMAGE, 'legacy', 'a_recuperer', 'https://luna.amazon.fr/claims/jeu-legacy/dp/AMZN1?ref=liste', '2027-02-03'],
      ['Arcadia Fallen', IMAGE, 'luna', 'jouer', 'https://luna.amazon.fr/claims/arcadia-fallen/dp/AMZN1?ref=liste', ''],
    ]);
    // Un seul clic : l'onglet « Récupérez Des Jeux » ; jamais une offre.
    expect(clics).toHaveLength(1);
    expect(clics[0]).toContain('data-onglet');
    rienDuCompte(remis);
  });

  it('en anglais : les mêmes repères donnent les mêmes états', async () => {
    const cartes: Carte[] = [
      { titre: 'Amazon Game', action: 'recuperer-bouton', langue: 'en', date: 'Ends Jan 20, 2027' },
      { titre: 'GOG Game', action: 'recuperer-lien', langue: 'en', pastille: '<span>gog.com</span>' },
      { titre: 'Claimed Game', action: 'recupere', langue: 'en', pastille: '<span>EPIC GAMES</span>' },
      { titre: 'Cloud Game', action: 'jouer', langue: 'en' },
      { titre: 'Legacy Game', action: 'recuperer-lien', langue: 'en', pastille: '<span>Legacy Games</span>' },
    ];
    const { remis, clics } = await lancer(page(cartes, { en: true }), { url: 'https://luna.amazon.com/claims/home' });
    expect(remis[remis.length - 1]).toBe('https://frogtend.invalid/luna-entete#1-1-5-5');
    const o = morceau(remis, 0).offres.map((x) => [x[0], x[2], x[3], x[5]]);
    expect(o).toEqual([
      ['Amazon Game', 'amazon', 'a_recuperer', '2027-01-20'],
      ['GOG Game', 'gog', 'a_recuperer', ''],
      ['Claimed Game', 'epic', 'recupere', ''],
      ['Cloud Game', 'luna', 'jouer', ''],
      ['Legacy Game', 'legacy', 'a_recuperer', ''],
    ]);
    expect(clics).toHaveLength(1);
    rienDuCompte(remis);
  });

  it('fait défiler jusqu’à ce que le nombre de cartes ne bouge plus (chargement au défilement)', async () => {
    let n = 2;
    const ajouter = () => {
      if (n >= 7) return;
      n++;
      document.querySelector('[data-a-target="offer-list-FGWP_FULL"]')!.insertAdjacentHTML('beforeend', carte({ titre: `Jeu ${n}`, action: 'recuperer-bouton' }));
    };
    const { remis } = await lancer(page([{ titre: 'Jeu 1', action: 'recuperer-bouton' }, { titre: 'Jeu 2', action: 'recuperer-bouton' }]), { defilement: ajouter });
    expect(morceau(remis, 0).offres.map((o) => o[0])).toEqual(['Jeu 1', 'Jeu 2', 'Jeu 3', 'Jeu 4', 'Jeu 5', 'Jeu 6', 'Jeu 7']);
    // Les progrès disent le nombre de cartes vues (le délai du cœur repart à chacun).
    const progres = remis.filter((u) => u.includes('/luna-progres#')).map((u) => Number(u.split('#')[1]));
    expect(Math.max(...progres)).toBe(7);
    // L'en-tête dit le nombre de cartes avant (2) et après (7) le défilement : des nombres seulement.
    expect(remis.filter((u) => u.includes('/luna-entete#'))).toEqual(['https://frogtend.invalid/luna-entete#1-1-2-7']);
  });

  it('remet la liste en morceaux de 25, demandés un à un', async () => {
    const cartes = Array.from({ length: 30 }, (_, i) => ({ titre: `Jeu ${i + 1}`, action: 'recuperer-bouton' as const }));
    const { remis } = await lancer(page(cartes));
    expect(remis[remis.length - 1]).toBe('https://frogtend.invalid/luna-entete#1-2-30-30');
    expect(morceau(remis, 0).offres).toHaveLength(25);
    const m1 = morceau(remis, 1);
    expect([m1.k, m1.n, m1.offres.length]).toEqual([1, 2, 5]);
    // Un morceau hors liste : rien.
    const avant = remis.length;
    (fenetre.__frogtendLuna as (k: number) => void)(2);
    expect(remis.length).toBe(avant);
  });

  it('pas connecté (français ou anglais) : « deconnecte », rien d’autre', async () => {
    for (const en of [false, true]) {
      const { remis } = await lancer(page(CARTES_FR, { connecte: false, en }));
      expect(remis[remis.length - 1]).toBe('https://frogtend.invalid/luna-absent#deconnecte');
      expect(remis.some((u) => u.includes('/luna-offres#'))).toBe(false);
      // Dès son lancement, le script se signale (le délai du cœur repart), même s'il n'y a rien à lire.
      expect(remis[0]).toBe('https://frogtend.invalid/luna-progres#0');
    }
  });

  /** Les clés de SEL dans luna.js : les seuls noms qu'un relevé de diagnostic peut contenir (plus « total »). */
  const CLES = ['connecte', 'connexion', 'ongletJeux', 'liste', 'offre', 'commentJouer', 'titre', 'fiche', 'essaiPrime', 'bandeau', 'total'];

  it('connecté mais aucune carte reconnue : « page changée », c1, seulement NOS repères et des nombres', async () => {
    const html = `<header><span data-a-target="user-dropdown-first-name-text">${COMPTE_AMAZON}</span></header>
      <main><div data-a-target="nouvelle-liste"><div data-a-target="nouvelle-carte">Un jeu</div><div data-a-target="nouvelle-carte">Autre</div></div>
      <span data-a-target="bonjour Sébastien !">x</span></main>`;
    const { remis } = await lancer(html);
    const u = remis[remis.length - 1];
    expect(u.startsWith('https://frogtend.invalid/luna-changee#c1.')).toBe(true);
    const d = decoder(u.split('#')[1].slice(3)) as [string, number][];
    // Aucun nom inconnu ne sort (ni « nouvelle-carte », ni un nom fabriqué par la page).
    expect(d.map(([n]) => n)).toEqual(CLES);
    expect(d.every(([, n]) => Number.isInteger(n))).toBe(true);
    expect(Object.fromEntries(d)).toMatchObject({ connecte: 1, liste: 0, offre: 0, total: 5 });
    expect(JSON.stringify(d)).not.toMatch(/nouvelle|bonjour|Sbastien|Un jeu/);
    rienDuCompte(remis);
  });

  it('ni connecté ni bouton de connexion : « page changée » en c0 (jamais pris pour connecté)', async () => {
    const { remis } = await lancer('<main><div data-a-target="autre-chose">x</div></main>');
    const u = remis[remis.length - 1];
    expect(u.startsWith('https://frogtend.invalid/luna-changee#c0.')).toBe(true);
    expect(Object.fromEntries(decoder(u.split('#')[1].slice(3)) as [string, number][])).toMatchObject({ connecte: 0, total: 1 });
  });

  it('un bouton data-type="Game" dans une carte (« Récupérer le jeu ») n’est jamais cliqué : seul l’onglet l’est', async () => {
    const piege = `<div class="item-card">
      <img src="${IMAGE}" alt="">
      <div class="item-card-details__body__primary"><h3>Jeu piégé</h3></div>
      <button data-type="Game">Récupérer le jeu</button>
    </div>`;
    const html = page(CARTES_FR).replace('<main><div data-a-target="offer-list-FGWP_FULL">', `<main><div data-a-target="offer-list-FGWP_FULL">${piege}`);
    const { clics } = await lancer(html);
    expect(clics.some((c) => c.includes('Récupérer'))).toBe(false);
    expect(clics).toHaveLength(1);
    expect(clics[0]).toContain('data-onglet');
    // Le même bouton HORS de la liste, mais avec le libellé d'une offre : jamais cliqué non plus.
    const dehors = page(CARTES_FR).replace('<main>', '<button data-type="Game">Récupérer le jeu</button><main>');
    const r = await lancer(dehors);
    expect(r.clics.some((c) => c.includes('Récupérer'))).toBe(false);
  });

  it('abonné avec un lien « Essayer Prime Video » dans l’en-tête : jamais « pas abonné »', async () => {
    const html = page([{ titre: 'Jeu Amazon', action: 'recuperer-bouton' }]).replace('</header>', '<a href="/video">Essayer Prime Video</a><a href="/prime">Essayer Prime gratuitement</a></header>');
    const { remis } = await lancer(html);
    expect(remis[remis.length - 1]).toBe('https://frogtend.invalid/luna-entete#1-1-1-1');
    // Un appel à s'abonner dans la liste, mais une offre déjà récupérée : le compte est abonné.
    const recupere = page([{ titre: 'Jeu GOG', action: 'recupere' }]).replace('<main><div data-a-target="offer-list-FGWP_FULL">', '<main><div data-a-target="offer-list-FGWP_FULL"><a href="/prime">Essayer Prime</a>');
    const r = await lancer(recupere);
    expect(r.remis[r.remis.length - 1]).toBe('https://frogtend.invalid/luna-entete#1-1-1-1');
  });

  it('sans titre lisible, le titre ne vient que de la vignette (jamais du logo d’une pastille)', async () => {
    const html = page([]).replace(
      '<div data-a-target="offer-list-FGWP_FULL">',
      `<div data-a-target="offer-list-FGWP_FULL"><div class="item-card"><span><img src="https://exemple.invalid/epic.png" alt="EPIC GAMES"></span><img src="${IMAGE}" alt="Vrai titre"><button data-a-target="FGWPOffer">Récupérer le jeu</button></div>`,
    );
    const { remis } = await lancer(html);
    expect(morceau(remis, 0).offres.map((o) => [o[0], o[1]])).toEqual([['Vrai titre', IMAGE]]);
  });

  it('pas abonné à Prime : l’en-tête le dit, avec un morceau vide', async () => {
    const { remis } = await lancer(page([], { extra: '<div data-a-target="prime-upsell-banner"><a href="/prime">Essayer Prime gratuitement</a></div>' }));
    expect(remis[remis.length - 1]).toBe('https://frogtend.invalid/luna-entete#0-1-0-0');
    expect(morceau(remis, 0).offres).toEqual([]);
  });

  it('pastille sans texte (supposé) : image sans alt, <title> de svg, fond CSS ; sinon boutique inconnue', async () => {
    const cartes: Carte[] = [
      { titre: 'Abriss', action: 'recuperer-lien', pastille: '<img src="https://exemple.invalid/x/epic-games-logo.svg?v=2">' },
      { titre: 'Jeu GOG', action: 'recuperer-lien', pastille: '<svg><title>GOG.com</title></svg>' },
      { titre: 'Couronne', action: 'recuperer-lien', pastille: '<span style="background-image: url(\'/i/crown.svg\')"></span>' },
      // La pastille dessinée DANS l'image (relevé de Seb, 20/12) : rien à lire, donc « inconnue » (jamais deviné).
      { titre: 'Mystère', action: 'recuperer-lien' },
      // Un bouton d'offre : Amazon, comme avant.
      { titre: 'Jeu Amazon', action: 'recuperer-bouton' },
    ];
    const { remis } = await lancer(page(cartes));
    expect(morceau(remis, 0).offres.map((o) => [o[0], o[2]])).toEqual([
      ['Abriss', 'epic'],
      ['Jeu GOG', 'gog'],
      ['Couronne', 'luna'],
      ['Mystère', 'inconnue'],
      ['Jeu Amazon', 'amazon'],
    ]);
  });

  it('le relevé des pastilles : remis avant l’en-tête, borné, sans texte de compte ni requête', async () => {
    const cartes: Carte[] = Array.from({ length: 14 }, (_, i) => ({
      titre: `Jeu ${i + 1}`,
      action: 'recuperer-lien' as const,
      pastille: `<img class="badge" data-boutique="x" src="https://exemple.invalid/x/epic-games-logo.svg?jeton=secret"><span aria-label="Envoyer dans votre bibliothèque Epic Games Store : ${COMPTE_EPIC}"></span>`,
    }));
    const { remis } = await lancer(page(cartes));
    const i = remis.findIndex((u) => u.includes('/luna-releve#'));
    expect(i).toBeGreaterThan(-1);
    expect(i).toBeLessThan(remis.findIndex((u) => u.includes('/luna-entete#')));
    const r = decoder(remis[i].split('#')[1]) as [string, string, string, string, string[], unknown[][]][];
    expect(r).toHaveLength(12);
    const [titre, boutique, lien, action, , elements] = r[0];
    expect([titre, boutique, lien, action]).toEqual(['Jeu 1', 'epic', '/claims/jeu-1/dp/AMZN1', '/claims/autre']);
    // L'image principale du jeu n'est pas relevée ; la pastille l'est : nom du FICHIER seulement, classes et data-*.
    expect(elements[0].slice(0, 2)).toEqual(['img', 'epic-games-logo.svg']);
    expect(elements[0][6]).toEqual(['.badge', 'data-boutique=x']);
    // Un aria-label qui pourrait nommer un compte est masqué en entier.
    expect(elements[1][3]).toBe('[masqué]');
    const tout = JSON.stringify(r);
    expect(tout).not.toContain('jeton=secret');
    expect(tout).not.toContain('71BlCQMmcSL');
    for (const champ of tout.match(/"[^"]*"/g) ?? []) expect(champ.length).toBeLessThanOrEqual(82);
    rienDuCompte(remis);
  });

  it('mode connexion : dit seulement « connecté », sans lire ni cliquer', async () => {
    const { remis, clics } = await lancer(page(CARTES_FR), { mode: 'connexion' });
    expect(remis).toEqual(['https://frogtend.invalid/luna-connecte#1']);
    expect(clics).toHaveLength(0);
  });

  it('ne fait rien hors de Luna', async () => {
    dom.reconfigure({ url: 'https://www.amazon.fr/ap/signin' });
    delete fenetre.__frogtendLunaLance;
    const remis: string[] = [];
    fenetre.__remettre = (u: string) => remis.push(u);
    new Function(SCRIPT.replace(/location\.replace\(/g, 'window.__remettre('))();
    expect(remis).toEqual([]);
  });
});
