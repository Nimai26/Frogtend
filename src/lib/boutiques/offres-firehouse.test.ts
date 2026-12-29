// 0.286.0 (contrat 1.81) : la liste des jeux offerts vient de Firehouse ; ce que la page en montre (purs).
import { describe, expect, it } from 'vitest';
import type { OffreGratuite } from '$lib/api';
import { issuePsPlus, jeuxDuMoisPsPlus, messagePsPlus, offresEpicAVenir, offresGog, phraseDateOffre, phraseListeDu } from './gratuits.svelte';

const offre = (o: Partial<OffreGratuite>): OffreGratuite => ({
  boutique: 'epic',
  titre: 'X',
  ids: { epic_slug: null, epic_namespace: null, gog_slug: null, ps_concept_id: null },
  url: null,
  debut: null,
  fin: null,
  fin_approx: false,
  jaquette: null,
  type: 'jeu',
  recuperation: 'compte',
  boutique_cible: null,
  abonnement: null,
  plateformes: [],
  a_venir: false,
  coffre: false,
  ...o,
});

describe('les offres de Firehouse', () => {
  it('Epic à venir et mystère à part ; PS Plus essential en cours ; GOG en cours', () => {
    const l = [
      offre({ titre: 'En cours' }),
      offre({ titre: 'Mystère', type: 'mystere', a_venir: true }),
      offre({ titre: 'Demain', a_venir: true }),
      offre({ boutique: 'psplus', titre: 'Mois', abonnement: 'essential' }),
      offre({ boutique: 'psplus', titre: 'Extra', abonnement: 'extra' }),
      offre({ boutique: 'psplus', titre: 'Bientôt', abonnement: 'essential', a_venir: true }),
      offre({ boutique: 'gog', titre: 'GOG' }),
    ];
    expect(offresEpicAVenir(l).map((o) => o.titre)).toEqual(['Mystère', 'Demain']);
    expect(jeuxDuMoisPsPlus(l).map((o) => o.titre)).toEqual(['Mois']);
    expect(offresGog(l).map((o) => o.titre)).toEqual(['GOG']);
  });

  it('la date : « jusqu’au », « environ » si approchée, « à partir du » à venir', () => {
    expect(phraseDateOffre(offre({ fin: '2027-01-05T10:00:00Z', fin_approx: true }))).toBe('jusqu’au 5 janvier environ');
    expect(phraseDateOffre(offre({ fin: '2026-12-30T16:00:00Z' }))).toBe('jusqu’au 30 décembre');
    expect(phraseDateOffre(offre({ a_venir: true, debut: '2026-12-30T16:00:00Z' }))).toBe('à partir du 30 décembre');
    expect(phraseDateOffre(offre({}))).toBe('');
  });

  it('« liste du <date> » seulement quand la dernière lecture a échoué', () => {
    const v = { offres: [], releve_le: null, recue_le: 1798564680, echec: true, sources: {} };
    expect(phraseListeDu(v)).toMatch(/^Liste du 29 décembre à \d\d:\d\d/);
    expect(phraseListeDu({ ...v, echec: false })).toBeNull();
    expect(phraseListeDu(null)).toBeNull();
  });

  it('PS Plus sans jeu du mois : dit, et aucune page montrée', () => {
    expect(issuePsPlus({ etat: 'aucun' })).toBe('fait');
    expect(messagePsPlus({ etat: 'aucun' }).texte).toContain('aucun jeu du mois');
  });
});

describe('0.286.0, relecture de sécurité : les cas de la liste', async () => {
  const { phraseListeEpic, sourcesEnPanne } = await import('./gratuits.svelte');
  const v = { offres: [], releve_le: null, recue_le: 1, echec: false, sources: {} as Record<string, { ok: boolean; erreur: string | null; releve_le: string | null }> };

  it('lue mais sans jeu Epic : normal ; jeton, route absente, hors ligne : chacun son message', () => {
    expect(phraseListeEpic(2, v, null)).toBeNull();
    expect(phraseListeEpic(0, v, null)).toBe('Pas de jeu offert Epic en ce moment.');
    expect(phraseListeEpic(0, null, { sorte: 'jeton_refuse', motif: 'Firehouse refuse le jeton de ce profil.' })).toBe('🔑 Firehouse refuse le jeton de ce profil.');
    expect(phraseListeEpic(0, null, { sorte: 'refus', motif: 'Accès refusé.' })).toContain('Firehouse refuse cette liste');
    expect(phraseListeEpic(0, null, { sorte: 'introuvable', motif: 'x' })).toBe('Firehouse ne propose pas encore cette liste.');
    expect(phraseListeEpic(0, null, { sorte: 'reseau', motif: 'x' })).toContain('aucune liste n’a encore été reçue');
    expect(phraseListeEpic(0, null, { sorte: 'serveur', motif: 'Firehouse est occupé.' })).toContain('Firehouse est occupé.');
  });

  it('une source en panne avec un relevé ancien se dit ; une jamais relevée, non', () => {
    const sources = {
      epic: { ok: false, erreur: 'délai', releve_le: '2026-12-28T16:00:00Z' },
      gog: { ok: true, erreur: null, releve_le: '2026-12-29T16:00:00Z' },
      prime: { ok: false, erreur: 'jamais relevé', releve_le: null },
    };
    expect(sourcesEnPanne({ ...v, sources })).toEqual(['⚠ Liste Epic du 28 décembre (Firehouse n’a pas pu la relire depuis).']);
    expect(sourcesEnPanne(null)).toEqual([]);
  });

  it('une fin nulle ou illisible ne donne jamais « Invalid Date »', () => {
    expect(phraseDateOffre(offre({ fin: null }))).toBe('');
    expect(phraseDateOffre(offre({ fin: 'pas une date' }))).toBe('');
    expect(phraseDateOffre(offre({ a_venir: true, debut: 'x', fin: null }))).toBe('');
  });
});
