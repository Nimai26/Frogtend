// La file des fenêtres du démarrage (Seb, 08/12) : dans l'ordre, une à la fois, une étape ratée n'arrête rien.
import { describe, expect, it, vi } from 'vitest';

const pile = { dialogues: [] as unknown[] };
vi.mock('$lib/dialogues/fenetres.svelte', () => ({ pile }));

const { attendreQuestions, enFile, pileVide } = await import('./demarrage');

describe('la file du démarrage', () => {
  it('chaque étape commence après la fin de la précédente, dans l’ordre d’arrivée', async () => {
    const journal: string[] = [];
    let finirFrogtend: () => void = () => {};
    const frogtend = enFile(
      () =>
        new Promise<void>((r) => {
          journal.push('frogtend:début');
          finirFrogtend = () => {
            journal.push('frogtend:fin');
            r();
          };
        }),
    );
    const outils = enFile(async () => void journal.push('outils'));
    const emulateurs = enFile(async () => void journal.push('émulateurs'));
    await new Promise((r) => setTimeout(r, 5));
    // La question de Frogtend n'a pas de réponse : rien d'autre ne s'ouvre.
    expect(journal).toEqual(['frogtend:début']);
    finirFrogtend();
    await Promise.all([frogtend, outils, emulateurs]);
    expect(journal).toEqual(['frogtend:début', 'frogtend:fin', 'outils', 'émulateurs']);
  });

  it('une étape qui échoue n’arrête pas les suivantes', async () => {
    const journal: string[] = [];
    void enFile(async () => {
      throw new Error('hors ligne');
    });
    await enFile(async () => void journal.push('suite'));
    expect(journal).toEqual(['suite']);
  });

  it('attend qu’aucune fenêtre ne soit ouverte (jamais deux empilées), avec un plafond', async () => {
    pile.dialogues = [{}];
    setTimeout(() => (pile.dialogues = []), 20);
    expect(await pileVide(100, 5)).toBe(true);
    pile.dialogues = [{}];
    expect(await pileVide(3, 1)).toBe(false);
    pile.dialogues = [];
  });

  it('pose les questions l’une après l’autre (la suivante n’est lancée qu’à la fin de la précédente)', async () => {
    const journal: string[] = [];
    await attendreQuestions(
      [
        () => new Promise((r) => setTimeout(() => r(journal.push('sauvegarde:fin')), 10)).then(() => undefined),
        async () => void journal.push('gameBar:début'),
      ],
      1000,
    );
    expect(journal).toEqual(['sauvegarde:fin', 'gameBar:début']);
  });

  it('une question bloquée ne retient pas la suite au-delà du plafond ; une question en échec non plus', async () => {
    const journal: string[] = [];
    const debut = Date.now();
    await attendreQuestions(
      [
        () => new Promise(() => {}),
        async () => {
          throw new Error('x');
        },
        async () => void journal.push('suite'),
      ],
      20,
    );
    expect(journal).toEqual(['suite']);
    expect(Date.now() - debut).toBeLessThan(1000);
  });
});
