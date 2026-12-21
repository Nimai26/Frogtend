// ZR1-f1 (✅ Seb 21/12) : les options de lancement PROPOSÉES par Firehouse, côté interface — l'entrée de ⚙ Gérer
// (« 1 proposée »), les mots d'une ligne (« ⭐ conseillée » / « au choix », « Pas pour ta copie (…) »), l'accord unique
// à cases (conseillées pré-cochées, focus sur « Annuler »), « posée par Frogtend (proposée par Firehouse, le JJ/MM) »,
// et les options demandées par un mod (`options_liees`). Les relevés RÉELS du 21/12 (AoE IV, Cyberpunk 2077).
import { describe, expect, it } from 'vitest';
import type { EtatProposition, ListeOptionsLancement, OptionLancement, PropositionLancement, PropositionsLancement } from '$lib/api';
import aoe4 from '../../../fixtures/contrat174/recherche-aoe4.json';
import cyberpunk from '../../../fixtures/contrat174/recherche-cyberpunk.json';
import {
  accordPropositions,
  detailOptions,
  elementsOptionsLiees,
  entreeOptionsVisible,
  jourMois,
  libelleConseil,
  libelleEtatProposition,
  libelleSource,
  nombreProposees,
  PHRASE_INTRO,
  propositionGrisee,
  proposables,
  questionRetrait,
  quiAPose,
} from './optionsLancement';

/** Les propositions telles que le cœur les rend, d'après une réponse `/triche` réelle (`etats` : un état par option). */
function propositionsDe(triche: { options_lancement: unknown[] }, etats: EtatProposition[] = [], x: Partial<PropositionsLancement> = {}): PropositionsLancement {
  const propositions = (triche.options_lancement as Record<string, unknown>[]).map((o, k) => {
    const source = o.source as { nom: string; url: string } | null;
    return {
      argument: o.argument as string,
      titre_fr: o.titre_fr as string,
      pourquoi_fr: o.pourquoi_fr as string,
      effets_fr: o.effets_fr as string[],
      conseille: o.conseille as boolean,
      boutiques: o.boutiques as string[],
      version_jeu_min: o.version_jeu_min as string | null,
      version_jeu_max: o.version_jeu_max as string | null,
      source_nom: source?.nom ?? null,
      source_url: source?.url ?? null,
      revision: o.revision as number,
      etat: etats[k] ?? 'a_proposer',
      motif: null,
      posee_le: null,
    } satisfies PropositionLancement;
  });
  return { propositions, phrase: null, version: null, ...x };
}

const liste = (x: Partial<ListeOptionsLancement> = {}): ListeOptionsLancement => ({ options: [], applicable: true, motif: null, mode_avance: false, abime: false, max: 8, longueur_max: 64, ...x });
const option = (x: Partial<OptionLancement> = {}): OptionLancement => ({ valeur: '-nomovies', origine: 'personne', auteur: 'Seb', de_moi: true, date: '1797000000', valide: true, ...x });

describe('l’entrée de ⚙ Gérer', () => {
  it('visible AUSSI quand Firehouse propose une option applicable, avec « 1 proposée »', () => {
    const p = propositionsDe(aoe4);
    expect(entreeOptionsVisible(liste(), null)).toBe(false);
    expect(entreeOptionsVisible(liste(), p)).toBe(true);
    expect(detailOptions(liste(), p)).toBe('1 proposée');
    expect(detailOptions(liste(), propositionsDe(cyberpunk))).toBe('2 proposées');
    expect(detailOptions(liste({ options: [option({ valeur: '-dx11' })] }), p)).toBe('-dx11 · 1 proposée');
    // Rien d'applicable (Epic : pas pour ta copie ; déjà posée) : rien de plus qu'avant.
    const epic = propositionsDe(aoe4, ['pas_pour_ta_copie'], { phrase: 'Epic Games ne permet pas…' });
    expect(entreeOptionsVisible(liste(), epic)).toBe(false);
    expect(detailOptions(liste({ mode_avance: true }), epic)).toBe('aucune');
    expect(nombreProposees(propositionsDe(cyberpunk, ['posee', 'a_proposer']))).toBe(1);
    // Une refusée avant reste reprenable : l'entrée est là (rien n'est caché), sans « proposée ».
    const refusee = propositionsDe(aoe4, ['refusee']);
    expect(entreeOptionsVisible(liste(), refusee)).toBe(true);
    expect(detailOptions(liste(), refusee)).toBe('aucune');
  });
});

describe('une ligne proposée', () => {
  it('« ⭐ conseillée » ou « au choix » en mots, la source, l’état dit en mots', () => {
    const [skip, modded] = propositionsDe(cyberpunk).propositions;
    expect(libelleConseil(skip)).toBe('⭐ conseillée');
    expect(libelleConseil(modded)).toBe('au choix');
    expect(libelleSource(skip)).toBe('source : pcgamingwiki');
    expect(libelleEtatProposition(skip)).toBe('');
    expect(libelleEtatProposition({ ...skip, etat: 'pas_pour_ta_copie', motif: 'Epic Games' })).toBe('Pas pour ta copie (Epic Games)');
    expect(libelleEtatProposition({ ...skip, etat: 'pas_pour_ta_version', motif: '1.2' })).toBe('Pas pour ta version (1.2)');
    expect(libelleEtatProposition({ ...skip, etat: 'pas_pour_ta_version', motif: null })).toBe('Frogtend ne connaît pas la version de ton jeu');
    expect(libelleEtatProposition({ ...skip, etat: 'posee', posee_le: String(Date.UTC(2026, 11, 21, 12) / 1000) })).toBe('✅ ajoutée au démarrage le 21/12');
    expect(libelleEtatProposition({ ...skip, etat: 'refusee' })).toContain('laissée de côté');
    expect([...(['a_proposer', 'posee', 'refusee', 'pas_pour_ta_copie', 'pas_pour_ta_version'] as const)].map((e) => propositionGrisee({ ...skip, etat: e }))).toEqual([false, false, false, true, true]);
    expect(proposables(propositionsDe(cyberpunk, ['posee', 'refusee'])).map((x) => x.argument)).toEqual(['-modded']);
  });

  it('la phrase d’intro ne dit plus « Frogtend les pose seul »', () => {
    expect(PHRASE_INTRO).toContain('Firehouse en propose ; aucune n’est ajoutée sans ton oui.');
    expect(PHRASE_INTRO).not.toContain('pose seul');
  });

  it('« posée par Frogtend (proposée par Firehouse, le JJ/MM) »', () => {
    const date = String(Date.UTC(2026, 11, 21, 12) / 1000);
    expect(jourMois(date)).toBe('21/12');
    expect(jourMois('x')).toBe('');
    expect(quiAPose(option({ origine: 'frogtend', auteur: null, de_moi: false, date, proposee_par_firehouse: true }))).toBe('posée par Frogtend (proposée par Firehouse, le 21/12)');
    expect(quiAPose(option({ origine: 'frogtend', auteur: null, de_moi: false, date }))).toBe('posée par Frogtend');
    expect(questionRetrait(option({ valeur: '-x', origine: 'frogtend', auteur: null, de_moi: false, proposee_par_firehouse: true }))).toContain('Firehouse ne la reproposera que si elle change');
  });
});

describe('l’accord unique des propositions', () => {
  it('UN accord à cases : la conseillée cochée, l’autre non ; le texte demandé ; le focus sur « Annuler » ; l’anti-triche et les pertes en alertes', () => {
    const p = propositionsDe(cyberpunk);
    p.propositions[1].effets_fr = ['Perte du DLC « Rewards »'];
    const a = accordPropositions('Cyberpunk 2077', p, '⚠ Ce jeu est protégé contre la triche.');
    expect(a.lignes).toEqual(['Ajouter ces options au démarrage de « Cyberpunk 2077 » ? Tu pourras les retirer ici.']);
    expect(a.elements.map((e) => [e.valeur, e.coche])).toEqual([
      ['-skipStartScreen', true],
      ['-modded', false],
    ]);
    expect(a.elements[0].libelle).toBe("Passer l'écran de démarrage (-skipStartScreen)");
    expect(a.elements[0].detail).toBe('⭐ conseillée');
    expect(a.alertes).toEqual(['⚠ Ce jeu est protégé contre la triche.', '⚠ -modded : Perte du DLC « Rewards »']);
    expect(a.focusAnnuler).toBe(true);
    // Une refusée avant : dans l'accord, jamais pré-cochée même conseillée ; une posée : absente.
    const b = accordPropositions('Cyberpunk 2077', propositionsDe(cyberpunk, ['refusee', 'posee']), null);
    expect(b.elements.map((e) => [e.valeur, e.coche])).toEqual([['-skipStartScreen', false]]);
    expect(b.elements[0].detail).toContain('laissée de côté avant');
    expect(b.alertes).toEqual([]);
  });
});

describe('options_liees : les options demandées par un mod', () => {
  it('une case cochée seulement si l’option est conseillée ; « le mod sera posé, mais… » quand la copie ne s’y prête pas', () => {
    const liees = (cyberpunk.mods as { options_liees?: string[] }[]).find((m) => m.options_liees)!.options_liees!;
    expect(liees).toEqual(['-skipStartScreen', '-modded']);
    const r = elementsOptionsLiees(liees, propositionsDe(cyberpunk));
    expect(r.elements.map((e) => [e.valeur, e.coche])).toEqual([
      ['-skipStartScreen', true],
      ['-modded', false],
    ]);
    expect(r.elements[0].libelle).toBe('Ce mod demande aussi l’option -skipStartScreen au lancement (Passer l\'écran de démarrage)');
    expect(r.proposees).toEqual(['-skipStartScreen', '-modded']);
    // Une copie Epic : aucune case, la phrase.
    const epic = elementsOptionsLiees(liees, propositionsDe(cyberpunk, ['pas_pour_ta_copie', 'pas_pour_ta_copie'], { phrase: 'Epic Games ne permet pas à Frogtend d’ajouter une option à ce jeu.' }));
    expect(epic.elements.every((e) => e.coche === null && e.libelle.endsWith('le mod sera posé, mais l’option ne pourra pas être ajoutée.'))).toBe(true);
    expect(epic.elements[0].detail).toContain('Epic Games');
    expect(epic.proposees).toEqual([]);
    // Firehouse injoignable, ou option non servie : la même phrase, sans titre ; une posée : « elle y est déjà ».
    expect(elementsOptionsLiees(['-x'], null).elements[0].libelle).toBe('Ce mod demande aussi l’option -x au lancement : le mod sera posé, mais l’option ne pourra pas être ajoutée.');
    expect(elementsOptionsLiees(['-SKIPSTARTSCREEN'], propositionsDe(cyberpunk, ['posee'])).elements[0]).toMatchObject({ coche: null, libelle: expect.stringContaining('elle y est déjà') });
    // Doublons (sans la casse) et entrées vides laissés.
    expect(elementsOptionsLiees(['-modded', '-MODDED', ''], propositionsDe(cyberpunk)).elements).toHaveLength(1);
  });
});
