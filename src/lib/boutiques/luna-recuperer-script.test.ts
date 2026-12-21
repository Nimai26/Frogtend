// Le script de la fenêtre cachée qui récupère UNE offre d'Amazon Prime sur sa fiche Luna
// (src-tauri/ressources/gratuits/luna-recuperer.js, lot LU2a), essayé sur des fiches SIMULÉES (forme d'après le relevé
// du 19/12 : « Disponible via … », « Envoyer dans votre bibliothèque Epic Games Store : <compte> », « Obtenir le
// jeu ») : un clic exactement quand il le faut (Amazon, Epic relié, en français et en anglais), zéro sinon (Epic pas
// relié, abonnement, achat, liaison de compte, deux boutons, mode contrôle) ; jamais le nom d'un compte dans une remise.
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from 'vitest';

const SCRIPT = readFileSync(resolve(process.cwd(), 'src-tauri/ressources/gratuits/luna-recuperer.js'), 'utf8');
const dom = (globalThis as unknown as { jsdom: { reconfigure(o: { url: string }): void } }).jsdom;
const fenetre = window as unknown as Record<string, unknown>;

const UUID = '0f1e2d3c-4b5a-6978-8a9b-0c1d2e3f4a5b';
/** Le nonce de la récupération, écrit par le cœur DANS la fermeture du script (relecture M1). */
const NONCE = '0123456789abcdef0123456789abcdef';

/** Le script tel que le cœur l'injecte : mode et nonce écrits à la place des marqueurs (le mode absent garde son
 * marqueur : le script retombe sur « contrôle »). Pour l'essai seulement, `configurable: true` (le document est le même
 * d'un essai à l'autre : la demande de clic doit pouvoir être retirée) ; le dernier essai garde le vrai script. */
function preparer(mode?: string, nonce = NONCE, vrai = false): string {
  let x = SCRIPT.replace(/location\.replace\(/g, 'window.__remettre(');
  if (!vrai) x = x.replace('configurable: false', 'configurable: true');
  if (mode !== undefined) x = x.replace("const MODE_INJECTE = '__FROGTEND_MODE__';", `const MODE_INJECTE = '${mode}';`);
  return x.replace("const NONCE = '__FROGTEND_NONCE__';", `const NONCE = '${nonce}';`);
}
const fiche = (nom: string) => `https://luna.amazon.fr/claims/${nom}/dp/amzn1.pg.item.${UUID}`;
/** Les noms des comptes affichés par la page : ils ne doivent JAMAIS sortir. */
const COMPTE_AMAZON = 'Sébastien Secret';
const COMPTE_EPIC = 'SebEpicSecret';

/** Une fiche : l'en-tête (compte Amazon), le fil d'Ariane, puis le bloc de l'offre. */
function page(bloc: string, o: { connecte?: boolean; entete?: string } = {}): string {
  const compte = o.connecte === false ? '<button>Se connecter</button>' : `<span data-a-target="user-dropdown-first-name-text">${COMPTE_AMAZON}</span>`;
  return `<header>${compte}${o.entete ?? ''}<input type="search" placeholder="Rechercher"></header>
  <main>
    <nav>luna › Récupérer des jeux › The Coma 2B</nav>
    <section class="description"><p>Un jeu d’horreur. ${'Texte de description. '.repeat(90)}</p></section>
    <div class="offre"><h1>The Coma 2B</h1><p>Disponible via 20 janv. 2027 (en 32 jours)</p>${bloc}</div>
  </main>`;
}

const BOUTON = (libelle = 'Obtenir le jeu') => `<button data-a-target="FGWPOffer" class="tw-button">${libelle}</button>`;
const EPIC_RELIE = `<p>Envoyer dans votre bibliothèque Epic Games Store : <strong>${COMPTE_EPIC}</strong></p>`;

/** Ce qu'une remise finale de lecture est. */
const lecture = (u: string) => /^https:\/\/frogtend\.invalid\/luna-action-(etat|controle|absent)#/.test(u);

/** Lance le script sur cette page et rend ses remises jusqu'à la première lecture (ou absence) ; puis `demander()`
 * fait la demande de clic du cœur et avance le temps jusqu'au relevé. */
async function lancer(html: string, o: { mode?: string; url?: string; apresClic?: () => void } = {}) {
  dom.reconfigure({ url: o.url ?? fiche('arcadia-fallen-aga') });
  document.body.innerHTML = html;
  for (const k of ['__frogtendLunaActionLance', '__frogtendLunaCliquer']) delete fenetre[k];
  // Les remises, sans le nonce de tête (`#<nonce>.x` → `#x`) ; chacune DOIT le porter.
  const remis: string[] = [];
  fenetre.__remettre = (u: string) => {
    expect(u).toContain(`#${NONCE}.`);
    remis.push(u.replace(`#${NONCE}.`, '#'));
  };
  const clics: string[] = [];
  const ecoute = (e: Event) => {
    clics.push((e.target as HTMLElement).outerHTML.slice(0, 80));
    o.apresClic?.();
  };
  document.addEventListener('click', ecoute, true);
  ecoutes.push(ecoute);
  vi.useFakeTimers({ toFake: ['setTimeout'] });
  new Function(preparer(o.mode))();
  for (let i = 0; i < 100 && !remis.some(lecture); i++) await vi.advanceTimersByTimeAsync(500);
  /** `null` : la demande sans aucun nonce. */
  const demander = async (n: string | null = NONCE) => {
    const f = fenetre.__frogtendLunaCliquer as ((n?: string) => void) | undefined;
    if (n === null) f?.();
    else f?.(n);
    for (let i = 0; i < 20 && !remis.some((u) => u.includes('/luna-action-releve#') || u.includes('/luna-action-absent#')); i++) await vi.advanceTimersByTimeAsync(500);
  };
  return { remis, clics, demander };
}

/** Décode du base64url (UTF-8). */
function decoder(b: string): unknown {
  const binaire = atob(b.replace(/-/g, '+').replace(/_/g, '/'));
  return JSON.parse(new TextDecoder().decode(Uint8Array.from(binaire, (c) => c.charCodeAt(0))));
}

/** Aucune remise ne contient un nom de compte (en clair ou décodée). */
function rienDuCompte(remis: string[]) {
  for (const u of remis) {
    const f = u.split('#')[1] ?? '';
    let lisible = '';
    try {
      lisible = JSON.stringify(decoder(f));
    } catch {
      lisible = '';
    }
    for (const t of [u, decodeURIComponent(u), lisible]) {
      expect(t).not.toContain('Sébastien');
      expect(t).not.toContain('Secret');
      expect(t).not.toContain('Coma');
    }
  }
}

/** Les écoutes de clic posées par `lancer` (retirées après chaque essai : le document est le même). */
const ecoutes: ((e: Event) => void)[] = [];

// jsdom ne calcule aucune mise en page (tailles nulles) : une taille non nulle, sauf sous `data-taille-nulle`.
const rectOriginal = Element.prototype.getBoundingClientRect;
beforeAll(() => {
  Element.prototype.getBoundingClientRect = function (this: Element) {
    const n = this.closest('[data-taille-nulle]') ? 0 : 1;
    // Sous `data-hors-ecran` : plus bas que la fenêtre (il faudrait défiler pour le voir).
    const y = this.closest('[data-hors-ecran]') ? 5000 : 0;
    return { width: 120 * n, height: 30 * n, top: y, left: 0, right: 120 * n, bottom: y + 30 * n, x: 0, y, toJSON: () => ({}) } as DOMRect;
  };
});
afterAll(() => {
  Element.prototype.getBoundingClientRect = rectOriginal;
});

afterEach(() => {
  vi.useRealTimers();
  document.body.innerHTML = '';
  for (const e of ecoutes.splice(0)) document.removeEventListener('click', e, true);
});

/** Le clic « réussi » d'une page simulée : le bouton devient « ✔ Récupéré ». */
function reussir() {
  const b = document.querySelector('[data-a-target="FGWPOffer"]');
  if (b) b.outerHTML = '<span><svg class="tw-svg__asset--notificationsuccess" aria-label="NotificationSuccess"></svg> Récupéré</span>';
}

describe('luna-recuperer.js — un clic quand il le faut', () => {
  it('offre Amazon (français) : lecture, UN clic sur demande, puis le relevé (nombres et repères seulement)', async () => {
    const { remis, clics, demander } = await lancer(page(BOUTON('Récupérer le jeu')), { mode: 'fiche', apresClic: () => setTimeout(reussir, 0) });
    expect(remis).toEqual(['https://frogtend.invalid/luna-action-etat#amazon-a_recuperer-0']);
    expect(clics).toHaveLength(0);
    await demander();
    expect(clics).toHaveLength(1);
    expect(clics[0]).toContain('FGWPOffer');
    expect(remis[1]).toBe('https://frogtend.invalid/luna-action-clique#1');
    const r = decoder(remis[2].split('/luna-action-releve#')[1]) as Record<string, unknown>;
    expect(Object.keys(r).sort()).toEqual(
      ['bouton_balise', 'bouton_classes', 'bouton_reperes', 'boutons', 'champs', 'champs_avant', 'cibles', 'dialogues', 'dialogues_avant', 'formulaires', 'iframes', 'reperes', 'succes'].sort(),
    );
    expect(r).toMatchObject({ cibles: 0, succes: true, bouton_balise: 'button', bouton_reperes: ['FGWPOffer'], dialogues: 0, champs_avant: 0, champs: 0 });
    expect(r.bouton_classes).toContain('tw-button');
    // Le champ de recherche de l'en-tête n'est jamais compté.
    rienDuCompte(remis);
  });

  it('offre Amazon (anglais) et Epic relié (français et anglais) : un clic chacune', async () => {
    const cas: [string, string, string][] = [
      [page(BOUTON('Claim game')), fiche('jeu-aga'), 'amazon-a_recuperer-0'],
      [page(EPIC_RELIE + BOUTON()), fiche('the-coma-2b-epic'), 'epic-a_recuperer-1'],
      [page(`<p>Send to your Epic Games Store library: <b>${COMPTE_EPIC}</b></p>` + BOUTON('Get game')), fiche('the-coma-2b-epic'), 'epic-a_recuperer-1'],
    ];
    for (const [html, url, attendu] of cas) {
      const { remis, clics, demander } = await lancer(html, { mode: 'fiche', url });
      expect(remis[0]).toBe(`https://frogtend.invalid/luna-action-etat#${attendu}`);
      await demander();
      expect(clics).toHaveLength(1);
      expect(remis).toContain('https://frogtend.invalid/luna-action-clique#1');
      rienDuCompte(remis);
    }
  });

  it('la demande de clic deux fois : un seul clic', async () => {
    const { clics, demander } = await lancer(page(BOUTON()), { mode: 'fiche' });
    await demander();
    await demander();
    expect(clics).toHaveLength(1);
  });

  it('Epic PAS relié : la lecture le dit, et zéro clic même si on le demande', async () => {
    const html = page(`<p>Associez votre compte Epic Games pour recevoir ce jeu.</p>${BOUTON()}`);
    const { remis, clics, demander } = await lancer(html, { mode: 'fiche', url: fiche('the-coma-2b-epic') });
    expect(remis[0]).toBe('https://frogtend.invalid/luna-action-etat#epic-a_recuperer-0');
    await demander();
    expect(clics).toHaveLength(0);
    expect(remis.at(-1)).toBe('https://frogtend.invalid/luna-action-absent#refus-conditions');
  });

  it('abonnement, achat, liaison de compte : seuls ou à côté d’« Obtenir le jeu », zéro clic', async () => {
    const pieges = [
      '<button>S’abonner à Prime</button>',
      '<button>Acheter 9,99 €</button>',
      '<button>Lier un compte</button>',
      '<a href="/x">Essayer Prime gratuitement</a>',
      '<button>Buy now $4.99</button>',
      '<button>Link account</button>',
      '<button>Start free trial</button>',
      // Relecture I4 : les racines, conjuguées.
      '<button>Abonnez-vous</button>',
      '<button>Achetez</button>',
      '<a href="/x">Essayez Prime gratuitement</a>',
      '<button>Rejoignez Prime</button>',
      '<button>Liez votre compte</button>',
      '<button>Associez votre compte</button>',
      '<button>Inscrivez-vous</button>',
      '<button>Commandez</button>',
      // Le mot interdit dans le nom accessible ou l'infobulle seulement.
      '<button aria-label="S’abonner à Prime">★</button>',
      '<a href="/x" title="Acheter maintenant">ⓘ</a>',
    ];
    for (const p of pieges) {
      // Seul : aucun bouton au libellé exact, donc rien à cliquer.
      const seul = await lancer(page(p), { mode: 'fiche' });
      await seul.demander();
      expect(seul.clics, p).toHaveLength(0);
      // À côté d'« Obtenir le jeu », dans le même bloc : le mot interdit refuse le clic.
      const cote = await lancer(page(`<div class="actions">${p}${BOUTON()}</div>`), { mode: 'fiche' });
      await cote.demander();
      expect(cote.clics, p).toHaveLength(0);
      expect(cote.remis.at(-1), p).toMatch(/^https:\/\/frogtend\.invalid\/luna-action-absent#refus-mot-interdit-r\d+-n\d$/);
    }
  });

  it('un prix nul n’empêche pas le clic (« 0,00 € ») ; un prix non nul, si', async () => {
    const gratuit = await lancer(page(`<p>Prix : 0,00 €</p>${BOUTON()}`), { mode: 'fiche' });
    await gratuit.demander();
    expect(gratuit.clics).toHaveLength(1);
    const payant = await lancer(page(`<p>Prix : 19,99 €</p>${BOUTON()}`), { mode: 'fiche' });
    await payant.demander();
    expect(payant.clics).toHaveLength(0);
    // Relecture M6 : la devise en lettres, avant ou après le montant.
    for (const prix of ['9,99 EUR', 'EUR 9,99', 'USD 4.99']) {
      const x = await lancer(page(`<p>Prix : ${prix}</p>${BOUTON()}`), { mode: 'fiche' });
      await x.demander();
      expect(x.clics, prix).toHaveLength(0);
    }
    const nul = await lancer(page(`<p>Prix : 0,00 EUR</p>${BOUTON()}`), { mode: 'fiche' });
    await nul.demander();
    expect(nul.clics).toHaveLength(1);
  });

  it('la demande de clic exige le nonce, et ne se remplace pas (relecture M1)', async () => {
    for (const faux of [null, '', 'f'.repeat(32), NONCE.toUpperCase()]) {
      const { clics, demander } = await lancer(page(BOUTON()), { mode: 'fiche' });
      await demander(faux);
      expect(clics, String(faux)).toHaveLength(0);
    }
    const { clics, demander } = await lancer(page(BOUTON()), { mode: 'fiche' });
    const d = Object.getOwnPropertyDescriptor(window, '__frogtendLunaCliquer')!;
    expect(d.writable).toBe(false);
    expect(d.enumerable).toBe(false);
    const avant = fenetre.__frogtendLunaCliquer;
    try {
      fenetre.__frogtendLunaCliquer = () => {};
    } catch {
      /* mode strict : l'affectation lève, c'est aussi un refus */
    }
    expect(fenetre.__frogtendLunaCliquer).toBe(avant);
    await demander();
    expect(clics).toHaveLength(1);
  });

  it('un script sans nonce valable ne fait rien', async () => {
    for (const n of ['', 'pas-un-nonce', '__FROGTEND_NONCE__']) {
      dom.reconfigure({ url: fiche('jeu-aga') });
      document.body.innerHTML = page(BOUTON());
      delete fenetre.__frogtendLunaActionLance;
      delete fenetre.__frogtendLunaCliquer;
      const remis: string[] = [];
      fenetre.__remettre = (u: string) => remis.push(u);
      vi.useFakeTimers({ toFake: ['setTimeout'] });
      new Function(preparer('fiche', n))();
      await vi.advanceTimersByTimeAsync(10000);
      expect(remis, n).toEqual([]);
      expect(fenetre.__frogtendLunaCliquer).toBeUndefined();
    }
  });

  it('un seul « Obtenir le jeu » dans l’en-tête ou un bandeau : jamais cliqué', async () => {
    const bandeau = await lancer(page(BOUTON()).replace('<div class="offre">', `<div role="banner">${BOUTON()}</div><div class="offre">`), { mode: 'fiche' });
    await bandeau.demander();
    expect(bandeau.clics).toHaveLength(0);
    const entete = await lancer(page('', { entete: BOUTON() }), { mode: 'fiche' });
    await entete.demander();
    expect(entete.clics).toHaveLength(0);
  });

  // La fiche réelle répète le bouton (relevé du 21/12 : deux boutons, zone, actifs, sans mot interdit, sur deux cartes,
  // aucun relié à une autre offre) : un clic, UN SEUL, quand chaque copie est sûre et porte le titre de l'offre.
  const BARRE = (o = '') => `<div class="barre"${o}><span>The Coma 2B</span>${BOUTON()}</div>`;

  it('le même bouton répété dans une barre au titre de l’offre : un seul clic, sur celui qui est à l’écran ; sur la même carte : refus', async () => {
    // Deux copies sur la MÊME carte : aucune n'a de carte propre qui porte le titre (relecture B1) : refus.
    const meme = await lancer(page(BOUTON() + BOUTON()), { mode: 'fiche' });
    await meme.demander();
    expect(meme.clics).toHaveLength(0);
    // La barre est hors de l'écran : c'est le bouton de la fiche qui est cliqué, pas elle.
    const barre = await lancer(page(BOUTON()).replace('</main>', BARRE(' data-hors-ecran') + '</main>'), { mode: 'fiche' });
    await barre.demander();
    expect(barre.clics).toHaveLength(1);
    expect(document.querySelector('.barre button')!.matches(':focus')).toBe(false);
    // Deux à l'écran : le premier de la page, une seule fois.
    const deux = await lancer(page(BOUTON()).replace('</main>', BARRE() + '</main>'), { mode: 'fiche' });
    await deux.demander();
    expect(deux.clics).toHaveLength(1);
  });

  it('le bouton cliqué est bien celui à l’écran quand la copie à l’écran est la barre', async () => {
    const cible: string[] = [];
    const r = await lancer(page('<div data-hors-ecran>' + BOUTON() + '</div>').replace('</main>', BARRE() + '</main>'), { mode: 'fiche' });
    const note = (e: Event) => cible.push((e.target as HTMLElement).closest('.barre') ? 'barre' : 'fiche');
    document.addEventListener('click', note, true);
    await r.demander();
    document.removeEventListener('click', note, true);
    expect(cible).toEqual(['barre']);
  });

  it('deux boutons dont un sur la carte d’une AUTRE offre : refus, zéro clic, drapeaux exacts', async () => {
    const autre = `<aside><div class="carte"><a href="/claims/autre-jeu-aga/dp/amzn1.pg.item.${UUID}">Autre jeu</a>${BOUTON()}</div></aside>`;
    const r = await lancer(page(BOUTON()).replace('</main>', autre + '</main>'), { mode: 'fiche' });
    await r.demander();
    expect(r.clics).toHaveLength(0);
    // Dix vérités : zone, hors en-tête, actif, sans mot interdit, même carte, AUTRE offre, à l'écran, titre, forme, classes.
    expect(r.remis.at(-1)).toBe('https://frogtend.invalid/luna-action-absent#refus-boutons-2-t1-c1111101111-c1111011011');
    // Jamais un texte de la page dans la remise.
    expect(r.remis.join(' ')).not.toMatch(/autre-jeu|Autre jeu|Coma|Sébastien|SebEpic/);
  });

  it('une copie au même titre mais reliée à une AUTRE offre (une suite, une édition) : refus, zéro clic', async () => {
    const suite = `<aside><div class="carte"><span>The Coma 2B</span><a href="/claims/the-coma-2b-deluxe-epic/dp/amzn1.pg.item.${UUID}">Voir</a>${BOUTON()}</div></aside>`;
    const r = await lancer(page(BOUTON()).replace('</main>', suite + '</main>'), { mode: 'fiche', url: fiche('the-coma-2b-aga') });
    await r.demander();
    expect(r.clics).toHaveLength(0);
    expect(r.remis.at(-1)).toMatch(/#refus-boutons-2-t1-c\d{10}-c11110111\d\d$/);
  });

  it('une copie sur une carte SANS le titre de l’offre (un carrousel sans lien) : refus, zéro clic', async () => {
    const r = await lancer(page(BOUTON()).replace('</main>', `<div class="carrousel"><img alt=""><span>Un autre jeu</span>${BOUTON()}</div></main>`), { mode: 'fiche' });
    await r.demander();
    expect(r.clics).toHaveLength(0);
    expect(r.remis.at(-1)).toBe('https://frogtend.invalid/luna-action-absent#refus-boutons-2-t1-c1111101111-c1111001011');
  });

  it('pas de titre d’offre sûr (aucun h1, ou deux) : deux boutons refusés ; un seul reste cliqué', async () => {
    for (const html of [page(BOUTON() + BOUTON()).replace(/<\/?h1>/g, ''), page(BOUTON() + BOUTON()).replace('<h1>', '<h1>Autre</h1><h1>')]) {
      const r = await lancer(html, { mode: 'fiche' });
      await r.demander();
      expect(r.clics).toHaveLength(0);
      expect(r.remis.at(-1)).toMatch(/#refus-boutons-2-t0-c\d{10}-c\d{10}$/);
    }
    const seul = await lancer(page(BOUTON()).replace(/<\/?h1>/g, ''), { mode: 'fiche' });
    await seul.demander();
    expect(seul.clics).toHaveLength(1);
  });

  it('le relevé réel du 21/12 : une copie hors écran, au titre exact, même repère mais autre style : un clic, sur celui à l’écran', async () => {
    const copie = `<div class="barre-collante" data-hors-ecran><span>The Coma 2B</span><button data-a-target="FGWPOffer" class="tw-button tw-button--small">Obtenir le jeu</button></div>`;
    const cible: string[] = [];
    const r = await lancer(page(BOUTON()).replace('</main>', copie + '</main>'), { mode: 'fiche' });
    const note = (e: Event) => cible.push((e.target as HTMLElement).closest('.barre-collante') ? 'barre' : 'fiche');
    document.addEventListener('click', note, true);
    await r.demander();
    document.removeEventListener('click', note, true);
    expect(r.clics).toHaveLength(1);
    expect(cible).toEqual(['fiche']);
  });

  it('copies de signatures différentes, ou plus de trois : refus, zéro clic', async () => {
    const autreForme = '<button data-a-target="AutreChose" class="tw-button">Obtenir le jeu</button>';
    const r = await lancer(page(BOUTON()).replace('</main>', `<div class="barre"><span>The Coma 2B</span>${autreForme}</div></main>`), { mode: 'fiche' });
    await r.demander();
    expect(r.clics).toHaveLength(0);
    expect(r.remis.at(-1)).toBe('https://frogtend.invalid/luna-action-absent#refus-boutons-2-t1-c1111101111-c1111001101');
    const quatre = await lancer(page(BOUTON().repeat(4)), { mode: 'fiche' });
    await quatre.demander();
    expect(quatre.clics).toHaveLength(0);
    expect(quatre.remis.at(-1)).toMatch(/#refus-boutons-4-t1(-c\d{10}){3}$/);
  });

  it('page courte, carrousel AVANT l’offre, sans lien : le titre d’un bloc commun ne compte pas (relecture B1)', async () => {
    // Pas de longue description : `carteDe` remonte jusqu'au bloc commun qui contient le h1.
    const html = `<header><span data-a-target="user-dropdown-first-name-text">${COMPTE_AMAZON}</span></header>
  <main><div class="tout"><div class="une"><img alt="">${BOUTON()}</div><div class="offre"><h1>The Coma 2B</h1>${BOUTON()}</div></div></main>`;
    const r = await lancer(html, { mode: 'fiche' });
    await r.demander();
    expect(r.clics).toHaveLength(0);
    expect(r.remis.at(-1)).toMatch(/#refus-boutons-2-t1-c\d{7}0\d\d-c\d{10}$/);
  });

  it('une carte au titre VOISIN (« The Coma 2B Deluxe ») sans lien : refus (relecture B2)', async () => {
    const r = await lancer(page(BOUTON()).replace('</main>', `<div class="carte"><span>The Coma 2B Deluxe</span>${BOUTON()}</div></main>`), { mode: 'fiche' });
    await r.demander();
    expect(r.clics).toHaveLength(0);
    expect(r.remis.at(-1)).toBe('https://frogtend.invalid/luna-action-absent#refus-boutons-2-t1-c1111101111-c1111001011');
  });

  it('une seule condition manque à la 2e copie (désactivée, près de « S’abonner », hors de la zone) : refus, zéro clic (relecture I1)', async () => {
    const cas: [string, string, RegExp][] = [
      ['inactive', page(BOUTON()).replace('</main>', `<div class="barre"><span>The Coma 2B</span><button data-a-target="FGWPOffer" class="tw-button" aria-disabled="true">Obtenir le jeu</button></div></main>`), /-c110\d{7}$/],
      ['abonner', page(BOUTON()).replace('</main>', `<div class="barre"><span>The Coma 2B</span><span>S’abonner à Prime</span>${BOUTON()}</div></main>`), /-c1110\d{6}$/],
      ['bandeau dans la zone', page(BOUTON()).replace('</main>', `<div role="navigation"><div class="barre"><span>The Coma 2B</span>${BOUTON()}</div></div></main>`), /-c10\d{8}$/],
      ['hors zone', page(BOUTON()) + `<div class="apres"><div class="barre"><span>The Coma 2B</span>${BOUTON()}</div></div>`, /-c01\d{8}$/],
    ];
    for (const [nom, html, fin] of cas) {
      const r = await lancer(html, { mode: 'fiche' });
      await r.demander();
      expect(r.clics, nom).toHaveLength(0);
      expect(r.remis.at(-1), nom).toMatch(/#refus-boutons-2-t1-c1111101111/);
      expect(r.remis.at(-1), nom).toMatch(fin);
    }
  });

  it('un second bouton dans l’en-tête, désactivé, à côté d’un prix : refus, zéro clic, drapeaux à 0', async () => {
    const r = await lancer(page(BOUTON(), { entete: `<div><span>9,99 €</span><button data-a-target="FGWPOffer" disabled>Obtenir le jeu</button></div>` }), { mode: 'fiche' });
    await r.demander();
    expect(r.clics).toHaveLength(0);
    // L'en-tête d'abord (hors zone, en-tête, inactif, prix ; « même carte » vaut toujours 1 pour le premier), puis le
    // bon bouton, sur une autre carte que lui.
    expect(r.remis.at(-1)).toBe('https://frogtend.invalid/luna-action-absent#refus-boutons-2-t1-c0000101011-c1111001110');
  });

  it('« Obtenir » ou « Get » seuls ne sont jamais des boutons cliquables', async () => {
    for (const l of ['Obtenir', 'Get', 'Récupérer', 'Obtenir le jeu maintenant']) {
      const { remis, clics, demander } = await lancer(page(BOUTON(l)), { mode: 'fiche' });
      expect(remis[0], l).toBe('https://frogtend.invalid/luna-action-etat#amazon-inconnu-0');
      await demander();
      expect(clics, l).toHaveLength(0);
    }
  });

  it('un bouton désactivé ou caché n’est jamais cliqué', async () => {
    for (const b of ['<button data-a-target="FGWPOffer" aria-disabled="true">Obtenir le jeu</button>', '<button data-a-target="FGWPOffer" disabled>Obtenir le jeu</button>']) {
      const { clics, demander } = await lancer(page(b), { mode: 'fiche' });
      await demander();
      expect(clics).toHaveLength(0);
    }
    // Caché, transparent, ou sans taille (relecture M6).
    for (const b of [`<div style="display:none">${BOUTON()}</div>`, `<div style="opacity: 0">${BOUTON()}</div>`, `<div data-taille-nulle>${BOUTON()}</div>`]) {
      const cache = await lancer(page(b), { mode: 'fiche' });
      await cache.demander();
      expect(cache.clics, b).toHaveLength(0);
    }
  });

  it('la ligne d’Epic sans « : » suivi du compte n’est pas un compte relié (relecture M7)', async () => {
    for (const ligne of ['<p>Envoyer dans votre bibliothèque Epic Games Store</p>', '<p>Envoyer dans votre bibliothèque Epic Games Store : </p>', '<p>Send to your Epic Games Store library</p>']) {
      const { remis, clics, demander } = await lancer(page(ligne + BOUTON()), { mode: 'fiche', url: fiche('the-coma-2b-epic') });
      expect(remis[0], ligne).toBe('https://frogtend.invalid/luna-action-etat#epic-a_recuperer-0');
      await demander();
      expect(clics, ligne).toHaveLength(0);
    }
  });

  it('mode contrôle (par défaut) : zéro clic possible ; « Récupéré » sans bouton = recupere', async () => {
    for (const mode of [undefined, 'controle', 'autre chose']) {
      const { remis, clics } = await lancer(page(EPIC_RELIE + BOUTON()), { mode, url: fiche('the-coma-2b-epic') });
      if (mode === undefined) expect(remis).toHaveLength(1);
      expect(remis[0]).toBe('https://frogtend.invalid/luna-action-controle#epic-a_recuperer-1');
      expect(fenetre.__frogtendLunaCliquer).toBeUndefined();
      document.querySelector('button')!.click();
      expect(clics).toHaveLength(1); // le clic du TEST lui-même, pas du script
      clics.length = 0;
      await vi.advanceTimersByTimeAsync(10000);
      expect(clics).toHaveLength(0);
    }
    const fait = await lancer(page('<span><svg class="tw-svg__asset--notificationsuccess"></svg> Récupéré</span>'), { mode: 'controle' });
    expect(fait.remis).toEqual(['https://frogtend.invalid/luna-action-controle#amazon-recupere-0']);
    // « Récupéré » ET encore un bouton « Obtenir le jeu » : jamais « recupere ».
    const douteux = await lancer(page(`<span>✔ Récupéré</span>${BOUTON()}`), { mode: 'controle' });
    expect(douteux.remis).toEqual(['https://frogtend.invalid/luna-action-controle#amazon-inconnu-0']);
  });

  it('contrôle : la marque répétée (fiche + barre au titre exact) = recupere ; une marque sans le titre = inconnu (relecture I2)', async () => {
    const MARQUE = '<span><svg class="tw-svg__asset--notificationsuccess"></svg> Récupéré</span>';
    const deux = await lancer(page(MARQUE).replace('</main>', `<div class="barre"><span>The Coma 2B</span>${MARQUE}</div></main>`), { mode: 'controle' });
    expect(deux.remis).toEqual(['https://frogtend.invalid/luna-action-controle#amazon-recupere-0']);
    const voisin = await lancer(page(MARQUE).replace('</main>', `<div class="barre"><span>The Coma 2B Deluxe</span>${MARQUE}</div></main>`), { mode: 'controle' });
    expect(voisin.remis).toEqual(['https://frogtend.invalid/luna-action-controle#amazon-inconnu-0']);
    // Une seule marque, mais pas de titre d'offre sûr : jamais un succès supposé.
    const sansTitre = await lancer(page(MARQUE).replace(/<\/?h1>/g, ''), { mode: 'controle' });
    expect(sansTitre.remis).toEqual(['https://frogtend.invalid/luna-action-controle#amazon-inconnu-0']);
  });

  it('page courte : une marque déjà là près du bouton arrête tout ; un clic qui ne fait rien apparaître n’est pas un succès (relecture R1)', async () => {
    const MARQUE = '<span><svg class="tw-svg__asset--notificationsuccess"></svg> Récupéré</span>';
    const court = (une: string) => `<header><span data-a-target="user-dropdown-first-name-text">${COMPTE_AMAZON}</span></header>
  <main><div class="tout"><div class="une">${une}</div><div class="offre"><h1>The Coma 2B</h1>${BOUTON()}</div></div></main>`;
    // Une marque d'une autre offre déjà là, dans le même bloc : la lecture dit « inconnu », aucun clic.
    const deja = await lancer(court(MARQUE), { mode: 'fiche' });
    await deja.demander();
    expect(deja.clics).toHaveLength(0);
    expect(deja.remis.at(-1)).toBe('https://frogtend.invalid/luna-action-absent#refus-conditions');
    // Le clic retire le bouton sans rien afficher (offre devenue indisponible) : pas de succès (le cœur l'exige).
    const retirer = () => setTimeout(() => document.querySelector('.offre button')!.remove(), 0);
    const r = await lancer(court(''), { mode: 'fiche', apresClic: retirer });
    await r.demander();
    expect(r.clics).toHaveLength(1);
    expect(decoder(r.remis.at(-1)!.split('/luna-action-releve#')[1])).toMatchObject({ succes: false, cibles: 0 });
  });

  it('page courte : le clic qui fait apparaître « Récupéré » à la place du bouton est un succès', async () => {
    const court = `<header><span data-a-target="user-dropdown-first-name-text">${COMPTE_AMAZON}</span></header>
  <main><div class="tout"><div class="une"></div><div class="offre"><h1>The Coma 2B</h1>${BOUTON()}</div></div></main>`;
    const ok = await lancer(court, { mode: 'fiche', apresClic: () => setTimeout(reussir, 0) });
    await ok.demander();
    expect(decoder(ok.remis.at(-1)!.split('/luna-action-releve#')[1])).toMatchObject({ succes: true, cibles: 0 });
  });

  it('« Récupéré » ailleurs que dans le bloc de l’offre ne prouve rien (relecture I3)', async () => {
    // Un autre jeu « Récupéré » hors du bloc, l'offre encore à récupérer : à récupérer (jamais « recupere »).
    const autre = `<aside class="suggestions"><div><span>✔ Récupéré</span> Un autre jeu</div></aside>`;
    const a = await lancer(page(BOUTON()).replace('</main>', `${autre}</main>`), { mode: 'controle' });
    expect(a.remis).toEqual(['https://frogtend.invalid/luna-action-controle#amazon-a_recuperer-0']);
    // Deux marques « Récupéré » et plus de bouton : on ne sait pas laquelle est la bonne.
    const deux = await lancer(page('<span>✔ Récupéré</span>').replace('</main>', `${autre}</main>`), { mode: 'controle' });
    expect(deux.remis).toEqual(['https://frogtend.invalid/luna-action-controle#amazon-inconnu-0']);
    // Après le clic, « Récupéré » apparu HORS du bloc du bouton : le relevé ne voit pas de succès.
    const ailleurs = () => setTimeout(() => document.querySelector('main')!.insertAdjacentHTML('beforeend', autre), 0);
    const r = await lancer(page(BOUTON()), { mode: 'fiche', apresClic: ailleurs });
    await r.demander();
    expect(r.clics).toHaveLength(1);
    expect(decoder(r.remis.at(-1)!.split('/luna-action-releve#')[1])).toMatchObject({ succes: false, cibles: 1 });
  });

  it('le contrôle exige deux lectures identiques à une seconde d’écart', async () => {
    // La page alterne chaque seconde entre « Récupéré » et « Obtenir le jeu » : deux lectures à une seconde d'écart ne
    // sont jamais identiques, donc « inconnu » au bout des essais — jamais un succès sur une seule lecture.
    const html = page('<span id="m">✔ Récupéré</span>');
    dom.reconfigure({ url: fiche('jeu-aga') });
    document.body.innerHTML = html;
    delete fenetre.__frogtendLunaActionLance;
    const remis: string[] = [];
    fenetre.__remettre = (u: string) => remis.push(u.replace(`#${NONCE}.`, '#'));
    vi.useFakeTimers({ toFake: ['setTimeout', 'setInterval'] });
    let visible = true;
    const bascule = setInterval(() => {
      visible = !visible;
      const m = document.getElementById('m');
      if (m) m.outerHTML = visible ? '<span id="m">✔ Récupéré</span>' : `<span id="m">${BOUTON().replace('button', 'span')}</span>`;
      if (!visible) document.getElementById('m')!.innerHTML = BOUTON();
    }, 1000);
    new Function(preparer('controle'))();
    for (let i = 0; i < 60 && !remis.length; i++) await vi.advanceTimersByTimeAsync(500);
    clearInterval(bascule);
    expect(remis).toEqual(['https://frogtend.invalid/luna-action-controle#amazon-inconnu-0']);
  });

  it('après le clic, une boîte avec un champ : le relevé les compte (le cœur s’arrêtera là)', async () => {
    const boite = () => setTimeout(() => document.querySelector('main')!.insertAdjacentHTML('beforeend', '<div role="dialog"><input type="email"><button>Continuer</button></div>'), 0);
    const { remis, demander } = await lancer(page(BOUTON()), { mode: 'fiche', apresClic: boite });
    await demander();
    const r = decoder(remis.at(-1)!.split('/luna-action-releve#')[1]) as Record<string, unknown>;
    expect(r).toMatchObject({ dialogues_avant: 0, dialogues: 1, champs_avant: 0, champs: 1, cibles: 1, succes: false });
  });

  it('mode relevé (la page a changé après le clic) : le relevé seul, jamais de clic', async () => {
    const { remis, clics } = await lancer(page(BOUTON()), { mode: 'releve' });
    await vi.advanceTimersByTimeAsync(5000);
    expect(clics).toHaveLength(0);
    expect(remis).toHaveLength(1);
    expect(remis[0].startsWith('https://frogtend.invalid/luna-action-releve#')).toBe(true);
    expect(fenetre.__frogtendLunaCliquer).toBeUndefined();
    // Une page changée ne prouve jamais rien, même avec UNE marque « Récupéré » (relecture du 21/12).
    const marque = await lancer(page('<span><svg class="tw-svg__asset--notificationsuccess"></svg> Récupéré</span>'), { mode: 'releve' });
    await vi.advanceTimersByTimeAsync(5000);
    expect(decoder(marque.remis.at(-1)!.split('/luna-action-releve#')[1])).toMatchObject({ succes: false });
  });

  it('pas connecté : « deconnecte » ; une offre terminée : « expiree » ; une fiche GOG : « gog »', async () => {
    const deco = await lancer(page(BOUTON(), { connecte: false }), { mode: 'fiche' });
    expect(deco.remis).toEqual(['https://frogtend.invalid/luna-action-absent#deconnecte']);
    const fin = await lancer(page('<p>Cette offre a expiré : elle n’est plus disponible.</p>'), { mode: 'fiche' });
    expect(fin.remis).toEqual(['https://frogtend.invalid/luna-action-etat#amazon-expiree-0']);
    const gog = await lancer(page(`<p>Votre code GOG.com sera affiché.</p>${BOUTON()}`), { mode: 'fiche', url: fiche('jeu-gog') });
    expect(gog.remis[0]).toBe('https://frogtend.invalid/luna-action-etat#gog-a_recuperer-0');
    await gog.demander();
    expect(gog.clics).toHaveLength(0);
    // Sans boutique nommée et sans « -aga » : inconnue, aucun clic.
    const sans = await lancer(page(BOUTON()), { mode: 'fiche', url: fiche('mystere') });
    expect(sans.remis[0]).toBe('https://frogtend.invalid/luna-action-etat#inconnue-a_recuperer-0');
    await sans.demander();
    expect(sans.clics).toHaveLength(0);
  });

  it('ne fait rien hors d’une fiche de Luna', async () => {
    for (const url of ['https://luna.amazon.fr/claims/home', 'https://www.amazon.fr/gp/buy/spc', 'https://luna.amazon.fr.evil.example' + new URL(fiche('jeu-aga')).pathname]) {
      dom.reconfigure({ url });
      document.body.innerHTML = page(BOUTON());
      delete fenetre.__frogtendLunaActionLance;
      delete fenetre.__frogtendLunaCliquer;
      const remis: string[] = [];
      fenetre.__remettre = (u: string) => remis.push(u);
      new Function(preparer('fiche'))();
      expect(remis, url).toEqual([]);
      expect(fenetre.__frogtendLunaCliquer).toBeUndefined();
    }
  });

  // DERNIER essai : le vrai script (`configurable: false`), qui ne peut plus être retiré de la fenêtre de l'essai.
  it('le vrai script pose la demande de clic non reconfigurable', async () => {
    dom.reconfigure({ url: fiche('jeu-aga') });
    document.body.innerHTML = page(BOUTON());
    delete fenetre.__frogtendLunaActionLance;
    delete fenetre.__frogtendLunaCliquer;
    fenetre.__remettre = () => {};
    vi.useFakeTimers({ toFake: ['setTimeout'] });
    new Function(preparer('fiche', NONCE, true))();
    await vi.advanceTimersByTimeAsync(3000);
    const d = Object.getOwnPropertyDescriptor(window, '__frogtendLunaCliquer')!;
    expect(typeof d.value).toBe('function');
    expect([d.writable, d.configurable, d.enumerable]).toEqual([false, false, false]);
  });
});
