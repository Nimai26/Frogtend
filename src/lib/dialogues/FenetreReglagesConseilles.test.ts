// ZR2 (contrat 1.76, ✅ Seb 22/12) : la fenêtre maison « 🔧 Réglages conseillés » — chaque ligne (titre, pourquoi,
// effets, conseil, source en mots, état), le focus d'arrivée sur « Fermer », UN accord à cases (conseillé pré-coché,
// focus sur « Annuler »), « ↩ Remettre comme avant » (celui d'un autre : une question), les phrases du bilan, Firehouse
// injoignable, le fichier abîmé. Au canapé : la même fenêtre (aucune saisie).
import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import { tick } from 'svelte';
import Dialogues from './Dialogues.svelte';
import { pile, reglagesConseilles } from './fenetres.svelte';
import { PHRASE_ABIME, PHRASE_INJOIGNABLE, PHRASE_JETON, QUESTION_DE_COTE } from '$lib/ludotheque/reglagesConseilles';
import type { BilanReglages, EtatReglage, PropositionReglage, ReglagesConseilles } from '$lib/api';

Element.prototype.scrollIntoView ??= () => {};

afterEach(() => {
  cleanup();
  pile.dialogues = [];
  pile.toasts = [];
  document.body.innerHTML = '';
});

async function attendre() {
  for (let k = 0; k < 4; k++) {
    await Promise.resolve();
    await tick();
  }
}

const reglage = (cle: string, etat: EtatReglage, x: Partial<PropositionReglage> = {}): PropositionReglage => ({
  cle_reglage: cle,
  titre_fr: cle === 'intro' ? "Passer les vidéos d'introduction" : 'Ne pas mettre en pause',
  pourquoi_fr: 'Le jeu va directement au menu.',
  effets_fr: cle === 'pause' ? ['Penser à mettre en pause avant de partir.'] : [],
  conseille: cle === 'intro',
  verifie_sur: null,
  source_nom: 'PCGamingWiki',
  revision: 2,
  etat,
  motif: null,
  lignes: [
    { fichier: 'Skyrim.ini', lieu: 'Mes documents ▸ My Games ▸ Skyrim Special Edition', section: 'General', cle: 'sIntroSequence', valeur: '0', actuelle: '1', fichier_present: true, dossier_present: true, documents: true, probleme: null },
  ],
  posee_le: etat === 'posee' ? '1797000000' : null,
  auteur: null,
  de_moi: true,
  plus_servi: false,
  mise_a_jour: false,
  ...x,
});
const reglages = (p: PropositionReglage[], x: Partial<ReglagesConseilles> = {}): ReglagesConseilles => ({
  propositions: p,
  anti_triche: null,
  abime: false,
  bilan: null,
  injoignable: false,
  jeton_refuse: false,
  motif_injoignable: null,
  ...x,
});
const bilan = (x: Partial<BilanReglages>): BilanReglages => ({ posees: 0, refusees: 0, ecartees: 0, remises: 0, laissees: 0, changees: 0, impossibles: 0, gardees_mod: 0, ...x });

function ouvrir(
  r: ReglagesConseilles | null,
  o: {
    injoignable?: boolean;
    canape?: boolean;
    apres?: ReglagesConseilles;
    poser?: () => Promise<ReglagesConseilles | undefined>;
    retirer?: () => Promise<ReglagesConseilles | undefined>;
    relire?: () => Promise<ReglagesConseilles | null>;
    mettreDeCote?: () => Promise<ReglagesConseilles | null>;
  } = {},
) {
  const poser = vi.fn(o.poser ?? (async () => o.apres ?? r ?? undefined));
  const retirer = vi.fn(o.retirer ?? (async () => o.apres ?? r ?? undefined));
  const relire = vi.fn(o.relire ?? (async () => o.apres ?? r));
  const mettreDeCote = vi.fn(o.mettreDeCote ?? (async () => o.apres ?? r));
  const fin = reglagesConseilles('🔧 Réglages conseillés de « Skyrim »', { reglages: r, injoignable: o.injoignable, titreJeu: 'Skyrim', canape: o.canape, poser, retirer, relire, mettreDeCote });
  return { poser, retirer, relire, mettreDeCote, fin };
}

describe('la fenêtre', () => {
  it('chaque ligne : titre, pourquoi, effets TOUJOURS visibles, conseil et source en mots, état ; focus d’arrivée sur « Fermer »', async () => {
    render(Dialogues);
    ouvrir(reglages([reglage('intro', 'a_proposer'), reglage('pause', 'a_proposer'), reglage('autre', 'pas_pour_ta_copie', { motif: 'Firehouse' })]));
    await tick();
    expect(screen.getByText("Passer les vidéos d'introduction")).toBeTruthy();
    expect(screen.getByText('⚠ Penser à mettre en pause avant de partir.')).toBeTruthy();
    expect(screen.getByText('⭐ conseillé · source : PCGamingWiki')).toBeTruthy();
    expect(screen.getAllByText('au choix · source : PCGamingWiki')).toHaveLength(2);
    // Une ligne pas pour cette copie : estompée (classe du thème), le motif en mots, rien de focalisable.
    const grise = document.querySelector('[data-reglage="autre"]')!;
    expect(grise.classList.contains('grisee')).toBe(true);
    expect(grise.textContent).toContain('Pas pour ta copie (Firehouse)');
    expect(grise.querySelector('button')).toBeNull();
    expect(document.activeElement?.hasAttribute('data-fermer-reglages')).toBe(true);
    // Jamais de bouton natif désactivé ni de chemin C:\.
    expect(document.querySelector('button[disabled]')).toBeNull();
    expect(document.body.textContent).not.toMatch(/[A-Z]:\\/);
  });

  it('« ✅ Appliquer des réglages… » : UN accord à cases, conseillé pré-coché, focus sur « Annuler », « Mes documents » dit ; le oui pose, la liste relue et le bilan dit', async () => {
    render(Dialogues);
    const apres = reglages([reglage('intro', 'posee'), reglage('pause', 'refusee')], { bilan: bilan({ posees: 1, refusees: 1 }) });
    const { poser } = ouvrir(reglages([reglage('intro', 'a_proposer'), reglage('pause', 'a_proposer')], { anti_triche: '⚠ Ce jeu a un anti-triche (BattlEye) : …' }), { apres });
    await tick();
    await fireEvent.click(screen.getByRole('button', { name: '✅ Appliquer des réglages…' }));
    await attendre();
    expect(pile.dialogues).toHaveLength(2);
    expect(pile.dialogues.at(-1)!.sorte).toBe('accord');
    expect(screen.getByRole('group', { name: 'Les réglages à appliquer' })).toBeTruthy();
    expect(screen.getByText(/anti-triche \(BattlEye\)/)).toBeTruthy();
    expect(screen.getByText(/tout ce compte Windows/)).toBeTruthy();
    expect(screen.getAllByRole('checkbox').map((c) => c.getAttribute('aria-checked'))).toEqual(['true', 'false']);
    expect(document.activeElement?.textContent?.trim()).toBe('Annuler');
    await fireEvent.click(screen.getByRole('button', { name: '✅ Appliquer' }));
    await attendre();
    expect(poser).toHaveBeenCalledWith(
      [
        ['intro', 2],
        ['pause', 2],
      ],
      ['intro'],
    );
    expect(pile.dialogues).toHaveLength(1);
    expect(document.querySelector('[data-reglage="intro"]')!.textContent).toContain('✅ appliqué');
    expect(screen.getByText('✅ 1 réglage appliqué. 1 réglage laissé de côté : il ne sera reproposé que s’il change.')).toBeTruthy();
  });

  it('Annuler l’accord : rien n’est posé ; l’abri annulé (`undefined`) : rien ne change', async () => {
    render(Dialogues);
    const { poser } = ouvrir(reglages([reglage('intro', 'a_proposer')]), { canape: true, poser: async () => undefined });
    await tick();
    await fireEvent.click(screen.getByRole('button', { name: '✅ Appliquer des réglages…' }));
    await attendre();
    await fireEvent.click(screen.getByRole('button', { name: 'Annuler' }));
    await attendre();
    expect(poser).not.toHaveBeenCalled();
    expect(document.activeElement?.hasAttribute('data-appliquer-reglages')).toBe(true);
    await fireEvent.click(screen.getByRole('button', { name: '✅ Appliquer des réglages…' }));
    await attendre();
    await fireEvent.click(screen.getByRole('button', { name: '✅ Appliquer' }));
    await attendre();
    expect(poser).toHaveBeenCalledTimes(1);
    expect(document.querySelector('[data-reglage="intro"]')!.textContent).not.toContain('appliqué');
  });

  it('« ↩ Remettre comme avant » : le mien sans question ; le bilan dit les lignes changées depuis', async () => {
    render(Dialogues);
    const apres = reglages([reglage('intro', 'refusee')], { bilan: bilan({ laissees: 1 }) });
    const { retirer } = ouvrir(reglages([reglage('intro', 'change_depuis')]), { apres });
    await tick();
    await fireEvent.click(screen.getByRole('button', { name: /Remettre comme avant/ }));
    await attendre();
    expect(retirer).toHaveBeenCalledWith('intro');
    expect(screen.getByText('1 ligne avait changé depuis : Frogtend n’y a pas touché.')).toBeTruthy();
  });

  it('celui d’un autre profil : une question en danger d’abord (« Annuler » : rien ne part)', async () => {
    render(Dialogues);
    const { retirer } = ouvrir(reglages([reglage('intro', 'posee', { de_moi: false, auteur: 'Léa' })]));
    await tick();
    await fireEvent.click(screen.getByRole('button', { name: /Remettre comme avant/ }));
    await attendre();
    expect(pile.dialogues.at(-1)!.sorte).toBe('confirmer');
    expect(screen.getByText(/appliqué par Léa \? Il vaut pour tout ce compte Windows/)).toBeTruthy();
    await fireEvent.click(screen.getByRole('button', { name: 'Annuler' }));
    await attendre();
    expect(retirer).not.toHaveBeenCalled();
  });

  it('Firehouse injoignable : la phrase discrète ; le fichier abîmé : la phrase, ni « Appliquer » ni retrait possible', async () => {
    render(Dialogues);
    ouvrir(null, { injoignable: true });
    await tick();
    expect(screen.getByText(PHRASE_INJOIGNABLE)).toBeTruthy();
    cleanup();
    pile.dialogues = [];
    render(Dialogues);
    const { retirer } = ouvrir(reglages([reglage('intro', 'posee'), reglage('pause', 'a_proposer')], { abime: true }));
    await tick();
    expect(screen.getByText(PHRASE_ABIME)).toBeTruthy();
    expect(screen.queryByRole('button', { name: '✅ Appliquer des réglages…' })).toBeNull();
    const b = screen.getByRole('button', { name: /Remettre comme avant/ });
    expect(b.getAttribute('aria-disabled')).toBe('true');
    await fireEvent.click(b);
    await attendre();
    expect(retirer).not.toHaveBeenCalled();
  });

  it('« Fermer » et Échap ferment la fenêtre', async () => {
    render(Dialogues);
    const { fin } = ouvrir(reglages([]));
    await tick();
    await fireEvent.click(screen.getByRole('button', { name: 'Fermer' }));
    expect(await fin).toBeNull();
    const deux = ouvrir(reglages([]));
    await tick();
    await fireEvent.keyDown(window, { key: 'Escape' });
    expect(await deux.fin).toBeNull();
  });

  it('Firehouse muet : la phrase, et les réglages appliqués restent listés avec « ↩ Remettre comme avant » (sans « plus conseillé ») ; jeton refusé : sa phrase', async () => {
    render(Dialogues);
    const { retirer } = ouvrir(reglages([reglage('intro', 'posee', { plus_servi: true })], { injoignable: true }), { injoignable: true });
    await tick();
    expect(screen.getByText(PHRASE_INJOIGNABLE)).toBeTruthy();
    expect(document.querySelector('[data-reglage="intro"]')!.textContent).not.toContain('plus conseillé');
    await fireEvent.click(screen.getByRole('button', { name: /Remettre comme avant/ }));
    await attendre();
    expect(retirer).toHaveBeenCalledWith('intro');
    cleanup();
    pile.dialogues = [];
    render(Dialogues);
    ouvrir(reglages([], { injoignable: true, jeton_refuse: true }), { injoignable: true });
    await tick();
    expect(screen.getByText(PHRASE_JETON)).toBeTruthy();
    expect(screen.queryByText('Aucun réglage conseillé pour ce jeu.')).toBeNull();
  });

  it('un réglage plus servi par Firehouse (qui répond) : « plus conseillé » ; une version plus récente : la mention', async () => {
    render(Dialogues);
    ouvrir(reglages([reglage('intro', 'posee', { plus_servi: true }), reglage('pause', 'posee', { mise_a_jour: true })]));
    await tick();
    expect(document.querySelector('[data-reglage="intro"]')!.textContent).toContain('plus conseillé par Firehouse');
    expect(document.querySelector('[data-reglage="pause"]')!.textContent).toContain('Firehouse a mis à jour ce réglage');
  });

  it('un retrait qui échoue : le refus dit, et la liste RELUE', async () => {
    render(Dialogues);
    const relue = reglages([reglage('intro', 'change_depuis')]);
    const { relire } = ouvrir(reglages([reglage('intro', 'posee')]), {
      retirer: async () => Promise.reject({ sorte: 'refus', motif: 'Un fichier de réglages de ce jeu a changé pendant le retrait.' }),
      relire: async () => relue,
    });
    await tick();
    await fireEvent.click(screen.getByRole('button', { name: /Remettre comme avant/ }));
    await attendre();
    expect(relire).toHaveBeenCalled();
    expect(document.querySelector('[data-reglage="intro"]')!.textContent).toContain('changé depuis');
  });

  it('pendant une pose, Échap et « Fermer » ne ferment pas la fenêtre (son bilan doit être lu)', async () => {
    render(Dialogues);
    let finir: (r: ReglagesConseilles) => void = () => {};
    const apres = reglages([reglage('intro', 'posee')], { bilan: bilan({ posees: 1 }) });
    ouvrir(reglages([reglage('intro', 'a_proposer')]), { poser: () => new Promise((r) => (finir = r)) });
    await tick();
    await fireEvent.click(screen.getByRole('button', { name: '✅ Appliquer des réglages…' }));
    await attendre();
    await fireEvent.click(screen.getByRole('button', { name: '✅ Appliquer' }));
    await attendre();
    await fireEvent.keyDown(window, { key: 'Escape' });
    await fireEvent.click(screen.getByRole('button', { name: 'Fermer' }));
    await attendre();
    expect(pile.dialogues).toHaveLength(1);
    expect(screen.getByRole('button', { name: 'Fermer' }).getAttribute('aria-disabled')).toBe('true');
    finir(apres);
    await attendre();
    expect(screen.getByText('✅ 1 réglage appliqué.')).toBeTruthy();
    await fireEvent.click(screen.getByRole('button', { name: 'Fermer' }));
    expect(pile.dialogues).toHaveLength(0);
  });

  it('le fichier abîmé : « 🗂 Mettre ce fichier de côté », après une question en danger', async () => {
    render(Dialogues);
    const { mettreDeCote } = ouvrir(reglages([reglage('intro', 'posee')], { abime: true }), { apres: reglages([]) });
    await tick();
    await fireEvent.click(screen.getByRole('button', { name: '🗂 Mettre ce fichier de côté' }));
    await attendre();
    expect(screen.getByText(QUESTION_DE_COTE)).toBeTruthy();
    await fireEvent.click(screen.getByRole('button', { name: 'Annuler' }));
    await attendre();
    expect(mettreDeCote).not.toHaveBeenCalled();
    await fireEvent.click(screen.getByRole('button', { name: '🗂 Mettre ce fichier de côté' }));
    await attendre();
    await fireEvent.click(screen.getAllByRole('button', { name: '🗂 Mettre ce fichier de côté' }).at(-1)!);
    await attendre();
    expect(mettreDeCote).toHaveBeenCalledTimes(1);
    expect(screen.queryByText(PHRASE_ABIME)).toBeNull();
  });

  it('une mise de côté qui échoue : le refus dit, et la liste relue', async () => {
    render(Dialogues);
    const { relire } = ouvrir(reglages([reglage('intro', 'posee')], { abime: true }), {
      mettreDeCote: async () => Promise.reject({ sorte: 'disque', motif: 'Le fichier abîmé n’a pas pu être mis de côté : réessaie dans un instant.' }),
      relire: async () => reglages([reglage('intro', 'posee')]),
    });
    await tick();
    await fireEvent.click(screen.getByRole('button', { name: '🗂 Mettre ce fichier de côté' }));
    await attendre();
    await fireEvent.click(screen.getAllByRole('button', { name: '🗂 Mettre ce fichier de côté' }).at(-1)!);
    await attendre();
    expect(relire).toHaveBeenCalled();
    expect(screen.getByRole('alert').textContent).toContain('pas pu être mis de côté');
    expect(screen.queryByText(PHRASE_ABIME)).toBeNull();
  });
});
