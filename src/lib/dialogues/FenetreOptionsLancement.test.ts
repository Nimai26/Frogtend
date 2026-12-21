// ZR1-d/e (✅ Seb 18/12) : la fenêtre maison « ⌨ Options de lancement » — la liste et « 🗑 Retirer » par ligne, le
// focus jamais perdu (ligne voisine, sinon le bouton suivant), le motif en tête, le mode avancé (champ ou phrase), la
// règle dite AVANT l'envoi, l'anti-triche dit avant d'ajouter, le canapé (le clavier à la manette). Relecture du 18/12 :
// focus d'arrivée jamais sur « 🗑 Retirer » (U1), question avant de retirer l'option d'un autre (U2), phrase d'intro
// (U4), fichier abîmé mis de côté (L1), options gardées si le jeu est retiré (L7).
import { afterEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import { tick } from 'svelte';
import Dialogues from './Dialogues.svelte';
import { optionsLancement, pile } from './fenetres.svelte';
import { PHRASE_GARDEES, PHRASE_INTRO, PHRASE_PROPOSITIONS_INJOIGNABLES } from '$lib/ludotheque/optionsLancement';
import type { EtatProposition, ListeOptionsLancement, OptionLancement, PropositionsLancement } from '$lib/api';
import cyberpunk from '../../../fixtures/contrat174/recherche-cyberpunk.json';

Element.prototype.scrollIntoView ??= () => {};

afterEach(() => {
  cleanup();
  pile.dialogues = [];
  pile.toasts = [];
  document.body.innerHTML = '';
});

const option = (valeur: string, x: Partial<OptionLancement> = {}): OptionLancement => ({ valeur, origine: 'personne', auteur: 'Seb', de_moi: true, date: '1797000000', valide: true, ...x });
const liste = (x: Partial<ListeOptionsLancement> = {}): ListeOptionsLancement => ({ options: [], applicable: true, motif: null, mode_avance: true, abime: false, max: 8, longueur_max: 64, ...x });

/** Laisse passer les promesses et le rendu. */
async function attendre() {
  for (let k = 0; k < 4; k++) {
    await Promise.resolve();
    await tick();
  }
}

function ouvrir(
  l: ListeOptionsLancement,
  o: {
    canape?: boolean;
    antiTriche?: string | null;
    retirer?: (v: string) => Promise<ListeOptionsLancement>;
    ajouter?: (v: string) => Promise<ListeOptionsLancement>;
    repartir?: () => Promise<ListeOptionsLancement>;
  } = {},
) {
  const retirer = vi.fn(o.retirer ?? (async () => l));
  const ajouter = vi.fn(o.ajouter ?? (async () => l));
  const repartir = vi.fn(o.repartir ?? (async () => l));
  const fin = optionsLancement('⌨ Options de lancement de « Dune »', { liste: l, canape: o.canape, antiTriche: o.antiTriche ?? null, retirer, ajouter, repartir });
  return { retirer, ajouter, repartir, fin };
}

describe('la liste', () => {
  it('montre chaque option, qui l’a posée et quand, avec « 🗑 Retirer » ; une option non sûre est signalée', async () => {
    render(Dialogues);
    ouvrir(liste({ options: [option('-nomovies'), option('-dx11', { de_moi: false, auteur: 'Léa' }), option('-x', { origine: 'frogtend', auteur: null, de_moi: false }), option('a b', { valide: false })] }));
    await tick();
    expect(screen.getByText('-nomovies')).toBeTruthy();
    expect(screen.getAllByText(/posée par toi, le \d\d\/\d\d\/\d{4}/)).toHaveLength(2);
    expect(screen.getByText(/posée par Léa/)).toBeTruthy();
    expect(screen.getByText(/posée par Frogtend/)).toBeTruthy();
    expect(screen.getByText(/pas sûre : ignorée au lancement/)).toBeTruthy();
    expect(screen.getAllByRole('button', { name: /Retirer l’option/ })).toHaveLength(4);
    // Au bureau, mode avancé allumé : le focus va au champ.
    expect(document.activeElement?.hasAttribute('data-champ-option')).toBe(true);
  });

  it('« Fermer » et Échap ferment la fenêtre', async () => {
    render(Dialogues);
    const { fin } = ouvrir(liste());
    await tick();
    await fireEvent.click(screen.getByRole('button', { name: 'Fermer' }));
    expect(await fin).toBeNull();
    const deux = ouvrir(liste());
    await tick();
    await fireEvent.keyDown(window, { key: 'Escape' });
    expect(await deux.fin).toBeNull();
  });
});

describe('retirer : le focus n’est jamais perdu', () => {
  it('après un retrait, la ligne voisine ; la dernière retirée, le bouton suivant (« Fermer », mode avancé éteint)', async () => {
    render(Dialogues);
    let reste = [option('-a'), option('-b'), option('-c')];
    const retirer = async (v: string) => {
      reste = reste.filter((o) => o.valeur !== v);
      return liste({ options: reste, mode_avance: false });
    };
    const { retirer: r } = ouvrir(liste({ options: reste, mode_avance: false }), { retirer });
    await tick();
    // U1 : mode avancé éteint, rien à ajouter : le focus d'office sur « Fermer », JAMAIS sur « 🗑 Retirer ».
    expect(document.activeElement?.textContent?.trim()).toBe('Fermer');
    await fireEvent.click(screen.getAllByRole('button', { name: /Retirer l’option/ })[1]);
    await attendre();
    expect(r).toHaveBeenCalledWith('-b');
    expect(screen.queryByText('-b')).toBeNull();
    expect(document.activeElement?.getAttribute('data-option-retirer'), 'la ligne qui a pris sa place (-c)').toBe('1');
    await fireEvent.click(screen.getAllByRole('button', { name: /Retirer l’option/ })[1]);
    await attendre();
    expect(document.activeElement?.getAttribute('data-option-retirer'), 'la précédente').toBe('0');
    await fireEvent.click(screen.getAllByRole('button', { name: /Retirer l’option/ })[0]);
    await attendre();
    expect(screen.getByText('Aucune option de lancement pour ce jeu.')).toBeTruthy();
    expect(document.activeElement?.textContent?.trim()).toBe('Fermer');
  });

  it('la dernière retirée en mode avancé : le focus va au champ ; un refus du cœur est dit', async () => {
    render(Dialogues);
    const { retirer } = ouvrir(liste({ options: [option('-a')] }), { retirer: async () => liste() });
    await tick();
    await fireEvent.click(screen.getByRole('button', { name: /Retirer l’option -a/ }));
    await attendre();
    expect(retirer).toHaveBeenCalledWith('-a');
    expect(document.activeElement?.hasAttribute('data-champ-option')).toBe(true);
    pile.dialogues = [];
    await tick();
    ouvrir(liste({ options: [option('-a')] }), { retirer: async () => Promise.reject({ sorte: 'refus', motif: 'Cette option n’est plus là : la liste a été relue.' }) });
    await tick();
    await fireEvent.click(screen.getByRole('button', { name: /Retirer l’option -a/ }));
    await attendre();
    expect(screen.getByRole('alert').textContent).toContain('n’est plus là');
  });
});

describe('ajouter (mode avancé)', () => {
  it('une option non sûre est dite AVANT l’envoi (rien ne part) ; une bonne part, le champ se vide', async () => {
    render(Dialogues);
    const { ajouter } = ouvrir(liste(), { ajouter: async (v) => liste({ options: [option(v)] }) });
    await tick();
    const champ = document.querySelector<HTMLInputElement>('[data-champ-option]')!;
    await fireEvent.input(champ, { target: { value: '-a b' } });
    expect(screen.getByText(/ne contient pas d’espace/)).toBeTruthy();
    await fireEvent.click(screen.getByRole('button', { name: '➕ Ajouter' }));
    expect(ajouter).not.toHaveBeenCalled();
    // Dite UNE fois (sous le champ), jamais recopiée en alerte.
    expect(screen.getAllByText(/ne contient pas d’espace/)).toHaveLength(1);
    expect(screen.queryByRole('alert')).toBeNull();
    await fireEvent.input(champ, { target: { value: ' -nomovies ' } });
    await fireEvent.keyDown(champ, { key: 'Enter' });
    await attendre();
    expect(ajouter).toHaveBeenCalledWith('-nomovies');
    expect(screen.getByText('-nomovies')).toBeTruthy();
    expect(champ.value).toBe('');
    expect(document.activeElement).toBe(champ);
    expect(pile.dialogues).toHaveLength(1);
  });

  it('un refus du cœur est dit dans la fenêtre, qui reste ouverte', async () => {
    render(Dialogues);
    ouvrir(liste(), { ajouter: async () => Promise.reject({ sorte: 'refus', motif: 'Pour ajouter tes propres options, allume 🧪 Mode avancé dans tes réglages.' }) });
    await tick();
    const champ = document.querySelector<HTMLInputElement>('[data-champ-option]')!;
    await fireEvent.input(champ, { target: { value: '-x' } });
    await fireEvent.click(screen.getByRole('button', { name: '➕ Ajouter' }));
    await attendre();
    expect(screen.getByRole('alert').textContent).toContain('Mode avancé');
    expect(pile.dialogues).toHaveLength(1);
    // Le refus s'efface dès qu'on retape.
    await fireEvent.input(champ, { target: { value: '-xy' } });
    expect(screen.queryByRole('alert')).toBeNull();
  });

  it('l’anti-triche connu est dit avant d’ajouter, sans bloquer', async () => {
    render(Dialogues);
    ouvrir(liste(), { antiTriche: '⚠ Ce jeu est protégé contre la triche (BattlEye) : …' });
    await tick();
    expect(screen.getByRole('note').textContent).toContain('BattlEye');
    expect(document.querySelector('[data-champ-option]')).toBeTruthy();
  });

  it('mode avancé éteint : pas de champ, la phrase qui dit où l’allumer', async () => {
    render(Dialogues);
    ouvrir(liste({ mode_avance: false }));
    await tick();
    expect(document.querySelector('[data-champ-option]')).toBeNull();
    expect(screen.getByText('Pour ajouter tes propres options, allume 🧪 Mode avancé dans ⚙ Réglages ▸ 👤 Mon profil.')).toBeTruthy();
  });

  it('non applicable : le motif en tête, pas de champ (même mode avancé allumé)', async () => {
    render(Dialogues);
    ouvrir(liste({ applicable: false, motif: 'Epic Games ne permet pas à Frogtend d’ajouter une option à ce jeu.' }));
    await tick();
    expect(screen.getByText('Epic Games ne permet pas à Frogtend d’ajouter une option à ce jeu.')).toBeTruthy();
    expect(document.querySelector('[data-champ-option]')).toBeNull();
    expect(screen.queryByText(/Mode avancé/)).toBeNull();
  });

  it('U1 + S3 : au canapé, le focus d’arrivée sur « ⌨ Écrire à la manette » (jamais une ligne ni le champ vide) ; le clavier étendu tape l’option, qui part', async () => {
    render(Dialogues);
    const { ajouter } = ouvrir(liste({ options: [option('-a')] }), { canape: true, ajouter: async (v) => liste({ options: [option('-a'), option(v)] }) });
    await tick();
    expect(document.activeElement?.hasAttribute('data-ecrire-option')).toBe(true);
    expect(screen.queryByText(/passe au bureau/)).toBeNull();
    await fireEvent.click(screen.getByRole('button', { name: '⌨ Écrire à la manette' }));
    await tick();
    const clavier = pile.dialogues.at(-1)!;
    expect(clavier.sorte).toBe('clavier');
    expect(clavier.sorte === 'clavier' && clavier.etendu && clavier.max).toBe(64);
    for (const n of ['tiret', 'Majuscules', 'd', 'x', 'Majuscules', '1', '1']) await fireEvent.click(screen.getByRole('button', { name: n === 'd' || n === 'x' ? n.toUpperCase() : n }));
    await fireEvent.click(screen.getByRole('button', { name: 'Ajouter' }));
    await attendre();
    expect(ajouter).toHaveBeenCalledWith('-DX11');
    expect(screen.getByText('-DX11')).toBeTruthy();
    expect(document.activeElement?.hasAttribute('data-ecrire-option')).toBe(true);
  });

  it('S3 : au canapé, une option tapée non sûre est dite, rien ne part', async () => {
    render(Dialogues);
    const { ajouter } = ouvrir(liste(), { canape: true });
    await tick();
    await fireEvent.click(screen.getByRole('button', { name: '⌨ Écrire à la manette' }));
    await tick();
    for (const n of ['a', 'Espace', 'b', 'Ajouter']) await fireEvent.click(screen.getByRole('button', { name: n }));
    await attendre();
    expect(ajouter).not.toHaveBeenCalled();
    expect(screen.getByRole('alert').textContent).toContain('espace');
  });

  it('U1 : au canapé sans pouvoir ajouter, le focus d’arrivée sur « Fermer »', async () => {
    render(Dialogues);
    ouvrir(liste({ options: [option('-a')], mode_avance: false }), { canape: true });
    await tick();
    expect(document.activeElement?.textContent?.trim()).toBe('Fermer');
    expect(screen.getByText('Pour ajouter tes propres options, allume 🧪 Mode avancé dans ⚙ Réglages ▸ 👤 Mon profil (au bureau).')).toBeTruthy();
  });
});

describe('relecture du 18/12', () => {
  it('U4 : la phrase sous le titre ; L7 : les options gardées si le jeu est retiré (seulement s’il y en a) ; « 🗑 Retirer » en bouton danger', async () => {
    render(Dialogues);
    ouvrir(liste());
    await tick();
    expect(screen.getByText(PHRASE_INTRO)).toBeTruthy();
    expect(screen.queryByText(PHRASE_GARDEES)).toBeNull();
    pile.dialogues = [];
    await tick();
    ouvrir(liste({ options: [option('-a')] }));
    await tick();
    expect(screen.getByText(PHRASE_GARDEES)).toBeTruthy();
    expect(screen.getByRole('button', { name: /Retirer l’option -a/ }).className).toContain('petit danger');
  });

  it('U2 : retirer l’option d’un autre demande d’abord (« Annuler » : rien ne part) ; la mienne, non', async () => {
    render(Dialogues);
    const { retirer } = ouvrir(liste({ options: [option('-x', { de_moi: false, auteur: 'Léa' }), option('-y', { origine: 'frogtend', auteur: null, de_moi: false }), option('-z')] }));
    await tick();
    await fireEvent.click(screen.getByRole('button', { name: /Retirer l’option -x/ }));
    await tick();
    expect(screen.getByText('Retirer « -x », posée par Léa ? Elle vaut pour tout ce PC.')).toBeTruthy();
    await fireEvent.click(screen.getByRole('button', { name: 'Annuler' }));
    await attendre();
    expect(retirer).not.toHaveBeenCalled();
    await fireEvent.click(screen.getByRole('button', { name: /Retirer l’option -y/ }));
    await tick();
    expect(screen.getByText(/posée par Frogtend \? .*ne la remettra pas/)).toBeTruthy();
    await fireEvent.click(screen.getAllByRole('button', { name: '🗑 Retirer' }).at(-1)!);
    await attendre();
    expect(retirer).toHaveBeenCalledWith('-y');
    retirer.mockClear();
    await fireEvent.click(screen.getByRole('button', { name: /Retirer l’option -z/ }));
    await attendre();
    expect(retirer).toHaveBeenCalledWith('-z');
    expect(pile.dialogues).toHaveLength(1);
  });

  it('L1 : un fichier abîmé — la phrase propre, et « Mettre le fichier abîmé de côté et repartir à neuf » (permis à tous)', async () => {
    render(Dialogues);
    const { repartir } = ouvrir(liste({ abime: true, mode_avance: false }), { repartir: async () => liste({ mode_avance: false }) });
    await tick();
    expect(screen.getByText(/abîmé : aucune option n’est appliquée/)).toBeTruthy();
    expect(screen.queryByText(/prochain ajout/)).toBeNull();
    await fireEvent.click(screen.getByRole('button', { name: /Mettre le fichier abîmé de côté et repartir à neuf/ }));
    await attendre();
    expect(repartir).toHaveBeenCalledTimes(1);
    expect(screen.queryByRole('button', { name: /repartir à neuf/ })).toBeNull();
    expect(document.activeElement?.textContent?.trim()).toBe('Fermer');
  });
});

// ZR1-f1 (✅ Seb 21/12) : la section « Proposées par Firehouse » et son accord unique, avec le relevé RÉEL de Cyberpunk
// 2077 (21/12, lecture seule).

function propositionsReelles(etats: EtatProposition[] = [], motifs: (string | null)[] = []): PropositionsLancement {
  return {
    propositions: cyberpunk.options_lancement.map((o, k) => ({
      argument: o.argument,
      titre_fr: o.titre_fr,
      pourquoi_fr: o.pourquoi_fr,
      effets_fr: [...o.effets_fr] as string[],
      conseille: o.conseille,
      boutiques: [...o.boutiques] as string[],
      version_jeu_min: o.version_jeu_min,
      version_jeu_max: o.version_jeu_max,
      source_nom: o.source.nom,
      source_url: o.source.url,
      revision: o.revision,
      etat: etats[k] ?? 'a_proposer',
      motif: motifs[k] ?? null,
      posee_le: null,
    })),
    phrase: null,
    version: null,
  };
}

function ouvrirAvecPropositions(l: ListeOptionsLancement, p: PropositionsLancement, o: { antiTricheAccord?: string | null; canape?: boolean; apres?: PropositionsLancement } = {}) {
  const poser = vi.fn(async (_m: string[], _c: string[]) => liste({ ...l, options: [option('-skipStartScreen', { origine: 'frogtend', auteur: null, de_moi: false, proposee_par_firehouse: true })] }));
  const relire = vi.fn(async () => o.apres ?? p);
  const fin = optionsLancement('⌨ Options de lancement de « Cyberpunk 2077 »', {
    liste: l,
    canape: o.canape,
    retirer: async () => l,
    ajouter: async () => l,
    repartir: async () => l,
    propositions: p,
    titreJeu: 'Cyberpunk 2077',
    antiTricheAccord: o.antiTricheAccord ?? null,
    poser,
    relirePropositions: relire,
  });
  return { poser, relire, fin };
}

describe('ZR1-f1 : proposées par Firehouse', () => {
  it('chaque ligne montre titre, pourquoi et effets TOUJOURS, l’argument en code et sa source, « ⭐ conseillée » / « au choix » en mots', async () => {
    render(Dialogues);
    const p = propositionsReelles();
    p.propositions[1].effets_fr = ['Perte du DLC « Rewards »'];
    ouvrirAvecPropositions(liste({ mode_avance: false }), p);
    await tick();
    expect(screen.getByRole('heading', { name: 'Proposées par Firehouse' })).toBeTruthy();
    expect(screen.getByText("Passer l'écran de démarrage")).toBeTruthy();
    expect(screen.getByText(/Vous arrivez directement au menu du jeu/)).toBeTruthy();
    expect(screen.getByText('⚠ Perte du DLC « Rewards »')).toBeTruthy();
    const ligne = document.querySelector('[data-proposition="-skipStartScreen"]')!;
    expect(ligne.querySelector('code')?.textContent).toBe('-skipStartScreen');
    expect(ligne.textContent).toContain('⭐ conseillée');
    expect(ligne.textContent).toContain('source : pcgamingwiki');
    expect(document.querySelector('[data-proposition="-modded"]')!.textContent).toContain('au choix');
    // Le focus d'arrivée ne tombe jamais sur « Ajouter au lancement… » (mode avancé éteint : « Fermer »).
    expect(document.activeElement?.textContent?.trim()).toBe('Fermer');
    expect(screen.getByText(PHRASE_INTRO)).toBeTruthy();
  });

  it('une ligne pas pour cette copie ou cette version : grisée (classe du thème), sans rien de focalisable, le motif en mots ; plus rien à ajouter : pas de bouton', async () => {
    render(Dialogues);
    ouvrirAvecPropositions(liste({ mode_avance: false }), propositionsReelles(['pas_pour_ta_copie', 'pas_pour_ta_version'], ['Epic Games', '1.2']));
    await tick();
    const skip = document.querySelector('[data-proposition="-skipStartScreen"]')!;
    expect(skip.classList.contains('grisee')).toBe(true);
    expect(skip.textContent).toContain('Pas pour ta copie (Epic Games)');
    expect(document.querySelector('[data-proposition="-modded"]')!.textContent).toContain('Pas pour ta version (1.2)');
    expect(skip.querySelector('button, [tabindex], a, input')).toBeNull();
    expect(screen.queryByRole('button', { name: /Ajouter au lancement/ })).toBeNull();
  });

  it('« ✅ Ajouter au lancement… » : UN SEUL accord à cases, conseillée pré-cochée, focus sur « Annuler », anti-triche dit ; le oui pose par le cœur, la liste et la section relues', async () => {
    render(Dialogues);
    const apres = propositionsReelles(['posee', 'refusee']);
    const { poser, relire } = ouvrirAvecPropositions(liste({ mode_avance: false }), propositionsReelles(), { antiTricheAccord: '⚠ Ce jeu est protégé contre la triche (BattlEye).', apres });
    await tick();
    await fireEvent.click(screen.getByRole('button', { name: '✅ Ajouter au lancement…' }));
    await attendre();
    expect(pile.dialogues).toHaveLength(2);
    const a = pile.dialogues.at(-1)!;
    expect(a.sorte).toBe('accord');
    expect(screen.getByText('Ajouter ces options au démarrage de « Cyberpunk 2077 » ? Tu pourras les retirer ici.')).toBeTruthy();
    expect(screen.getByText('⚠ Ce jeu est protégé contre la triche (BattlEye).')).toBeTruthy();
    const cases = screen.getAllByRole('checkbox');
    expect(cases.map((c) => c.getAttribute('aria-checked'))).toEqual(['true', 'false']);
    // Le focus d'office : « Annuler », jamais « Ajouter » ni une case.
    expect(document.activeElement?.textContent?.trim()).toBe('Annuler');
    await fireEvent.click(screen.getByRole('button', { name: '✅ Ajouter' }));
    await attendre();
    expect(poser).toHaveBeenCalledWith(['-skipStartScreen', '-modded'], ['-skipStartScreen']);
    expect(relire).toHaveBeenCalled();
    expect(pile.dialogues).toHaveLength(1);
    // La date une seule fois (« le JJ/MM » dans la parenthèse, jamais redite après).
    expect(screen.getByText(/^posée par Frogtend \(proposée par Firehouse, le \d\d\/\d\d\)$/)).toBeTruthy();
    expect(document.querySelector('[data-proposition="-skipStartScreen"]')!.textContent).toContain('✅ ajoutée au démarrage');
    expect(document.querySelector('[data-proposition="-modded"]')!.textContent).toContain('laissée de côté');
  });

  it('Annuler l’accord : rien n’est posé, le focus revient au bouton ; au canapé, même fenêtre', async () => {
    render(Dialogues);
    const { poser } = ouvrirAvecPropositions(liste({ mode_avance: false }), propositionsReelles(), { canape: true });
    await tick();
    await fireEvent.click(screen.getByRole('button', { name: '✅ Ajouter au lancement…' }));
    await attendre();
    await fireEvent.click(screen.getByRole('button', { name: 'Annuler' }));
    await attendre();
    expect(poser).not.toHaveBeenCalled();
    expect(pile.dialogues).toHaveLength(1);
    expect(document.activeElement?.hasAttribute('data-ajouter-proposees')).toBe(true);
  });

  it('relecture M4 : la section est nommée par son titre (aria-labelledby), sans aria-label en double', async () => {
    render(Dialogues);
    ouvrirAvecPropositions(liste({ mode_avance: false }), propositionsReelles());
    await tick();
    const section = document.querySelector('section.proposees')!;
    expect(section.hasAttribute('aria-label')).toBe(false);
    const titre = document.getElementById(section.getAttribute('aria-labelledby')!);
    expect(titre?.tagName).toBe('H3');
    expect(screen.getByRole('region', { name: 'Proposées par Firehouse' })).toBe(section);
  });

  it('relecture I3 : Firehouse ne répond pas — la phrase discrète, pas de section ; propositions lues sans rien : ni l’une ni l’autre', async () => {
    render(Dialogues);
    const l = liste({ mode_avance: false });
    optionsLancement('⌨ Options de lancement de « Cyberpunk 2077 »', { liste: l, retirer: async () => l, ajouter: async () => l, repartir: async () => l, propositions: null, propositionsInjoignables: true });
    await tick();
    expect(PHRASE_PROPOSITIONS_INJOIGNABLES).toBe('Firehouse ne répond pas : ses options proposées reviendront plus tard.');
    expect(screen.getByText(PHRASE_PROPOSITIONS_INJOIGNABLES).classList.contains('muted')).toBe(true);
    expect(screen.queryByRole('heading', { name: 'Proposées par Firehouse' })).toBeNull();
    cleanup();
    pile.dialogues.length = 0;
    render(Dialogues);
    optionsLancement('⌨ Options', { liste: l, retirer: async () => l, ajouter: async () => l, repartir: async () => l, propositions: { propositions: [], phrase: null, version: null } });
    await tick();
    expect(screen.queryByText(PHRASE_PROPOSITIONS_INJOIGNABLES)).toBeNull();
  });
});
