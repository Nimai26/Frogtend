// 🛡 Seb, 08/12 : le bandeau d'un jeu à anti-triche de la page Mods — la phrase du cœur, une réponse tardive (autre
// jeu, autre profil) ignorée, le repli sur la phrase du savoir SEULEMENT quand le cœur n'a pas répondu.
import { describe, expect, it } from 'vitest';
import type { RisqueTriche } from '$lib/api';
import { BandeauAntiTriche } from './bandeauAntiTriche.svelte';

const risque = (t: string | null): RisqueTriche => ({ anti_triche: t ? 'BattlEye' : null, en_ligne: null, inconnu: false, anti_triche_texte: t });
const attendre = async () => {
  for (let i = 0; i < 5; i++) await Promise.resolve();
};
/** Une réponse du cœur que le test rend quand il veut. */
function differee() {
  let rendre!: (r: RisqueTriche) => void;
  const p = new Promise<RisqueTriche>((ok) => (rendre = ok));
  return { p, rendre };
}

describe('le bandeau d’un jeu à anti-triche', () => {
  it('la phrase du cœur ; « aucun » : rien, même si le savoir en a une', async () => {
    const b = new BandeauAntiTriche();
    b.lire(12, true, async () => risque('La phrase du cœur.'));
    await attendre();
    expect(b.texte('Phrase du savoir.')).toBe('La phrase du cœur.');
    b.lire(12, true, async () => risque(null));
    await attendre();
    expect(b.coeur).toBeNull();
    expect(b.texte('Phrase du savoir.')).toBeNull();
  });

  it('le cœur pas encore lu ou en erreur : le repli sur la phrase du savoir', async () => {
    const b = new BandeauAntiTriche();
    const d = differee();
    b.lire(12, true, () => d.p);
    expect(b.texte('Phrase du savoir.')).toBe('Phrase du savoir.');
    b.lire(12, true, async () => {
      throw { sorte: 'reseau', motif: 'Firehouse ne répond pas.' };
    });
    await attendre();
    expect(b.coeur).toBeUndefined();
    expect(b.texte('Phrase du savoir.')).toBe('Phrase du savoir.');
    expect(b.texte(null)).toBeNull();
  });

  it('une réponse tardive (le jeu a changé entre-temps) est ignorée', async () => {
    const b = new BandeauAntiTriche();
    const ancien = differee();
    const lus: number[] = [];
    b.lire(12, true, (id) => (lus.push(id), ancien.p));
    b.lire(13, true, async (id) => (lus.push(id), risque(null)));
    await attendre();
    // Le jeu 12 répond APRÈS le 13 : sa phrase n'est jamais montrée sur la page du 13.
    ancien.rendre(risque('La phrase du jeu 12.'));
    await attendre();
    expect(lus).toEqual([12, 13]);
    expect(b.coeur).toBeNull();
    expect(b.texte(null)).toBeNull();
  });

  it('des mods impossibles pour ce jeu : rien n’est lu', async () => {
    const b = new BandeauAntiTriche();
    let lu = false;
    b.lire(12, false, async () => ((lu = true), risque('x')));
    await attendre();
    expect(lu).toBe(false);
    expect(b.coeur).toBeUndefined();
  });
});
