// Le script injecté sur une page de jeu du PlayStation Store (src-tauri/ressources/gratuits/psplus.js, 0.286.0), essayé
// sur des pages SIMULÉES : le SEUL clic permis est le bouton au texte exact « Ajouter à la bibliothèque ». Jamais un
// prix, « Acheter », « Ajouter au panier » ni un abonnement ; jamais ailleurs que sur une page de concept du Store.
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

const SCRIPT = readFileSync(resolve(process.cwd(), 'src-tauri/ressources/gratuits/psplus.js'), 'utf8');
const dom = (globalThis as unknown as { jsdom: { reconfigure(o: { url: string }): void } }).jsdom;
const fenetre = window as unknown as Record<string, unknown>;
const CONCEPT = 'https://store.playstation.com/fr-fr/concept/217012';

let cliques: string[] = [];

/** Une page de jeu : les boutons de la zone d'achat officielle, et le bouton « Se connecter » si déconnecté. */
function page(boutons: string[], connecte = true) {
  const barre = connecte ? '' : '<button data-qa="web-toolbar#signin-button">Se connecter</button>';
  return `${barre}<div data-qa="mfeCtaMain#cta">${boutons.map((b, i) => `<button data-i="${i}">${b}</button>`).join('')}</div>`;
}

async function essayer(html: string, { url = CONCEPT, rang = 0 as number | null, apresClic = null as null | ((b: HTMLElement) => void), ms = 40000 } = {}) {
  dom.reconfigure({ url });
  document.title = 'PlayStation Store';
  document.body.innerHTML = html;
  cliques = [];
  for (const b of document.querySelectorAll<HTMLElement>('button')) {
    b.addEventListener('click', () => {
      cliques.push(b.textContent ?? '');
      apresClic?.(b);
    });
  }
  delete fenetre.__frogtend;
  if (rang === null) delete fenetre.__frogtendPsPlusRang;
  else fenetre.__frogtendPsPlusRang = rang;
  new Function(SCRIPT)();
  await vi.advanceTimersByTimeAsync(ms);
  return document.title;
}

beforeEach(() => vi.useFakeTimers());
afterEach(() => vi.useRealTimers());

describe('psplus.js', () => {
  it('clique « Ajouter à la bibliothèque » et le dit quand le bouton a changé', async () => {
    const titre = await essayer(page(['Ajouter à la bibliothèque']), { rang: 2, apresClic: (b) => (b.textContent = 'Dans la bibliothèque') });
    expect(cliques).toEqual(['Ajouter à la bibliothèque']);
    expect(titre).toBe('FROGTEND:PSPLUS:2:AJOUTE');
  });

  it('0.286.1 : la barre du Store dessinée tard avec « Se connecter » donne CONNEXION, sans aucun clic', async () => {
    dom.reconfigure({ url: CONCEPT });
    document.title = 'PlayStation Store';
    document.body.innerHTML = page(['Ajouter à la bibliothèque']);
    cliques = [];
    for (const b of document.querySelectorAll<HTMLElement>('button')) b.addEventListener('click', () => cliques.push(b.textContent ?? ''));
    delete fenetre.__frogtend;
    fenetre.__frogtendPsPlusRang = 0;
    new Function(SCRIPT)();
    await vi.advanceTimersByTimeAsync(4000);
    document.body.insertAdjacentHTML('afterbegin', '<button data-qa="web-toolbar#signin-button">Se connecter</button>');
    await vi.advanceTimersByTimeAsync(20000);
    expect(document.title).toBe('FROGTEND:PSPLUS:0:CONNEXION');
    expect(cliques).toEqual([]);
  });

  it('un bouton « Acheter », « Ajouter au panier », un prix ou un abonnement n’est JAMAIS cliqué', async () => {
    for (const b of [
      'Acheter',
      'Ajouter au panier',
      '49,99 €',
      'Acheter 69,99 €',
      'Acheter et ajouter à la bibliothèque',
      'Ajouter à la bibliothèque 9,99 €',
      'S’abonner à PlayStation Plus',
      'Add to cart',
      'Buy',
    ]) {
      const titre = await essayer(page([b, 'Précommander']));
      expect(cliques, b).toEqual([]);
      expect(titre, b).toBe('FROGTEND:PSPLUS:0:RIEN');
    }
  });

  it('à côté d’un bouton payant, seul l’ajout gratuit est cliqué', async () => {
    await essayer(page(['Acheter 69,99 €', 'Ajouter au panier', 'Ajouter à la bibliothèque']), { apresClic: (b) => b.remove() });
    expect(cliques).toEqual(['Ajouter à la bibliothèque']);
  });

  it('une navigation interne du Store pendant l’attente : plus aucun clic', async () => {
    dom.reconfigure({ url: CONCEPT });
    document.title = 'PlayStation Store';
    document.body.innerHTML = '';
    cliques = [];
    delete fenetre.__frogtend;
    fenetre.__frogtendPsPlusRang = 0;
    new Function(SCRIPT)();
    // Le Store change de page sans rechargement, puis le bouton d'ajout apparaît.
    history.pushState({}, '', '/fr-fr/concept/999');
    document.body.innerHTML = page(['Ajouter à la bibliothèque']);
    document.querySelector('button')?.addEventListener('click', () => cliques.push('x'));
    await vi.advanceTimersByTimeAsync(40000);
    expect(cliques).toEqual([]);
    expect(document.title).toBe('FROGTEND:PSPLUS:0:RIEN');
  });

  it('déjà dans la bibliothèque : rien n’est cliqué', async () => {
    expect(await essayer(page(['Dans la bibliothèque']))).toBe('FROGTEND:PSPLUS:0:DEJA');
    expect(cliques).toEqual([]);
  });

  it('déconnecté : CONNEXION, rien n’est cliqué', async () => {
    expect(await essayer(page(['Ajouter à la bibliothèque'], false))).toBe('FROGTEND:PSPLUS:0:CONNEXION');
    expect(cliques).toEqual([]);
  });

  it('jamais ailleurs que sur une page de concept du Store en https, ni sans son rang', async () => {
    for (const url of [
      'https://store.playstation.com/fr-fr/category/b3915b25-f581-43dd-95dd-a4ec50dbabe6/1',
      'https://store.playstation.com/fr-fr/product/EP0001-CUSA00001_00-X',
      'https://store.playstation.com.evil.net/fr-fr/concept/217012',
      'http://store.playstation.com/fr-fr/concept/217012',
    ]) {
      expect(await essayer(page(['Ajouter à la bibliothèque']), { url }), url).toBe('PlayStation Store');
      expect(cliques, url).toEqual([]);
    }
    expect(await essayer(page(['Ajouter à la bibliothèque']), { rang: null })).toBe('PlayStation Store');
    expect(cliques).toEqual([]);
  });

  it('ne lit aucune liste dans la page et ne navigue jamais', () => {
    expect(SCRIPT).not.toMatch(/location\.(href|assign|replace)\s*[=(]/);
    expect(SCRIPT).not.toMatch(/sessionStorage|localStorage/);
    expect(SCRIPT).not.toMatch(/href\*=/);
  });
});
