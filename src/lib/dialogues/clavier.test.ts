// MS3b : le clavier à la manette (`saisir`) — la logique (disposition ABC, croix en boucle, texte et curseur) et la
// fenêtre maison (taper, accents, effacer, B qui ferme à vide, ✓ / Start qui valident, Échap qui annule, longueur
// maximale, retour du focus, clavier physique).
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import { tick } from 'svelte';
import Dialogues from './Dialogues.svelte';
import { pile, saisir, confirmer } from './fenetres.svelte';
import { autourDuCurseur, caractereTape, deplacerCurseur, disposition, effacerApres, effacerAvant, effacerUne, inserer, TOUCHE_DEPART, voisinTouche } from './clavier';
import { appliquer, appuiStart, appuiY, arreterManette, demarrerManette, taodbox } from '$lib/taodbox/manette.svelte';

Element.prototype.scrollIntoView ??= () => {};

describe('la logique du clavier ABC', () => {
  const t = disposition();

  it('six rangées de dix colonnes : chiffres, a-j, k-t, u-z + é è à ç, puis \' - ê ô î ù « Effacer », puis « Espace » et « ✓ Valider »', () => {
    const rangee = (r: number) => t.filter((x) => x.rangee === r);
    for (let r = 0; r < 6; r++) expect(rangee(r).reduce((n, x) => n + x.largeur, 0)).toBe(10);
    const libelles = (r: number) => rangee(r).map((x) => x.libelle).join(' ');
    expect(libelles(0)).toBe('1 2 3 4 5 6 7 8 9 0');
    expect(libelles(1)).toBe('a b c d e f g h i j');
    expect(libelles(2)).toBe('k l m n o p q r s t');
    expect(libelles(3)).toBe('u v w x y z é è à ç');
    expect(libelles(4)).toBe("' - ê ô î ù ⌫ Effacer");
    expect(libelles(5)).toBe('Espace ✓ Valider');
    expect(disposition('Chercher').at(-1)?.libelle).toBe('✓ Chercher');
    expect(t[TOUCHE_DEPART].libelle).toBe('a');
    // Les noms dits au lecteur d'écran.
    expect(t.find((x) => x.libelle === 'é')?.nom).toBe('e accent aigu');
    expect(t.find((x) => x.libelle === 'ç')?.nom).toBe('c cédille');
  });

  it('la croix boucle : à gauche de « a », « j » ; au-dessus des chiffres, la dernière rangée ; une touche large garde la colonne', () => {
    const i = (l: string) => t.findIndex((x) => x.libelle === l);
    expect(voisinTouche(t, i('a'), 'gauche').index).toBe(i('j'));
    expect(voisinTouche(t, i('j'), 'droite').index).toBe(i('a'));
    expect(voisinTouche(t, i('a'), 'haut').index).toBe(i('1'));
    expect(voisinTouche(t, i('1'), 'haut').index).toBe(i('Espace'));
    expect(voisinTouche(t, i('Espace'), 'bas').index).toBe(i('1'));
    // « è » (colonne 7) descend sur « Effacer » puis « ✓ », et remonte sur « è » (la colonne est retenue).
    const v1 = voisinTouche(t, i('è'), 'bas');
    expect(v1.index).toBe(i('⌫ Effacer'));
    const v2 = voisinTouche(t, v1.index, 'bas', v1.colonne);
    expect(v2.index).toBe(t.length - 1);
    const v3 = voisinTouche(t, v2.index, 'haut', v2.colonne);
    const v4 = voisinTouche(t, v3.index, 'haut', v3.colonne);
    expect(v4.index).toBe(i('è'));
  });

  it('relecture du 18/12 : la grille ÉTENDUE ajoute « ⇧ Maj » et = . : _ + / avant « Espace » ; la croix boucle sur 7 rangées', () => {
    const e = disposition('Ajouter', true);
    const rangee = (r: number) => e.filter((x) => x.rangee === r);
    for (let r = 0; r < 7; r++) expect(rangee(r).reduce((n, x) => n + x.largeur, 0), `rangée ${r}`).toBe(10);
    expect(rangee(5).map((x) => x.libelle).join(' ')).toBe('⇧ Maj = . : _ + /');
    expect(rangee(6).map((x) => x.libelle).join(' ')).toBe('Espace ✓ Ajouter');
    expect(e.find((x) => x.libelle === '_')?.nom).toBe('tiret bas');
    expect(e.find((x) => x.libelle === '/')?.nom).toBe('barre oblique');
    const i = (l: string) => e.findIndex((x) => x.libelle === l);
    expect(voisinTouche(e, i('1'), 'haut').index).toBe(i('Espace'));
    expect(voisinTouche(e, i('Espace'), 'haut').index).toBe(i('⇧ Maj'));
    expect(voisinTouche(e, i('⇧ Maj'), 'haut').index).toBe(i("'"));
    expect(voisinTouche(e, i('/'), 'droite').index).toBe(i('⇧ Maj'));
    expect(e[TOUCHE_DEPART].libelle).toBe('a');
    // La grille habituelle (recherche, renommer) ne change pas.
    expect(disposition().some((x) => x.sorte === 'maj' || x.libelle === '=')).toBe(false);
    expect(caractereTape('a', true)).toBe('A');
    expect(caractereTape('=', true)).toBe('=');
    expect(caractereTape('a', false)).toBe('a');
  });

  it('texte et curseur : insérer (max respecté), effacer avant / après, B efface toujours une lettre, curseur borné', () => {
    expect(inserer({ texte: 'ab', curseur: 1 }, 'é')).toEqual({ texte: 'aéb', curseur: 2 });
    expect(inserer({ texte: 'abc', curseur: 3 }, 'def', 5)).toEqual({ texte: 'abcde', curseur: 5 });
    expect(inserer({ texte: 'abcde', curseur: 5 }, 'f', 5)).toEqual({ texte: 'abcde', curseur: 5 });
    expect(effacerAvant({ texte: 'abc', curseur: 0 })).toEqual({ texte: 'abc', curseur: 0 });
    expect(effacerAvant({ texte: 'abc', curseur: 2 })).toEqual({ texte: 'ac', curseur: 1 });
    expect(effacerApres({ texte: 'abc', curseur: 3 })).toEqual({ texte: 'abc', curseur: 3 });
    expect(effacerUne({ texte: 'abc', curseur: 0 })).toEqual({ texte: 'bc', curseur: 0 });
    expect(deplacerCurseur({ texte: 'ab', curseur: 2 }, 1).curseur).toBe(2);
    expect(deplacerCurseur({ texte: 'ab', curseur: 0 }, -1).curseur).toBe(0);
    expect(deplacerCurseur({ texte: 'ab', curseur: 1 }, 'fin').curseur).toBe(2);
    expect(autourDuCurseur({ texte: 'abc', curseur: 1 })).toEqual(['a', 'bc']);
  });
});

describe('la fenêtre « saisir »', () => {
  afterEach(() => {
    cleanup();
    pile.dialogues = [];
    taodbox.actif = false;
    document.body.innerHTML = '';
  });

  function boutonOrigine() {
    const b = document.createElement('button');
    b.textContent = 'origine';
    document.body.appendChild(b);
    b.focus();
    return b;
  }
  const touche = (nom: string) => screen.getByRole('button', { name: nom });
  const texte = () => document.querySelector('output')?.textContent;

  it('une fenêtre maison (role dialog, aria-modal) ; on tape lettres et accents à la souris ; ✓ rend le texte ; le focus revient', async () => {
    const origine = boutonOrigine();
    render(Dialogues);
    const r = saisir('Chercher un mod', { libelleValider: 'Chercher', aide: 'Le mot entier.' });
    await tick();
    const boite = screen.getByRole('dialog');
    expect(boite.getAttribute('aria-modal')).toBe('true');
    // Au bureau : le focus d'office sur le champ (on y tape).
    expect(document.activeElement?.hasAttribute('data-champ-clavier')).toBe(true);
    expect(document.querySelector('output')?.getAttribute('aria-live')).toBe('polite');
    for (const n of ['c', 'a', 'f', 'e accent aigu']) await fireEvent.click(touche(n));
    await fireEvent.click(touche('Espace'));
    await fireEvent.click(touche('c cédille'));
    expect(texte()).toBe('café ç');
    await fireEvent.click(touche('Effacer'));
    await fireEvent.click(touche('Effacer'));
    expect(texte()).toBe('café');
    await fireEvent.click(touche('Chercher'));
    expect(await r).toBe('café');
    await tick();
    expect(document.activeElement).toBe(origine);
  });

  it('relecture du 18/12 : la grille étendue tape majuscules (bascule ⇧ Maj, aria-pressed) et signes', async () => {
    render(Dialogues);
    const r = saisir('Option', { etendu: true, max: 64, libelleValider: 'Ajouter' });
    await tick();
    const maj = touche('Majuscules');
    expect(maj.getAttribute('aria-pressed')).toBe('false');
    await fireEvent.click(touche('tiret'));
    await fireEvent.click(maj);
    expect(maj.getAttribute('aria-pressed')).toBe('true');
    // Les lettres s'affichent en majuscules.
    expect(screen.getByRole('button', { name: 'D' })).toBeTruthy();
    await fireEvent.click(touche('D'));
    await fireEvent.click(touche('X'));
    await fireEvent.click(maj);
    await fireEvent.click(touche('égal'));
    await fireEvent.click(touche('1'));
    for (const n of ['point', 'deux-points', 'tiret bas', 'plus', 'barre oblique']) await fireEvent.click(touche(n));
    expect(texte()).toBe('-DX=1.:_+/');
    await fireEvent.click(touche('Ajouter'));
    expect(await r).toBe('-DX=1.:_+/');
  });

  it('sans « etendu » (recherche, renommer un pack) : ni ⇧ Maj ni signes', async () => {
    render(Dialogues);
    void saisir('Chercher');
    await tick();
    expect(screen.queryByRole('button', { name: 'Majuscules' })).toBeNull();
    expect(screen.queryByRole('button', { name: 'égal' })).toBeNull();
  });

  it('Échap annule (null) et rend le focus à l’origine', async () => {
    const origine = boutonOrigine();
    render(Dialogues);
    const r = saisir('Chercher un mod', { valeur: 'zelda' });
    await tick();
    expect(texte()).toBe('zelda');
    await fireEvent.keyDown(window, { key: 'Escape' });
    expect(await r).toBeNull();
    await tick();
    expect(document.activeElement).toBe(origine);
  });

  it('le clavier physique : taper, Retour arrière, flèches dans le champ, Entrée valide', async () => {
    render(Dialogues);
    const r = saisir('Chercher un mod');
    await tick();
    const champ = document.activeElement as HTMLElement;
    for (const k of ['m', 'a', 'r', 'x', 'o']) await fireEvent.keyDown(champ, { key: k });
    await fireEvent.keyDown(champ, { key: 'Backspace' });
    expect(texte()).toBe('marx');
    await fireEvent.keyDown(champ, { key: 'ArrowLeft' });
    await fireEvent.keyDown(champ, { key: 'Backspace' });
    await fireEvent.keyDown(champ, { key: 'i' });
    expect(texte()).toBe('maix');
    // Un raccourci (Ctrl + lettre) n'est pas du texte.
    await fireEvent.keyDown(champ, { key: 'a', ctrlKey: true });
    expect(texte()).toBe('maix');
    await fireEvent.keyDown(champ, { key: 'Enter' });
    expect(await r).toBe('maix');
  });

  it('la longueur maximale est respectée (à la grille comme au clavier physique), et dite', async () => {
    render(Dialogues);
    const r = saisir('Code', { valeur: 'abcdef', max: 4 });
    await tick();
    expect(texte()).toBe('abcd');
    expect(screen.getByText('4 / 4')).toBeTruthy();
    await fireEvent.click(touche('e'));
    await fireEvent.keyDown(document.activeElement!, { key: 'z' });
    expect(texte()).toBe('abcd');
    await fireEvent.keyDown(window, { key: 'Escape' });
    expect(await r).toBeNull();
  });

  it('un seul bouton de la grille reçoit Tab (focus en roulement) ; il suit la dernière touche appuyée', async () => {
    render(Dialogues);
    void saisir('Chercher');
    await tick();
    const tab0 = () => [...document.querySelectorAll<HTMLElement>('[data-touche]')].filter((b) => b.tabIndex === 0).map((b) => b.textContent);
    expect(tab0()).toEqual(['a']);
    await fireEvent.click(touche('q'));
    expect(tab0()).toEqual(['q']);
  });

  it('relecture UI : le champ est aria-readonly ; Espace sur un bouton le clique (jamais une espace tapée), dans le champ elle tape', async () => {
    render(Dialogues);
    void saisir('Chercher', { valeur: 'ab' });
    await tick();
    const champ = document.activeElement as HTMLElement;
    expect(champ.getAttribute('role')).toBe('textbox');
    expect(champ.getAttribute('aria-readonly')).toBe('true');
    await fireEvent.keyDown(touche('c'), { key: ' ' });
    await fireEvent.keyDown(screen.getByRole('button', { name: 'Annuler' }), { key: ' ' });
    expect(texte()).toBe('ab');
    await fireEvent.keyDown(champ, { key: ' ' });
    expect(texte()).toBe('ab ');
  });

  it('relecture UI : au bureau, les flèches parcourent la grille (en boucle) et la touche atteinte reçoit Tab', async () => {
    render(Dialogues);
    void saisir('Chercher');
    await tick();
    touche('a').focus();
    await fireEvent.keyDown(touche('a'), { key: 'ArrowRight' });
    expect(document.activeElement).toBe(touche('b'));
    expect(touche('b').tabIndex).toBe(0);
    expect(touche('a').tabIndex).toBe(-1);
    await fireEvent.keyDown(touche('b'), { key: 'ArrowLeft' });
    await fireEvent.keyDown(touche('a'), { key: 'ArrowLeft' });
    expect(document.activeElement).toBe(touche('j'));
    await fireEvent.keyDown(touche('j'), { key: 'ArrowUp' });
    expect(document.activeElement).toBe(touche('0'));
    await fireEvent.keyDown(touche('0'), { key: 'ArrowDown' });
    await fireEvent.keyDown(touche('j'), { key: 'ArrowDown' });
    expect(document.activeElement).toBe(touche('t'));
    expect(texte()).toBe('');
  });

  it('relecture UI : au bureau, Échap annule même avec du texte', async () => {
    render(Dialogues);
    const r = saisir('Chercher', { valeur: 'abc' });
    await tick();
    await fireEvent.keyDown(document.activeElement!, { key: 'Escape' });
    expect(await r).toBeNull();
  });

  describe('à la manette', () => {
    beforeEach(() => {
      taodbox.actif = true;
    });

    it('la sélection part de « a » ; la croix bouge dans la grille (en boucle) ; A tape ; Y une espace ; Start valide', async () => {
      render(Dialogues);
      const r = saisir('Chercher un mod', { libelleValider: 'Chercher' });
      await tick();
      expect(document.activeElement?.textContent).toBe('a');
      appliquer('gauche'); // en boucle : « j »
      await tick();
      expect(document.activeElement?.textContent).toBe('j');
      appliquer('bas'); // « t »
      appliquer('bas'); // « ç »
      await tick();
      expect(document.activeElement?.textContent).toBe('ç');
      appliquer('valider');
      await tick();
      expect(appuiY()).toBe(true);
      appliquer('haut'); // « t »
      await tick();
      appliquer('valider');
      await tick();
      expect(texte()).toBe('ç t');
      // La touche choisie à la croix est celle qui reçoit Tab.
      expect((document.activeElement as HTMLElement).tabIndex).toBe(0);
      expect(appuiStart()).toBe(true);
      expect(await r).toBe('ç t');
    });

    it('B efface une lettre, puis, le texte vide, ferme (null) ; LB / RB déplacent le curseur', async () => {
      render(Dialogues);
      const r = saisir('Chercher', { valeur: 'ab' });
      await tick();
      appliquer('precedent'); // curseur entre a et b
      await tick();
      expect(document.querySelector('output')?.firstChild?.textContent).toBe('a');
      appliquer('valider'); // « a » tapé au curseur
      await tick();
      expect(texte()).toBe('aab');
      appliquer('suivant');
      appliquer('retour'); // efface « b »
      await tick();
      expect(texte()).toBe('aa');
      expect(pile.dialogues).toHaveLength(1);
      appliquer('retour');
      appliquer('retour');
      await tick();
      expect(texte()).toBe('');
      expect(pile.dialogues).toHaveLength(1);
      appliquer('retour');
      expect(await r).toBeNull();
    });

    it('relecture UI : Échap (B changé en Échap par Steam) fait comme B — une lettre de moins, ne ferme que texte vide', async () => {
      render(Dialogues);
      const r = saisir('Chercher', { valeur: 'ab' });
      await tick();
      await fireEvent.keyDown(document.activeElement!, { key: 'Escape' });
      await tick();
      expect(texte()).toBe('a');
      await fireEvent.keyDown(window, { key: 'Escape' });
      await tick();
      expect(texte()).toBe('');
      expect(pile.dialogues).toHaveLength(1);
      await fireEvent.keyDown(window, { key: 'Escape' });
      expect(await r).toBeNull();
    });

    it('l’aide de la manette dit « LB / RB : déplacer »', async () => {
      render(Dialogues);
      void saisir('Chercher');
      await tick();
      expect(document.querySelector('.aide-manette')?.textContent).toContain('LB / RB : déplacer');
    });

    it('une fenêtre ouverte par-dessus reprend la manette (B la ferme, sans effacer le texte du clavier)', async () => {
      render(Dialogues);
      const r = saisir('Chercher', { valeur: 'abc' });
      await tick();
      const c = confirmer('Autre chose ?');
      await tick();
      appliquer('retour'); // B : l'Échap de la fenêtre du dessus
      expect(await c).toBe(false);
      await tick();
      expect(texte()).toBe('abc');
      expect(appuiStart()).toBe(true);
      expect(await r).toBe('abc');
      // Sans clavier ouvert, Start ne fait rien.
      expect(appuiStart()).toBe(false);
    });
  });
});

describe('Start (bouton 9) lu sur la manette', () => {
  let images: FrameRequestCallback[] = [];
  let pads: Partial<Gamepad>[] = [];
  let maintenant = 1000;

  beforeEach(() => {
    images = [];
    vi.stubGlobal('requestAnimationFrame', (f: FrameRequestCallback) => (images.push(f), images.length));
    vi.stubGlobal('cancelAnimationFrame', () => {});
    vi.spyOn(performance, 'now').mockImplementation(() => maintenant);
    vi.spyOn(document, 'hasFocus').mockImplementation(() => true);
    Object.defineProperty(navigator, 'getGamepads', { configurable: true, value: () => pads });
  });
  afterEach(() => {
    arreterManette();
    cleanup();
    pile.dialogues = [];
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
    pads = [];
    delete (navigator as { getGamepads?: unknown }).getGamepads;
    document.body.innerHTML = '';
  });

  const pad = (appuyes: number[]): Partial<Gamepad> => ({
    mapping: 'standard',
    axes: [0, 0, 0, 0],
    buttons: Array.from({ length: 17 }, (_, i) => ({ pressed: appuyes.includes(i), touched: false, value: 0 })),
  });
  function image() {
    maintenant += 50;
    images.shift()!(maintenant);
  }

  it('Start (bouton 9) valide le clavier ; Y (bouton 3) y tape une espace', async () => {
    render(Dialogues);
    pads = [pad([])];
    demarrerManette();
    const r = saisir('Chercher', { valeur: 'mario' });
    await tick();
    pads = [pad([3])]; // Y
    image();
    await tick();
    expect(document.querySelector('output')?.textContent).toBe('mario ');
    pads = [pad([])];
    image();
    pads = [pad([9])]; // Start
    image();
    expect(await r).toBe('mario ');
  });
});
