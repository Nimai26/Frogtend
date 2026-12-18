// ZR1-e (✅ Seb 18/12) : « 🧪 Mode avancé » dans « Mon profil » — éteint d'office, une phrase claire, et la case
// règle `avance.actif` du profil (que le cœur relit avant tout ajout d'option de lancement).
import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';

const f = vi.hoisted(() => ({ regler: vi.fn(async (..._a: unknown[]) => {}) }));
vi.mock('$app/navigation', () => ({ goto: async () => {} }));
vi.mock('$lib/api', async (orig) => {
  const vrai = await orig<typeof import('$lib/api')>();
  const api = new Proxy({} as Record<string, unknown>, { get: () => async () => null });
  return { ...vrai, api };
});
vi.mock('$lib/etat.svelte', async (orig) => {
  const vrai = await orig<typeof import('$lib/etat.svelte')>();
  return { ...vrai, reglerProfil: (...a: unknown[]) => f.regler(...a) };
});

import Profil from './Profil.svelte';
import { etat } from '$lib/etat.svelte';
import { DEFAUTS_PROFIL } from '$lib/reglages/reglages';

afterEach(() => {
  cleanup();
  f.regler.mockClear();
});

describe('🧪 Mode avancé', () => {
  it('éteint d’office, avec sa phrase ; la case l’allume pour CE profil', async () => {
    etat.profilOuvert = { id: 'seb-1', nom: 'Seb', protege: false };
    etat.profil = structuredClone(DEFAUTS_PROFIL);
    render(Profil);
    const caseMode = screen.getByRole('checkbox', { name: /Mode avancé/ }) as HTMLInputElement;
    expect(caseMode.checked).toBe(false);
    expect(
      screen.getByText(
        'Pour les connaisseurs. Éteint, Frogtend règle tout seul ; allumé, l’entrée ⌨ Options de lancement apparaît dans ⚙ Gérer de chaque jeu PC pour ajouter tes propres options.',
      ),
    ).toBeTruthy();
    expect(screen.queryByText(/caché ni verrouillé/)).toBeNull();
    await fireEvent.click(caseMode);
    expect(f.regler).toHaveBeenCalledWith('avance.actif', true);
  });
});
