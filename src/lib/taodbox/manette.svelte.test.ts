// La manette pilote la page ; un lecteur (le livret) peut PRENDRE LA MAIN, sans jamais passer devant une fenêtre maison.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { Commande } from './navigation';
import { appliquer, appliquerManette, appuiY, arreterManette, conteneurDefilant, defiler, demarrerManette, elementChoisi, elementHorsDeVue, parcourir, prendreLaMain, preneurGaucheDroite, taodbox } from './manette.svelte';
import { auCanape, seulementAuBureau } from './canape';
import { pile } from '$lib/dialogues/fenetres.svelte';

afterEach(() => {
  document.body.innerHTML = '';
});

describe('prendre la main', () => {
  it('le lecteur reçoit les commandes, puis les rend en se fermant', () => {
    document.body.innerHTML = '<button id="a">A</button>';
    let clics = 0;
    document.getElementById('a')!.addEventListener('click', () => clics++);
    document.getElementById('a')!.focus();
    const recues: Commande[] = [];
    const rendre = prendreLaMain((c) => {
      recues.push(c);
      return true;
    });
    appliquer('droite');
    appliquer('valider');
    expect(recues).toEqual(['droite', 'valider']);
    expect(clics).toBe(0);
    rendre();
    appliquer('valider');
    expect(recues).toHaveLength(2);
    expect(clics).toBe(1);
  });

  it('une fenêtre maison ouverte par-dessus garde la main', () => {
    document.body.innerHTML = '<div role="dialog"><button id="ok">OK</button></div>';
    let clics = 0;
    document.getElementById('ok')!.addEventListener('click', () => clics++);
    document.getElementById('ok')!.focus();
    const recues: Commande[] = [];
    const rendre = prendreLaMain((c) => (recues.push(c), true));
    appliquer('valider');
    expect(recues).toEqual([]);
    expect(clics).toBe(1);
    rendre();
  });

  it('un preneur qui ne se sert pas d’une commande la laisse à la navigation', () => {
    document.body.innerHTML = '<button id="b">B</button>';
    let clics = 0;
    document.getElementById('b')!.addEventListener('click', () => clics++);
    document.getElementById('b')!.focus();
    const rendre = prendreLaMain(() => false);
    appliquer('valider');
    expect(clics).toBe(1);
    rendre();
  });
});

describe('Y : gérer le jeu', () => {
  it('envoie la touche Menu à la carte choisie', () => {
    document.body.innerHTML = '<button id="carte">Jeu</button>';
    const touches: string[] = [];
    const carte = document.getElementById('carte')!;
    carte.addEventListener('keydown', (e) => touches.push(e.key));
    carte.focus();
    expect(appuiY()).toBe(true);
    expect(touches).toEqual(['ContextMenu']);
  });

  it('rien par-dessus une fenêtre maison ni quand un lecteur a pris la main', () => {
    document.body.innerHTML = '<button id="carte">Jeu</button>';
    const touches: string[] = [];
    document.getElementById('carte')!.addEventListener('keydown', (e) => touches.push(e.key));
    document.getElementById('carte')!.focus();
    const recues: Commande[] = [];
    const rendre = prendreLaMain((c) => (recues.push(c), true));
    expect(appuiY()).toBe(false);
    rendre();
    document.body.insertAdjacentHTML('beforeend', '<div role="dialog"><button>OK</button></div>');
    expect(appuiY()).toBe(false);
    // Le lecteur n'a rien reçu : il ne se ferme pas.
    expect(recues).toEqual([]);
    expect(touches).toEqual([]);
  });
});

describe('mode canapé', () => {
  afterEach(() => document.documentElement.removeAttribute('data-taodbox'));

  it('au bureau, rien n’est renvoyé à l’écran du PC', async () => {
    expect(auCanape()).toBe(false);
    expect(await seulementAuBureau('Choisir un fichier')).toBe(false);
    expect(pile.dialogues).toHaveLength(0);
  });

  it('la manette du menu en jeu n’est pas « au canapé » : seul l’attribut de la vraie Taodbox compte', () => {
    taodbox.actif = true;
    expect(auCanape()).toBe(false);
    taodbox.actif = false;
  });

  it('au canapé : une fenêtre l’explique, et l’appelant s’arrête', async () => {
    document.documentElement.setAttribute('data-taodbox', '');
    expect(auCanape()).toBe(true);
    const r = seulementAuBureau('Choisir le dossier des outils');
    expect(pile.dialogues).toHaveLength(1);
    const d = pile.dialogues[0];
    expect(d.sorte).toBe('informer');
    expect(d.message).toContain('Choisir le dossier des outils');
    if (d.sorte === 'informer') d.fermer();
    expect(await r).toBe(true);
  });
});

describe('la même manette par deux voies (Steam ouvert : croix → flèches, A → Entrée)', () => {
  afterEach(() => {
    arreterManette();
    vi.useRealTimers();
  });

  /** Trois boutons l'un sous l'autre (jsdom ne calcule pas la géométrie : on la donne). */
  function trois(): HTMLButtonElement[] {
    document.body.innerHTML = '<button id="b1">1</button><button id="b2">2</button><button id="b3">3</button>';
    const l = [...document.querySelectorAll('button')];
    l.forEach((b) => (b.scrollIntoView = () => {}));
    l.forEach((b, i) => (b.getBoundingClientRect =() => ({ left: 0, top: i * 50, width: 100, height: 40, right: 100, bottom: i * 50 + 40, x: 0, y: i * 50, toJSON() {} }) as DOMRect));
    l[0].focus();
    return l;
  }
  const touche = (type: 'keydown' | 'keyup', key: string, code = key) =>
    document.activeElement!.dispatchEvent(new KeyboardEvent(type, { key, code, bubbles: true, cancelable: true }));

  it('la croix par la manette PUIS par une flèche fabriquée : un seul pas ; dans l’autre ordre aussi', () => {
    vi.useFakeTimers();
    const l = trois();
    demarrerManette({ manette: false });
    appliquerManette('bas');
    touche('keydown', 'ArrowDown');
    expect(document.activeElement).toBe(l[1]);
    vi.advanceTimersByTime(400);
    touche('keydown', 'ArrowDown');
    appliquerManette('bas');
    expect(document.activeElement).toBe(l[2]);
  });

  it('A puis Entrée : un seul clic (le clic natif d’Entrée est empêché) ; une vraie flèche seule passe', () => {
    vi.useFakeTimers();
    const l = trois();
    let clics = 0;
    l[0].addEventListener('click', () => clics++);
    demarrerManette({ manette: false });
    appliquerManette('valider');
    const entree = new KeyboardEvent('keydown', { key: 'Enter', code: 'Enter', bubbles: true, cancelable: true });
    l[0].dispatchEvent(entree);
    expect(clics).toBe(1);
    expect(entree.defaultPrevented).toBe(true);
    touche('keyup', 'Enter');
    vi.advanceTimersByTime(400);
    touche('keydown', 'ArrowDown');
    expect(document.activeElement).toBe(l[1]);
  });

  it('LB / RB : rien hors d’un lecteur ; dans un lecteur, d’un bouton à l’autre en boucle, sans le fermer', () => {
    const l = trois();
    let echap = 0;
    window.addEventListener('keydown', (e) => e.key === 'Escape' && echap++);
    appliquer('suivant');
    appliquer('precedent');
    expect(document.activeElement).toBe(l[0]);
    expect(echap).toBe(0);
    const recues: string[] = [];
    const rendre = prendreLaMain((c) => {
      recues.push(c);
      if (c === 'suivant' || c === 'precedent') parcourir(document.body, c === 'suivant' ? 1 : -1);
      else return false;
      return true;
    });
    appliquer('suivant');
    appliquer('suivant');
    expect(document.activeElement).toBe(l[2]);
    appliquer('suivant');
    expect(document.activeElement, 'en boucle').toBe(l[0]);
    appliquer('precedent');
    expect(document.activeElement).toBe(l[2]);
    expect(recues).toEqual(['suivant', 'suivant', 'suivant', 'precedent']);
    rendre();
  });

  it('B tenu (Échap répété par Steam) : un seul retour ; une flèche tenue garde sa répétition', () => {
    trois();
    demarrerManette({ manette: false });
    let echap = 0;
    window.addEventListener('keydown', (e) => e.key === 'Escape' && echap++);
    const t = (key: string, repeat: boolean) => document.activeElement!.dispatchEvent(new KeyboardEvent('keydown', { key, code: key, repeat, bubbles: true, cancelable: true }));
    t('Escape', false);
    t('Escape', true);
    t('Escape', true);
    expect(echap).toBe(1);
    t('ArrowDown', false);
    t('ArrowDown', true);
    expect((document.activeElement as HTMLElement).id).toBe('b3');
  });

  it('deux appuis rapides restent deux pas ; l’Échap fabriqué par B n’est jamais écarté', () => {
    vi.useFakeTimers();
    const l = trois();
    demarrerManette({ manette: false });
    appliquerManette('bas');
    touche('keydown', 'ArrowDown');
    vi.advanceTimersByTime(120);
    appliquerManette('bas');
    touche('keydown', 'ArrowDown');
    expect(document.activeElement).toBe(l[2]);
    let echap = 0;
    window.addEventListener('keydown', (e) => e.key === 'Escape' && echap++);
    vi.advanceTimersByTime(400);
    appliquerManette('retour');
    expect(echap).toBe(1);
  });
});

describe('le focus perdu (un clic sur la page, le retour d’une autre fenêtre ; essai de Seb, 29/10)', () => {
  afterEach(() => arreterManette());

  function trois(): HTMLButtonElement[] {
    document.body.innerHTML = '<button id="b1">1</button><button id="b2">2</button><button id="b3">3</button>';
    const l = [...document.querySelectorAll('button')];
    l.forEach((b) => (b.scrollIntoView = () => {}));
    l.forEach((b, i) => (b.getBoundingClientRect = () => ({ left: 0, top: i * 50, width: 100, height: 40, right: 100, bottom: i * 50 + 40, x: 0, y: i * 50, toJSON() {} }) as DOMRect));
    return l;
  }

  it('la croix repart de l’élément choisi, jamais du haut de la page ; puis avance normalement', () => {
    const l = trois();
    demarrerManette({ manette: false });
    appliquer('bas');
    appliquer('bas');
    expect(document.activeElement).toBe(l[1]);
    (document.activeElement as HTMLElement).blur(); // un clic sur le fond : le focus va à la page
    expect(document.activeElement).toBe(document.body);
    appliquer('bas');
    expect(document.activeElement).toBe(l[1]); // rendu à l'élément choisi
    expect(l[1].hasAttribute('data-choisi')).toBe(true);
    appliquer('bas');
    expect(document.activeElement).toBe(l[2]);
  });

  it('A sur un focus perdu valide l’élément choisi', () => {
    const l = trois();
    let clics = 0;
    l[2].addEventListener('click', () => clics++);
    demarrerManette({ manette: false });
    appliquer('bas');
    appliquer('bas');
    appliquer('bas');
    (document.activeElement as HTMLElement).blur();
    appliquer('valider');
    expect(clics).toBe(1);
  });
});

describe('le menu en jeu en boucle (✅ Seb 30/10)', () => {
  afterEach(() => arreterManette());

  function trois(): HTMLButtonElement[] {
    document.body.innerHTML = '<button>1</button><button>2</button><button>3</button>';
    const l = [...document.querySelectorAll('button')];
    l.forEach((b) => (b.scrollIntoView = () => {}));
    l.forEach((b, i) => (b.getBoundingClientRect = () => ({ left: 0, top: i * 50, width: 100, height: 40, right: 100, bottom: i * 50 + 40, x: 0, y: i * 50, toJSON() {} }) as DOMRect));
    l[0].focus();
    return l;
  }

  it('en haut, « haut » va au dernier ; en bas, « bas » au premier', () => {
    const l = trois();
    demarrerManette({ manette: false, boucle: true });
    appliquer('haut');
    expect(document.activeElement).toBe(l[2]);
    appliquer('bas');
    expect(document.activeElement).toBe(l[0]);
  });

  it('ailleurs (Taodbox, bureau) : pas de boucle', () => {
    const l = trois();
    demarrerManette({ manette: false });
    appliquer('haut');
    expect(document.activeElement).toBe(l[0]);
  });
});

describe('le stick droit fait défiler (✅ Seb 12/12)', () => {
  afterEach(() => arreterManette());

  type Geo = { top: number; height: number; left?: number; width?: number };
  /** jsdom ne calcule ni la géométrie ni le débordement : on les donne. */
  function geo(e: Element, g: Geo) {
    const left = g.left ?? 0;
    const width = g.width ?? 100;
    (e as HTMLElement).getBoundingClientRect = () =>
      ({ left, top: g.top, width, height: g.height, right: left + width, bottom: g.top + g.height, x: left, y: g.top, toJSON() {} }) as DOMRect;
  }
  function deborde(e: Element, contenu: number, hauteur: number) {
    Object.defineProperty(e, 'scrollHeight', { configurable: true, value: contenu });
    Object.defineProperty(e, 'clientHeight', { configurable: true, value: hauteur });
  }

  /** Une page (main) qui défile, avec une zone de six boutons qui défile elle aussi (300 px pour 600 px de contenu). */
  function page() {
    document.body.innerHTML =
      '<main id="m" style="overflow-y: auto"><div id="z" style="overflow-y: auto">' +
      [0, 1, 2, 3, 4, 5].map((i) => `<button id="b${i}">${i}</button>`).join('') +
      '</div><button id="loin">loin</button></main>';
    const m = document.getElementById('m')!;
    const z = document.getElementById('z')!;
    deborde(m, 2000, 700);
    deborde(z, 600, 300);
    geo(m, { top: 0, height: 700, width: 800 });
    geo(z, { top: 100, height: 300, width: 400 });
    const l = [...z.querySelectorAll('button')];
    l.forEach((b) => (b.scrollIntoView = () => {}));
    // Avant tout défilement : chaque bouton à sa place (100 px de haut chacun, à partir du haut de la zone).
    l.forEach((b, i) => geo(b, { top: 100 + i * 100, height: 90 }));
    return { m, z, l };
  }
  /** La zone a défilé de `dy` pixels : les boutons remontent d'autant. */
  function defilee(l: HTMLElement[], dy: number) {
    l.forEach((b, i) => geo(b, { top: 100 + i * 100 - dy, height: 90 }));
  }

  it('conteneurDefilant : le premier ancêtre qui déborde vraiment ; sinon le contenu de la page', () => {
    const { m, z, l } = page();
    expect(conteneurDefilant(l[2], document)).toBe(z);
    expect(conteneurDefilant(document.getElementById('loin'), document), 'hors de la zone : la page').toBe(m);
    expect(conteneurDefilant(null, document), 'sans sélection : la page').toBe(m);
    deborde(z, 300, 300);
    expect(conteneurDefilant(l[2], document), 'une zone qui ne déborde pas ne défile pas').toBe(m);
    z.style.overflowY = 'hidden';
    deborde(z, 600, 300);
    expect(conteneurDefilant(l[2], document), 'overflow hidden : pas un conteneur').toBe(m);
  });

  it('défiler ne touche ni au focus ni à la marque ; la zone autour de la sélection descend, puis remonte', () => {
    const { m, z, l } = page();
    l[1].focus();
    l[1].setAttribute('data-choisi', '');
    defiler(1, 16); // 1,2 × 300 px × 16 ms = 5,76 px
    expect(z.scrollTop).toBe(5);
    defiler(1, 16);
    expect(z.scrollTop, 'les fractions de pixel sont gardées').toBe(11);
    expect(m.scrollTop, 'la page ne bouge pas').toBe(0);
    defiler(-1, 50);
    expect(z.scrollTop, 'vers le haut (jsdom ne borne pas à 0)').toBe(-6);
    expect(document.activeElement).toBe(l[1]);
    expect(document.querySelectorAll('[data-choisi]')).toHaveLength(1);
    expect(l[1].hasAttribute('data-choisi')).toBe(true);
    defiler(0, 16); // relâché
  });

  it('une fenêtre maison ouverte : c’est elle qui défile, jamais la page derrière', () => {
    const { m, l } = page();
    l[0].focus(); // le focus resté derrière le voile ne compte pas
    document.body.insertAdjacentHTML('beforeend', '<div role="dialog" id="d" style="overflow-y: auto"><p>texte</p><button id="ok">OK</button></div>');
    const d = document.getElementById('d')!;
    deborde(d, 900, 400);
    defiler(1, 50); // 1,2 × 400 × 0,05 = 24 px
    expect(d.scrollTop).toBe(24);
    expect(m.scrollTop).toBe(0);
    expect(document.activeElement).toBe(l[0]);
    defiler(0, 0);
  });

  it('un lecteur avec l’option defiler reçoit le stick en premier (sa zone) ; avec defiler: () => null, rien ne défile', () => {
    const { m, z, l } = page();
    l[0].focus();
    const livret = document.createElement('div');
    deborde(livret, 3000, 500);
    document.body.append(livret);
    let rendre = prendreLaMain(() => true, { defiler: () => livret });
    defiler(1, 50); // 30 px
    expect(livret.scrollTop).toBe(30);
    expect(z.scrollTop + m.scrollTop).toBe(0);
    rendre();
    defiler(0, 0);
    rendre = prendreLaMain(() => true, { defiler: () => null });
    defiler(1, 50);
    expect(z.scrollTop + m.scrollTop + livret.scrollTop).toBe(30);
    rendre();
    defiler(0, 0);
  });

  it('un preneur de LB / RB seul (sans option defiler) laisse défiler la page', () => {
    const { z, l } = page();
    l[0].focus();
    const rendre = prendreLaMain((c) => c === 'precedent' || c === 'suivant');
    defiler(1, 50); // 1,2 × 300 × 0,05 = 18 px
    expect(z.scrollTop).toBe(18);
    rendre();
    defiler(0, 0);
  });

  it('animations réduites par le réglage de Frogtend : des sauts de 40 % de la hauteur, pas un glissé', () => {
    const { z, l } = page();
    l[0].focus();
    document.documentElement.dataset.animations = 'reduites';
    try {
      defiler(0.1, 16);
      expect(z.scrollTop, 'un saut tout de suite, même poussé doucement').toBe(120);
      defiler(0.1, 16);
      expect(z.scrollTop, 'la répétition attend 380 ms').toBe(120);
      defiler(0, 0);
      defiler(-0.5, 16);
      expect(z.scrollTop, 'relâché puis vers le haut : un saut vers le haut').toBe(0);
    } finally {
      delete document.documentElement.dataset.animations;
      defiler(0, 0);
    }
  });

  it('le conteneur est retenu tant que le stick reste poussé et que la sélection ne change pas', () => {
    const { m, z, l } = page();
    l[0].focus();
    defiler(1, 50);
    expect(z.scrollTop).toBe(18);
    deborde(z, 300, 300); // la zone ne déborde plus (contenu retiré) : pas recherché pendant le coup de stick
    defiler(1, 50);
    expect(z.scrollTop).toBe(36);
    defiler(0, 0); // relâché : la prochaine fois, on cherche de nouveau
    defiler(1, 50); // 1,2 × 700 × 0,05 = 42 px
    expect(m.scrollTop).toBe(42);
    defiler(0, 0);
  });

  it('la croix après un défilement du stick repart de ce qu’on voit, jamais de la sélection sortie de la vue', () => {
    const { l } = page();
    l[0].focus();
    defiler(1, 50); // le stick a fait défiler la zone de la sélection
    defiler(0, 0);
    // La zone a défilé de 250 px : on voit les boutons 2 (en partie), 3 et 4 (en partie) ; 0 est sorti par le haut.
    defilee(l, 250);
    appliquer('bas');
    expect(document.activeElement, '« bas » : le premier visible en haut').toBe(l[2]);
    // Le stick remonte la zone : la sélection (2) sort par le bas ; on voit 0 et 1 (en partie).
    defiler(-1, 50);
    defiler(0, 0);
    defilee(l, -150);
    appliquer('haut');
    expect(document.activeElement, '« haut » : le dernier visible en bas').toBe(l[1]);
  });

  it('sans défilement du stick (la molette, un lecteur fixe…) : la croix et A gardent leur comportement d’avant', () => {
    const { l } = page();
    let clics = 0;
    l[0].addEventListener('click', () => clics++);
    l[0].focus();
    defilee(l, 250); // la molette a fait sortir la sélection : le stick n'y est pour rien
    appliquer('valider');
    expect(clics, 'A clique, comme avant').toBe(1);
    appliquer('bas');
    expect(document.activeElement, 'la croix part de la sélection, comme avant').toBe(l[1]);
  });

  it('rangée de jaquettes : à égalité de hauteur, la croix repart de la plus proche sur le côté', () => {
    document.body.innerHTML =
      '<div id="g" style="overflow-y: auto">' + [0, 1, 2, 3, 4, 5].map((i) => `<button id="j${i}">${i}</button>`).join('') + '</div>';
    const g = document.getElementById('g')!;
    deborde(g, 1200, 400);
    geo(g, { top: 0, height: 400, width: 600 });
    const l = [...g.querySelectorAll('button')];
    l.forEach((b) => (b.scrollIntoView = () => {}));
    // Deux rangées de trois ; la sélection (j2, à droite de la 1re rangée) est sortie par le haut.
    const place = (dy: number) => l.forEach((b, i) => geo(b, { top: Math.floor(i / 3) * 200 - dy, height: 150, left: (i % 3) * 200, width: 150 }));
    place(0);
    l[2].focus();
    defiler(1, 50);
    defiler(0, 0);
    place(200);
    appliquer('bas');
    expect(document.activeElement, 'la jaquette sous la sélection, pas celle de gauche').toBe(l[5]);
  });

  it('A sur une sélection entièrement hors de vue la ramène sous les yeux, sans cliquer ; un second A clique', () => {
    const { l } = page();
    let clics = 0;
    let ramene = 0;
    l[0].addEventListener('click', () => clics++);
    l[0].scrollIntoView = () => {
      ramene++;
      defilee(l, 0);
    };
    l[0].focus();
    defiler(1, 50);
    defiler(0, 0);
    defilee(l, 250);
    appliquer('valider');
    expect(clics).toBe(0);
    expect(ramene).toBe(1);
    expect(document.activeElement).toBe(l[0]);
    appliquer('valider');
    expect(clics).toBe(1);
  });

  it('A sur un bouton à cheval sur le bord (encore en partie visible) clique du premier coup', () => {
    const { l } = page();
    let clics = 0;
    l[1].addEventListener('click', () => clics++);
    l[1].focus();
    defiler(1, 50);
    defiler(0, 0);
    // Le bouton 1 (200-290 avant) est remonté de 150 : 50-140, à cheval sur le haut de la zone (100).
    defilee(l, 150);
    appliquer('valider');
    expect(clics).toBe(1);
  });
});

describe('la manette lue par Frogtend (Taodbox) : le stick droit', () => {
  let images: FrameRequestCallback[] = [];
  let maintenant = 0;
  let focus = true;
  let pads: Partial<Gamepad>[] = [];

  beforeEach(() => {
    images = [];
    maintenant = 1000;
    focus = true;
    vi.stubGlobal('requestAnimationFrame', (f: FrameRequestCallback) => (images.push(f), images.length));
    vi.stubGlobal('cancelAnimationFrame', () => {});
    vi.spyOn(performance, 'now').mockImplementation(() => maintenant);
    vi.spyOn(document, 'hasFocus').mockImplementation(() => focus);
    Object.defineProperty(navigator, 'getGamepads', { configurable: true, value: () => pads });
  });
  afterEach(() => {
    arreterManette();
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
    pads = [];
    delete (navigator as { getGamepads?: unknown }).getGamepads;
  });

  /** Une image : 50 ms plus tard, la boucle de lecture tourne une fois. */
  function image() {
    maintenant += 50;
    const f = images.shift();
    expect(f, 'la boucle de lecture tourne').toBeDefined();
    f!(maintenant);
  }
  function pad(mapping: GamepadMappingType, ry: number): Partial<Gamepad> {
    return { mapping, axes: [0, 0, 0, ry], buttons: Array.from({ length: 17 }, () => ({ pressed: false, touched: false, value: 0 })) };
  }
  function zone() {
    document.body.innerHTML = '<div id="z" style="overflow-y: auto"><button id="b">b</button></div>';
    const z = document.getElementById('z')!;
    Object.defineProperty(z, 'scrollHeight', { configurable: true, value: 1000 });
    Object.defineProperty(z, 'clientHeight', { configurable: true, value: 300 });
    document.getElementById('b')!.focus();
    return z;
  }

  it('axes[3] d’une manette en disposition standard fait défiler (vers le bas : positif)', () => {
    const z = zone();
    pads = [pad('standard', 1)];
    demarrerManette();
    image(); // première image : pas encore de durée
    image(); // 50 ms à fond : 1,2 × 300 × 0,05 = 18 px
    expect(z.scrollTop).toBe(18);
  });

  it('une manette sans disposition standard : on ne sait pas quel axe c’est, rien ne défile', () => {
    const z = zone();
    pads = [pad('', 1)];
    demarrerManette();
    image();
    image();
    expect(z.scrollTop).toBe(0);
  });

  it('sans le premier plan, rien ne défile', () => {
    const z = zone();
    pads = [pad('standard', 1)];
    focus = false;
    demarrerManette();
    image();
    image();
    expect(z.scrollTop).toBe(0);
  });
});

describe('elementHorsDeVue (lot 0.261.0 : le preneur ◀ ▶ n’agit pas sur un bouton hors de vue)', () => {
  it('absent, détaché ou entièrement sorti de l’écran : hors de vue ; visible ou sans taille : non', () => {
    expect(elementHorsDeVue(null)).toBe(true);
    expect(elementHorsDeVue(document.createElement('button'))).toBe(true);
    const b = document.createElement('button');
    document.body.appendChild(b);
    try {
      // Sans taille (jsdom) : jamais jugé hors de vue.
      expect(elementHorsDeVue(b)).toBe(false);
      const boite = (top: number) => ({ top, bottom: top + 40, left: 10, right: 100, width: 90, height: 40, x: 10, y: top, toJSON: () => ({}) });
      b.getBoundingClientRect = () => boite(100) as DOMRect;
      expect(elementHorsDeVue(b)).toBe(false);
      b.getBoundingClientRect = () => boite(window.innerHeight + 10) as DOMRect;
      expect(elementHorsDeVue(b)).toBe(true);
    } finally {
      b.remove();
    }
  });
});

// Lot 0.261.2 — essai de Seb (13/12) : le menu en jeu ouvert sans le premier plan de Windows ne reçoit pas l'événement
// `focus` ; la ligne de l'emplacement (◀ ▶) ne prenait la croix que sur cet événement : gauche / droite étaient morts.
describe('une ligne réglée à gauche / droite sans l’événement focus (lot 0.261.2)', () => {
  function poser(): HTMLButtonElement[] {
    document.body.innerHTML = '<button id="reprendre">Reprendre</button><button id="emplacement">◀ Emplacement 1 ▶</button><button id="sauver">Sauver</button>';
    const l = [...document.querySelectorAll<HTMLButtonElement>('button')];
    l.forEach((b) => (b.scrollIntoView = () => {}));
    l.forEach((b, i) => (b.getBoundingClientRect = () => ({ left: 0, top: i * 50, width: 100, height: 40, right: 100, bottom: i * 50 + 40, x: 0, y: i * 50, toJSON() {} }) as DOMRect));
    return l;
  }

  it('elementChoisi : le focus s’il est dans la zone, sinon la marque data-choisi', () => {
    const l = poser();
    expect(elementChoisi(document, document.body)).toBeNull();
    l[1].setAttribute('data-choisi', '');
    expect(elementChoisi(document, document.body)).toBe(l[1]);
    expect(elementChoisi(document, null)).toBe(l[1]);
    expect(elementChoisi(document, l[2])).toBe(l[2]);
    const zone = document.createElement('div');
    document.body.append(zone);
    expect(elementChoisi(zone, l[2])).toBeNull(); // focus hors de la zone, aucune marque dedans
    expect(elementChoisi(null, l[2])).toBeNull();
  });

  it('la croix atteint la ligne puis la règle, sans aucun événement focus ; haut / bas et B restent la navigation', () => {
    const l = poser();
    const bloquer = (ev: Event) => ev.stopImmediatePropagation();
    window.addEventListener('focus', bloquer, true);
    let parLeFocus = 0;
    l[1].addEventListener('focus', () => parLeFocus++); // l'ancienne prise (`onfocus`)
    const sens: number[] = [];
    const rendre = prendreLaMain(preneurGaucheDroite(l[1], (s) => sens.push(s)));
    try {
      appliquer('bas'); // rien de choisi : le premier
      expect(l[0].hasAttribute('data-choisi')).toBe(true);
      appliquer('droite'); // pas sur la ligne : rien
      expect(sens).toEqual([]);
      appliquer('bas');
      expect(l[1].hasAttribute('data-choisi')).toBe(true);
      expect(parLeFocus).toBe(0);
      appliquer('droite');
      appliquer('gauche');
      appliquer('droite');
      expect(sens).toEqual([1, -1, 1]);
      appliquer('bas');
      expect(l[2].hasAttribute('data-choisi')).toBe(true);
      appliquer('gauche');
      expect(sens).toHaveLength(3);
      // B : jamais pris par la ligne.
      const echap: string[] = [];
      window.addEventListener('keydown', (e) => echap.push(e.key), { once: true });
      appliquer('retour');
      expect(echap).toEqual(['Escape']);
      // La ligne retirée de la page : plus rien de pris, même si elle restait marquée.
      l[1].setAttribute('data-choisi', '');
      l[1].remove();
      appliquer('droite');
      expect(sens).toHaveLength(3);
    } finally {
      rendre();
      window.removeEventListener('focus', bloquer, true);
    }
  });
});

describe('A sur une case à cocher (0.287.1, essai de Seb du 29/12)', () => {
  it('A coche puis décoche la case (et son onchange part), comme la souris', () => {
    document.body.innerHTML = '<label><input id="c" type="checkbox" /> Les obtenir tout seul</label>';
    const c = document.getElementById('c') as HTMLInputElement;
    const vus: boolean[] = [];
    c.addEventListener('change', () => vus.push(c.checked));
    c.focus();
    appliquer('valider');
    expect(c.checked).toBe(true);
    appliquer('valider');
    expect(c.checked).toBe(false);
    expect(vus).toEqual([true, false]);
  });

  it('un champ de texte reçoit toujours Entrée (jamais un clic)', () => {
    document.body.innerHTML = '<input id="t" type="text" />';
    const t = document.getElementById('t') as HTMLInputElement;
    const touches: string[] = [];
    let clics = 0;
    t.addEventListener('keydown', (e) => touches.push(e.key));
    t.addEventListener('click', () => clics++);
    t.focus();
    appliquer('valider');
    expect(touches).toEqual(['Enter']);
    expect(clics).toBe(0);
  });
});
