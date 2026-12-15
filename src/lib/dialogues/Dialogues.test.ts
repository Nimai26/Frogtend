import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import { tick } from 'svelte';
import Dialogues from './Dialogues.svelte';
import { accord, attendreTouche, attente, choisir, choisirFomod, cocher, confirmer, deciderConflit, demander, demanderSiCestToi, GRACE_ATTENTE_MS, informer, MESSAGE_ARRET_ATTENTE, pile, rejoindre, toast } from './fenetres.svelte';

Element.prototype.scrollIntoView ??= () => {};

afterEach(() => {
  cleanup();
  pile.dialogues = [];
  pile.toasts = [];
  document.body.innerHTML = '';
});

/** Un bouton hors fenêtre, qui a le focus avant l'ouverture. */
function boutonOrigine() {
  const b = document.createElement('button');
  b.textContent = 'origine';
  document.body.appendChild(b);
  b.focus();
  return b;
}

describe('Confirmer', () => {
  it('met le focus sur le bouton de validation, puis le rend à l’origine en fermant par Échap', async () => {
    const origine = boutonOrigine();
    render(Dialogues);
    const reponse = confirmer('🗑 Retirer ce jeu ?');
    await tick();
    expect(document.activeElement?.textContent?.trim()).toBe('Confirmer');

    await fireEvent.keyDown(window, { key: 'Escape' });
    expect(await reponse).toBe(false);
    await tick();
    expect(document.activeElement).toBe(origine);
  });

  it('rend vrai quand on confirme, avec le bouton « Supprimer » en liseré si danger', async () => {
    render(Dialogues);
    const reponse = confirmer('Supprimer la sauvegarde ?', { danger: true });
    await tick();
    const bouton = screen.getByRole('button', { name: 'Supprimer' });
    expect(bouton.classList.contains('danger')).toBe(true);
    expect(bouton.classList.contains('primary')).toBe(false);
    await fireEvent.click(bouton);
    expect(await reponse).toBe(true);
  });

  it('nomme le refus « Plus tard » et peut lui donner le focus d’office (au canapé, A ne vaut pas un oui)', async () => {
    render(Dialogues);
    const reponse = confirmer('🧰 Des outils utiles pour tes jeux', { libelleValider: '⬇ Tout installer (40 Mo)', libelleAnnuler: 'Plus tard', focusAnnuler: true });
    await tick();
    expect(screen.queryByRole('button', { name: 'Annuler' })).toBeNull();
    expect(document.activeElement?.textContent?.trim()).toBe('Plus tard');
    await fireEvent.click(screen.getByRole('button', { name: 'Plus tard' }));
    expect(await reponse).toBe(false);
  });

  it('garde le focus sur la validation quand le refus est seulement renommé', async () => {
    render(Dialogues);
    void confirmer('🧰 Des outils', { libelleValider: 'Oui', libelleAnnuler: 'Plus tard' });
    await tick();
    expect(document.activeElement?.textContent?.trim()).toBe('Oui');
  });

  it('annule par un clic sur le voile', async () => {
    render(Dialogues);
    const reponse = confirmer('Continuer ?');
    await tick();
    await fireEvent.click(document.querySelector('.voile')!);
    expect(await reponse).toBe(false);
  });
});

describe('Demander', () => {
  it('présélectionne le texte proposé et le rend par Entrée', async () => {
    render(Dialogues);
    const reponse = demander('Nom du profil', { valeur: 'Seb' });
    await tick();
    const champ = screen.getByRole('textbox') as HTMLInputElement;
    expect(document.activeElement).toBe(champ);
    expect(champ.selectionStart).toBe(0);
    expect(champ.selectionEnd).toBe(3);
    await fireEvent.input(champ, { target: { value: 'Sébastien' } });
    await fireEvent.keyDown(champ, { key: 'Enter' });
    expect(await reponse).toBe('Sébastien');
  });

  it('rend null si on annule', async () => {
    render(Dialogues);
    const reponse = demander('Nom');
    await tick();
    await fireEvent.click(screen.getByRole('button', { name: 'Annuler' }));
    expect(await reponse).toBeNull();
  });

  it('une longueur maximale seulement si elle est demandée', async () => {
    render(Dialogues);
    const reponse = demander('Motif', { longueurMax: 300 });
    await tick();
    expect((screen.getByRole('textbox') as HTMLInputElement).getAttribute('maxlength')).toBe('300');
    await fireEvent.click(screen.getByRole('button', { name: 'Annuler' }));
    await reponse;
    const autre = demander('Nom');
    await tick();
    expect((screen.getByRole('textbox') as HTMLInputElement).hasAttribute('maxlength')).toBe(false);
    await fireEvent.click(screen.getByRole('button', { name: 'Annuler' }));
    await autre;
  });
});

describe('Cocher (plusieurs versions)', () => {
  it('les cases se cochent et se décochent, le résumé suit, au moins une pour valider', async () => {
    render(Dialogues);
    const reponse = cocher('Versions', [
      { valeur: 31, libelle: 'USA' },
      { valeur: 32, libelle: 'Japon' },
    ], { coches: [true, false], resume: (l) => `${l.length} version(s)`, libelleValider: 'Continuer' });
    await tick();
    const usa = screen.getByRole('checkbox', { name: /USA/ });
    expect(usa.getAttribute('aria-checked')).toBe('true');
    expect(document.activeElement).toBe(usa);
    expect(screen.getByText('1 version(s)')).toBeTruthy();
    await fireEvent.click(screen.getByRole('checkbox', { name: /Japon/ }));
    expect(screen.getByText('2 version(s)')).toBeTruthy();
    await fireEvent.click(usa);
    await fireEvent.click(screen.getByRole('checkbox', { name: /Japon/ }));
    expect((screen.getByRole('button', { name: 'Continuer' }) as HTMLButtonElement).disabled).toBe(true);
    await fireEvent.click(screen.getByRole('checkbox', { name: /Japon/ }));
    await fireEvent.click(screen.getByRole('button', { name: 'Continuer' }));
    expect(await reponse).toEqual([32]);
  });

  it('« Tout cocher » et « Tout décocher » (sur demande) ; le focus reste sur la première case', async () => {
    render(Dialogues);
    const reponse = cocher('Mods', [
      { valeur: 'a', libelle: 'A' },
      { valeur: 'b', libelle: 'B' },
    ], { coches: [true, false], resume: (l) => `${l.length} mod(s)`, toutCocher: true, libelleValider: 'Télécharger' });
    await tick();
    expect(document.activeElement).toBe(screen.getByRole('checkbox', { name: /A/ }));
    await fireEvent.click(screen.getByRole('button', { name: 'Tout cocher' }));
    expect(screen.getByText('2 mod(s)')).toBeTruthy();
    await fireEvent.click(screen.getByRole('button', { name: 'Tout décocher' }));
    expect(screen.getByText('0 mod(s)')).toBeTruthy();
    expect((screen.getByRole('button', { name: 'Télécharger' }) as HTMLButtonElement).disabled).toBe(true);
    await fireEvent.click(screen.getByRole('button', { name: 'Tout cocher' }));
    await fireEvent.click(screen.getByRole('button', { name: 'Télécharger' }));
    expect(await reponse).toEqual(['a', 'b']);
  });

  it('sans la demande, pas de « Tout cocher »', async () => {
    render(Dialogues);
    const reponse = cocher('Versions', [{ valeur: 1, libelle: 'A' }], { coches: [true] });
    await tick();
    expect(screen.queryByRole('button', { name: 'Tout cocher' })).toBeNull();
    await fireEvent.click(screen.getByRole('button', { name: 'Annuler' }));
    expect(await reponse).toBeNull();
  });

  it('Annuler rend null', async () => {
    render(Dialogues);
    const reponse = cocher('Versions', [{ valeur: 1, libelle: 'A' }], { coches: [true] });
    await tick();
    await fireEvent.click(screen.getByRole('button', { name: 'Annuler' }));
    expect(await reponse).toBeNull();
  });
});

describe('Choisir, Informer, Toast', () => {
  it('rend la valeur choisie', async () => {
    render(Dialogues);
    const reponse = choisir('Emplacement', [
      { valeur: 'D', libelle: 'D:\\Jeux' },
      { valeur: 'E', libelle: 'E:\\Jeux' },
    ]);
    await tick();
    await fireEvent.click(screen.getByRole('button', { name: 'E:\\Jeux' }));
    expect(await reponse).toBe('E');
  });

  it('M4a : une case au-dessus des choix (interrupteur maison) se coche et se décoche, son état est rendu', async () => {
    render(Dialogues);
    const vus: boolean[] = [];
    const reponse = choisir('📦 Installer ?', [{ valeur: 'tout', libelle: '⬇ Tout installer', premier: true }], 'Accord', {
      case: { libelle: 'Mettre aussi à jour les outils déjà posés', coche: false, changer: (v) => vus.push(v) },
    });
    await tick();
    const c = screen.getByRole('switch', { name: /Mettre aussi à jour les outils déjà posés/ });
    expect(c.getAttribute('aria-checked')).toBe('false');
    await fireEvent.click(c);
    await tick();
    expect(c.getAttribute('aria-checked')).toBe('true');
    await fireEvent.click(c);
    await fireEvent.click(c);
    expect(vus).toEqual([true, false, true]);
    // La case ne ferme pas la fenêtre ; le choix, si.
    expect(screen.getByRole('button', { name: '⬇ Tout installer' })).toBeTruthy();
    await fireEvent.click(screen.getByRole('button', { name: '⬇ Tout installer' }));
    expect(await reponse).toBe('tout');
  });

  it('Informer n’a qu’un bouton OK', async () => {
    render(Dialogues);
    const reponse = informer('Jeton révoqué', 'Demande un nouveau jeton à un admin.');
    await tick();
    expect(screen.getAllByRole('button').map((b) => b.textContent?.trim())).toEqual(['OK']);
    await fireEvent.click(screen.getByRole('button', { name: 'OK' }));
    await expect(reponse).resolves.toBeUndefined();
  });

  it('seule la fenêtre du dessus réagit au clavier', async () => {
    render(Dialogues);
    const dessous = confirmer('Dessous');
    await tick();
    const dessus = confirmer('Dessus');
    await tick();
    await fireEvent.keyDown(window, { key: 'Escape' });
    expect(await dessus).toBe(false);
    expect(pile.dialogues.map((d) => d.titre)).toEqual(['Dessous']);
    await fireEvent.keyDown(window, { key: 'Escape' });
    expect(await dessous).toBe(false);
  });

  it('un toast déduit son type et se ferme d’un clic', async () => {
    render(Dialogues);
    toast('⛔ Refusé : jeton expiré');
    await tick();
    const t = screen.getByRole('button', { name: /Refusé/ });
    expect(t.classList.contains('erreur')).toBe(true);
    await fireEvent.click(t);
    expect(pile.toasts).toHaveLength(0);
  });
});

describe('Une fenêtre maison garde la main (menu en jeu, Taodbox)', () => {
  it('« confirmer » (rôle alertdialog) est reconnue : Échap/B la ferme sans reprendre le jeu', async () => {
    const { fenetreOuverte } = await import('$lib/taodbox/manette.svelte');
    render(Dialogues);
    expect(fenetreOuverte()).toBe(false);
    void confirmer('⏹ Quitter le jeu ?');
    await tick();
    expect(fenetreOuverte()).toBe(true);
  });
});

describe('Une action dangereuse sélectionne « Annuler » d’abord', () => {
  it('« Quitter le jeu ? » : deux appuis sur A ne quittent pas par erreur', async () => {
    render(Dialogues);
    void confirmer('⏹ Quitter le jeu ?', { libelleValider: 'Quitter', danger: true });
    await tick();
    expect(document.activeElement?.textContent?.trim()).toBe('Annuler');
    void confirmer('🗑 Autre chose ?');
    await tick();
    expect(document.activeElement?.textContent?.trim()).toBe('Confirmer'); // sans danger : la validation, comme avant
  });
});

describe('Appuie sur une touche', () => {
  const verifier = (t: { code: string }) => (t.code === 'MetaLeft' ? 'pas possible' : null);

  it('Échap est une touche comme une autre : rendue au relâchement, sans annuler', async () => {
    render(Dialogues);
    const r = attendreTouche('⌨ Touche pour Start', { verifier });
    await tick();
    // Aucun bouton n'a le focus (Entrée sur « Annuler » serait trompeuse) : la zone d'attente l'a.
    expect(document.activeElement?.classList.contains('attente')).toBe(true);
    await fireEvent.keyDown(window, { key: 'Escape', code: 'Escape' });
    expect(pile.dialogues).toHaveLength(1);
    await fireEvent.keyUp(window, { key: 'Escape', code: 'Escape' });
    expect(await r).toEqual({ code: 'Escape', key: 'Escape' });
  });

  it('une touche refusée le dit et la fenêtre attend la suivante ; deux touches à la fois : on recommence', async () => {
    render(Dialogues);
    const r = attendreTouche('⌨ Touche pour A', { verifier });
    await tick();
    await fireEvent.keyDown(window, { key: 'Meta', code: 'MetaLeft' });
    await fireEvent.keyUp(window, { key: 'Meta', code: 'MetaLeft' });
    await tick();
    expect(screen.getByText('pas possible')).toBeTruthy();
    // AltGr sous Windows : Ctrl gauche puis Alt droite.
    await fireEvent.keyDown(window, { key: 'Control', code: 'ControlLeft' });
    await fireEvent.keyDown(window, { key: 'AltGraph', code: 'AltRight' });
    await fireEvent.keyUp(window, { key: 'Control', code: 'ControlLeft' });
    await tick();
    expect(pile.dialogues).toHaveLength(1);
    await fireEvent.keyDown(window, { key: 'z', code: 'KeyW' });
    await fireEvent.keyUp(window, { key: 'z', code: 'KeyW' });
    expect(await r).toEqual({ code: 'KeyW', key: 'z' });
  });

  it('une fausse touche de la manette (sans code) et une répétition sont ignorées ; Entrée ne valide rien ailleurs', async () => {
    render(Dialogues);
    let ailleurs = 0;
    const compter = () => ailleurs++;
    window.addEventListener('keydown', compter);
    const r = attendreTouche('⌨ Touche pour A', { verifier });
    await tick();
    await fireEvent.keyDown(window, { key: 'Enter' });
    await fireEvent.keyDown(window, { key: 'Enter', code: 'Enter' });
    await fireEvent.keyDown(window, { key: 'Enter', code: 'Enter', repeat: true });
    expect(pile.dialogues).toHaveLength(1);
    expect(ailleurs).toBe(1);
    await fireEvent.keyUp(window, { key: 'Enter', code: 'Enter' });
    expect(await r).toEqual({ code: 'Enter', key: 'Enter' });
    window.removeEventListener('keydown', compter);
  });

  it('à la souris : « Dans la liste… », « Aucune touche », « Annuler »', async () => {
    render(Dialogues);
    const r1 = attendreTouche('⌨ Touche', { verifier });
    await tick();
    await fireEvent.click(screen.getByRole('button', { name: /Dans la liste/ }));
    expect(await r1).toBe('liste');
    const r2 = attendreTouche('⌨ Touche', { verifier });
    await tick();
    await fireEvent.click(screen.getByRole('button', { name: /Aucune touche/ }));
    expect(await r2).toBe('rien');
    const r3 = attendreTouche('⌨ Touche', { verifier });
    await tick();
    await fireEvent.click(screen.getByRole('button', { name: 'Annuler' }));
    expect(await r3).toBeNull();
    // Fermée : le clavier redevient normal.
    await tick();
    expect(pile.dialogues).toHaveLength(0);
  });
});

describe('Conflit de parties (lot S5)', () => {
  const ici = { titre: '💻 Sur ce PC', lignes: ['Modifiée le 24 novembre 2026', '11 o · 2 fichiers'], recente: true };
  const firehouse = { titre: '🔥 Chez Firehouse', lignes: ['Sauvegardée le 23 novembre 2026', '20 o · 3 fichiers'], recente: false };

  it('deux colonnes, le badge seulement du bon côté, et « Garder celle de ce PC » a le focus d’office', async () => {
    render(Dialogues);
    const r = deciderConflit('❓ Quelle partie garder ?', { ici, firehouse });
    await tick();
    expect(document.activeElement?.textContent?.trim()).toBe('Garder celle de ce PC');
    expect(screen.getByText('Modifiée le 24 novembre 2026')).toBeTruthy();
    expect(screen.getByText('20 o · 3 fichiers')).toBeTruthy();
    expect(screen.getAllByText('⭐ la plus récente')).toHaveLength(1);
    expect(screen.getByRole('region', { name: '💻 Sur ce PC' }).textContent).toContain('⭐ la plus récente');
    await fireEvent.click(screen.getByRole('button', { name: 'Reprendre celle de Firehouse' }));
    expect(await r).toBe('firehouse');
  });

  it('Échap (B à la manette) : « Décider plus tard » ; aucun badge sans date sûre', async () => {
    render(Dialogues);
    const r = deciderConflit('❓', { ici: { ...ici, recente: false }, firehouse });
    await tick();
    expect(screen.queryByText('⭐ la plus récente')).toBeNull();
    await fireEvent.keyDown(window, { key: 'Escape' });
    expect(await r).toBe('plus_tard');
  });

  it('« Garder celle de ce PC » et « Décider plus tard » à la souris', async () => {
    render(Dialogues);
    const r1 = deciderConflit('❓', { ici, firehouse });
    await tick();
    await fireEvent.click(screen.getByRole('button', { name: 'Garder celle de ce PC' }));
    expect(await r1).toBe('ici');
    const r2 = deciderConflit('❓', { ici, firehouse });
    await tick();
    await fireEvent.click(screen.getByRole('button', { name: 'Décider plus tard' }));
    expect(await r2).toBe('plus_tard');
  });
});

describe('C’est toi qui as joué ? (lot S7)', () => {
  it('trois boutons, « Décider plus tard » a le focus d’office ; Échap (B à la manette) : « Décider plus tard »', async () => {
    render(Dialogues);
    const r = demanderSiCestToi('🛟 C’est toi qui as joué à « Hades » ?', { message: 'Plusieurs profils utilisent ce PC.' });
    await tick();
    expect(screen.getByRole('alertdialog', { name: '🛟 C’est toi qui as joué à « Hades » ?' })).toBeTruthy();
    expect(document.activeElement?.textContent?.trim()).toBe('Décider plus tard');
    expect(screen.getByRole('button', { name: 'Oui, c’est moi' })).toBeTruthy();
    expect(screen.getByRole('button', { name: 'Non' })).toBeTruthy();
    await fireEvent.keyDown(window, { key: 'Escape' });
    expect(await r).toBe('plus_tard');
  });

  it('« Oui, c’est moi » et « Non » à la souris', async () => {
    render(Dialogues);
    const r1 = demanderSiCestToi('🛟 ?');
    await tick();
    await fireEvent.click(screen.getByRole('button', { name: 'Oui, c’est moi' }));
    expect(await r1).toBe('oui');
    const r2 = demanderSiCestToi('🛟 ?');
    await tick();
    await fireEvent.click(screen.getByRole('button', { name: 'Non' }));
    expect(await r2).toBe('non');
  });
});

// Lot C4c-3 : la fenêtre d'attente (lecture d'un compte GOG) : bloquante, un seul bouton « Annuler ».
describe('Attente (lot C4c-3)', () => {
  /** L'horloge des fenêtres (Date.now), avancée à la main : « Annuler » est ignoré 0,5 s après l'ouverture. */
  let maintenant = 1_000_000;
  beforeEach(() => {
    maintenant = 1_000_000;
    vi.spyOn(Date, 'now').mockImplementation(() => maintenant);
  });
  afterEach(() => vi.restoreAllMocks());

  async function ouvrir(surAnnuler = vi.fn()) {
    render(Dialogues);
    const a = attente('⏳ Lecture de tes jeux GOG…', { message: 'Frogtend range tes jeux GOG.', surAnnuler });
    await tick();
    return { a, surAnnuler };
  }

  it('une barre animée, le focus d’office sur « Annuler » ; reconnue comme fenêtre maison (manette)', async () => {
    const { fenetreOuverte } = await import('$lib/taodbox/manette.svelte');
    await ouvrir();
    const boite = screen.getByRole('alertdialog', { name: '⏳ Lecture de tes jeux GOG…' });
    expect(boite.getAttribute('aria-busy')).toBe('true');
    // La phrase décrit la fenêtre (lue par un lecteur d'écran avec le titre).
    expect(document.getElementById(boite.getAttribute('aria-describedby') ?? '')?.textContent).toBe('Frogtend range tes jeux GOG.');
    expect(document.querySelector('.bar.indeterminee')).toBeTruthy();
    expect(screen.getByText('Frogtend range tes jeux GOG.')).toBeTruthy();
    expect(document.activeElement?.textContent?.trim()).toBe('Annuler');
    expect(screen.getAllByRole('button')).toHaveLength(1);
    expect(fenetreOuverte()).toBe(true);
  });

  it('attente des boutiques : un libellé et une phrase d’arrêt propres (« Arrêter d’attendre »), à la manette aussi', async () => {
    const { appliquer } = await import('$lib/taodbox/manette.svelte');
    render(Dialogues);
    const surAnnuler = vi.fn();
    attente('⏳ Steam prépare « Palworld »… 12 s', { message: 'Frogtend attend.', surAnnuler, libelleAnnuler: 'Arrêter d’attendre', messageArret: 'Frogtend arrête d’attendre…' });
    await tick();
    expect(document.activeElement?.textContent?.trim()).toBe('Arrêter d’attendre');
    maintenant += GRACE_ATTENTE_MS;
    appliquer('valider');
    await tick();
    expect(surAnnuler).toHaveBeenCalledTimes(1);
    expect(screen.getByText('Frogtend arrête d’attendre…')).toBeTruthy();
    expect(screen.getByRole('button', { name: 'Arrêt…' }).getAttribute('aria-disabled')).toBe('true');
    pile.dialogues = [];
  });

  it('MS3c (revue UI) : redevenue la fenêtre du dessus (une fenêtre empilée fermée), le délai de 0,5 s repart : un A en trop n’arrête rien', async () => {
    const { surAnnuler } = await ouvrir();
    maintenant += 10 * GRACE_ATTENTE_MS;
    const q = confirmer('🧰 Avant d’installer « SkyUI »');
    await tick();
    maintenant += 10 * GRACE_ATTENTE_MS;
    await fireEvent.click(screen.getByRole('button', { name: 'Confirmer' }));
    expect(await q).toBe(true);
    await tick();
    // Le même appui, répété aussitôt : ignoré.
    await fireEvent.keyDown(window, { key: 'Escape' });
    expect(surAnnuler).not.toHaveBeenCalled();
    await fireEvent.click(screen.getByRole('button', { name: 'Annuler' }));
    expect(surAnnuler).not.toHaveBeenCalled();
    maintenant += GRACE_ATTENTE_MS;
    await fireEvent.click(screen.getByRole('button', { name: 'Annuler' }));
    expect(surAnnuler).toHaveBeenCalledTimes(1);
    pile.dialogues = [];
  });

  it('« Annuler » est ignoré pendant 0,5 s après l’ouverture', async () => {
    const { surAnnuler } = await ouvrir();
    maintenant += GRACE_ATTENTE_MS - 1;
    await fireEvent.keyDown(window, { key: 'Escape' });
    await fireEvent.click(screen.getByRole('button', { name: 'Annuler' }));
    expect(surAnnuler).not.toHaveBeenCalled();
    maintenant += 1;
    await fireEvent.click(screen.getByRole('button', { name: 'Annuler' }));
    expect(surAnnuler).toHaveBeenCalledTimes(1);
  });

  it('Échap annule SANS fermer : « Arrêt… » (désactivé, focus gardé), la phrase de l’arrêt ; une seule fois', async () => {
    const { a, surAnnuler } = await ouvrir();
    maintenant += GRACE_ATTENTE_MS;
    await fireEvent.keyDown(window, { key: 'Escape' });
    await tick();
    expect(surAnnuler).toHaveBeenCalledTimes(1);
    expect(pile.dialogues).toHaveLength(1);
    const b = screen.getByRole('button', { name: 'Arrêt…' });
    expect(b.getAttribute('aria-disabled')).toBe('true');
    expect(document.activeElement).toBe(b);
    expect(screen.getByText(MESSAGE_ARRET_ATTENTE)).toBeTruthy();
    expect(a.enArret()).toBe(true);
    // Un 2e appui (Échap, clic) ne refait rien ; une mise à jour du titre garde la phrase de l'arrêt.
    await fireEvent.keyDown(window, { key: 'Escape' });
    await fireEvent.click(b);
    expect(surAnnuler).toHaveBeenCalledTimes(1);
    a.maj('⏳ Autre titre', 'Autre phrase');
    await tick();
    expect(screen.getByText(MESSAGE_ARRET_ATTENTE)).toBeTruthy();
    expect(screen.getByRole('heading', { name: '⏳ Autre titre' })).toBeTruthy();
    // Seul le programme la ferme.
    a.fermer();
    await tick();
    expect(pile.dialogues).toHaveLength(0);
  });

  it('B et A de la manette annulent sans fermer', async () => {
    const { appliquer } = await import('$lib/taodbox/manette.svelte');
    const { surAnnuler } = await ouvrir();
    maintenant += GRACE_ATTENTE_MS;
    appliquer('retour');
    await tick();
    expect(surAnnuler).toHaveBeenCalledTimes(1);
    expect(pile.dialogues).toHaveLength(1);
    // A (et Entrée) sur une autre fenêtre d'attente : « Annuler », son seul bouton.
    pile.dialogues = [];
    await tick();
    const autre = vi.fn();
    attente('🔑 Connexion à GOG', { surAnnuler: autre });
    await tick();
    maintenant += GRACE_ATTENTE_MS;
    appliquer('valider');
    await tick();
    expect(autre).toHaveBeenCalledTimes(1);
    expect(pile.dialogues).toHaveLength(1);
  });

  it('un clic sur le voile est SANS effet', async () => {
    const { surAnnuler } = await ouvrir();
    maintenant += GRACE_ATTENTE_MS;
    await fireEvent.click(document.querySelector('.voile')!);
    expect(surAnnuler).not.toHaveBeenCalled();
    expect(pile.dialogues).toHaveLength(1);
    expect(screen.getByRole('button', { name: 'Annuler' })).toBeTruthy();
  });

  it('le titre et la phrase changent (connexion, puis lecture) ; « arret() » passe en « Arrêt… » sans prévenir le travail', async () => {
    const { a, surAnnuler } = await ouvrir();
    a.maj('🔑 Connexion à GOG', 'Connecte-toi à ton compte GOG dans la fenêtre de GOG.');
    await tick();
    expect(screen.getByRole('alertdialog', { name: '🔑 Connexion à GOG' })).toBeTruthy();
    expect(screen.getByText('Connecte-toi à ton compte GOG dans la fenêtre de GOG.')).toBeTruthy();
    a.arret();
    await tick();
    expect(screen.getByRole('button', { name: 'Arrêt…' })).toBeTruthy();
    expect(surAnnuler).not.toHaveBeenCalled();
    a.fermer();
    a.maj('rien');
    expect(pile.dialogues).toHaveLength(0);
  });
});

describe('Rejoindre un serveur (SV4)', () => {
  const ETAPES = [
    { texte: 'Clique sur « ▶ Lancer Palworld ».' },
    { texte: 'Tape l’adresse :', valeur: 'pal-1.ecto1.me:8211' },
    { texte: 'Puis le mot de passe :', valeur: 'Pal-Secret-42' },
  ];

  it('des étapes numérotées, les valeurs en grand et en clair ; « Lancer » a le focus d’office ; Entrée lance', async () => {
    const origine = boutonOrigine();
    render(Dialogues);
    const r = rejoindre('🎮 Rejoindre Palworld', { message: 'Le serveur démarre.', etapes: ETAPES, libelleValider: '▶ Lancer Palworld' });
    await tick();
    expect(screen.getByRole('alertdialog')).toBeTruthy();
    const items = [...document.querySelectorAll('ol.etapes li')];
    expect(items).toHaveLength(3);
    expect([...document.querySelectorAll('.valeur-grande')].map((e) => e.textContent)).toEqual(['pal-1.ecto1.me:8211', 'Pal-Secret-42']);
    expect(document.body.textContent).toContain('Le serveur démarre.');
    expect(document.activeElement?.textContent?.trim()).toBe('▶ Lancer Palworld');
    expect((document.activeElement as HTMLElement).classList.contains('primary')).toBe(true);
    // Pas de copie sans la demander (au canapé).
    expect(screen.queryByRole('button', { name: /Copier/ })).toBeNull();
    await fireEvent.keyDown(document.querySelector('.boite')!, { key: 'Enter' });
    expect(await r).toBe(true);
    await tick();
    expect(document.activeElement).toBe(origine);
  });

  it('Échap (B) et « Annuler » rendent faux ; « Copier » agit SANS fermer', async () => {
    render(Dialogues);
    const action = vi.fn();
    const r = rejoindre('🎮 Rejoindre Palworld', { etapes: ETAPES, libelleValider: '▶ Lancer Palworld', copier: { libelle: '📋 Copier l’adresse', action } });
    await tick();
    await fireEvent.click(screen.getByRole('button', { name: '📋 Copier l’adresse' }));
    expect(action).toHaveBeenCalledTimes(1);
    expect(pile.dialogues).toHaveLength(1);
    await fireEvent.keyDown(window, { key: 'Escape' });
    expect(await r).toBe(false);
    const r2 = rejoindre('🎮 Rejoindre Palworld', { etapes: ETAPES, libelleValider: '▶ Lancer Palworld' });
    await tick();
    await fireEvent.click(screen.getByRole('button', { name: 'Annuler' }));
    expect(await r2).toBe(false);
  });

  it('reconnue comme fenêtre maison (manette) : B annule, A lance', async () => {
    const { fenetreOuverte, appliquer } = await import('$lib/taodbox/manette.svelte');
    render(Dialogues);
    const r = rejoindre('🎮 Rejoindre Palworld', { etapes: ETAPES, libelleValider: '▶ Lancer Palworld' });
    await tick();
    expect(fenetreOuverte()).toBe(true);
    appliquer('retour');
    expect(await r).toBe(false);
    await tick();
    const r2 = rejoindre('🎮 Rejoindre Palworld', { etapes: ETAPES, libelleValider: '▶ Lancer Palworld' });
    await tick();
    appliquer('valider');
    expect(await r2).toBe(true);
  });
});

describe('SV7 : un choix « prudent » focalisé d’office, sans « Annuler » en double', () => {
  it('le focus va sur l’option marquée « premier » (la manette suit le focus) ; « sansAnnuler » retire « Annuler »', async () => {
    render(Dialogues);
    const r = choisir(
      '📦 Ranger ?',
      [
        { valeur: 'ranger', libelle: '📦 Ranger dans Frogtend' },
        { valeur: 'laisser', libelle: 'Le laisser où il est', premier: true },
      ],
      'message',
      { sansAnnuler: true },
    );
    await tick();
    expect(document.activeElement?.textContent?.trim()).toBe('Le laisser où il est');
    expect(screen.queryByRole('button', { name: 'Annuler' })).toBeNull();
    await fireEvent.keyDown(window, { key: 'Escape' });
    expect(await r).toBeNull();
  });

  it('MS3c : un choix avec son aperçu (un preset) — une vignette décrite (alt), le focus sur le choix marqué « premier » ; introuvable, elle se cache', async () => {
    render(Dialogues);
    const r = choisir<number>('🎨 Quel rendu ?', [
      { valeur: 1730, libelle: 'Clearview', detail: 'Un rendu réaliste.', image: 'http://vignette.localhost/skyrimspecialedition/1730/abc?largeur=320', imageAlt: 'Aperçu du rendu de « Clearview »', premier: true },
      { valeur: 0, libelle: 'Pas de preset' },
    ]);
    await tick();
    const img = screen.getByRole('img', { name: 'Aperçu du rendu de « Clearview »' }) as HTMLImageElement;
    expect(img.getAttribute('src')).toContain('/1730/abc');
    expect(img.getAttribute('style')).toBeNull();
    const choix = img.closest('button')!;
    expect(choix.textContent).toContain('Clearview');
    expect(choix.textContent).toContain('Un rendu réaliste.');
    expect(document.activeElement).toBe(choix);
    // Le choix sans aperçu : comme avant (aucune image).
    expect(screen.getByRole('button', { name: 'Pas de preset' }).querySelector('img')).toBeNull();
    await fireEvent.error(img);
    expect(img.hidden).toBe(true);
    await fireEvent.click(choix);
    expect(await r).toBe(1730);
  });

  it('sans ces options, rien ne change : « Annuler » est là', async () => {
    render(Dialogues);
    const r = choisir('Choix', [{ valeur: 1, libelle: 'Un' }]);
    await tick();
    expect(screen.queryByRole('button', { name: 'Annuler' })).not.toBeNull();
    await fireEvent.keyDown(window, { key: 'Escape' });
    expect(await r).toBeNull();
  });
});

describe('M2c : les choix d’un installateur de mod (fenêtre maison « fomod »)', () => {
  const etape = (titre: string, selection: string, ids: string[], conseilles: string[] = []) => ({
    titre,
    selection,
    choix: ids.map((id) => ({ id, libelle: `Option ${id}`, description: `Ce que fait ${id}`, conseille: conseilles.includes(id), choisi: null })),
  });

  it('un groupe par étape, radio ou cases avec aria-checked (aucun input natif), description visible, ⭐ conseillé', async () => {
    render(Dialogues);
    const r = choisirFomod('Comment installer ?', { etapes: [etape('Version', 'une', ['a', 'b'], ['b']), etape('Extras', 'plusieurs', ['c'])], rappel: async () => ({ sorte: 'fini' }) });
    await tick();
    expect(document.querySelector('.boite input')).toBeNull();
    const radios = screen.getAllByRole('radio');
    expect(radios.map((x) => x.getAttribute('aria-checked'))).toEqual(['false', 'true']);
    expect(screen.getByRole('radiogroup', { name: 'Version' })).toBeTruthy();
    expect(screen.getByRole('checkbox', { name: /Option c/ }).getAttribute('aria-checked')).toBe('false');
    expect(screen.getByText('Ce que fait a')).toBeTruthy();
    expect(screen.getByText(/⭐ conseillé/)).toBeTruthy();
    // Le focus d'office : la première option de la première étape.
    expect(document.activeElement?.getAttribute('data-choix-fomod')).toBe('a');
    await fireEvent.click(screen.getByRole('checkbox', { name: /Option c/ }));
    await fireEvent.click(screen.getByRole('button', { name: 'Continuer ▸' }));
    expect(await r).toEqual(['b', 'c']);
  });

  it('« une » sans choix : « Continuer » refuse en le disant (rien n’est envoyé) ; « Aucune » d’une étape « au plus une »', async () => {
    render(Dialogues);
    const rappel = vi.fn(async (_c: string[]) => ({ sorte: 'fini' as const }));
    const r = choisirFomod('Choix', { etapes: [etape('Taille', 'une', ['a', 'b']), etape('Patch', 'au_plus_une', ['p', 'q'], ['p'])], rappel });
    await tick();
    await fireEvent.click(screen.getByRole('button', { name: 'Continuer ▸' }));
    expect(rappel).not.toHaveBeenCalled();
    expect(screen.getByRole('alert').textContent).toContain('choisis une option');
    await fireEvent.click(screen.getByRole('radio', { name: /Option a/ }));
    expect(screen.queryByRole('alert')).toBeNull();
    await fireEvent.click(screen.getByRole('radio', { name: /Aucune/ }));
    expect(screen.getByRole('radio', { name: /Option p/ }).getAttribute('aria-checked')).toBe('false');
    await fireEvent.click(screen.getByRole('button', { name: 'Continuer ▸' }));
    expect(rappel).toHaveBeenCalledWith(['a']);
    expect(await r).toEqual(['a']);
  });

  it('rien de coché du tout : dit, jamais refusé ; « au moins une » vide : refusé', async () => {
    render(Dialogues);
    const r = choisirFomod('Choix', { etapes: [etape('Extras', 'plusieurs', ['c'])], rappel: async () => ({ sorte: 'fini' }) });
    await tick();
    expect(screen.getByText('Tu n’as rien coché : rien ne sera installé.')).toBeTruthy();
    await fireEvent.click(screen.getByRole('button', { name: 'Continuer ▸' }));
    expect(await r).toEqual([]);
    const r2 = choisirFomod('Choix', { etapes: [etape('Au moins', 'au_moins_une', ['x'])], rappel: async () => ({ sorte: 'fini' }) });
    await tick();
    await fireEvent.click(screen.getByRole('button', { name: 'Continuer ▸' }));
    expect(screen.getByRole('alert').textContent).toContain('au moins une');
    await fireEvent.keyDown(window, { key: 'Escape' });
    expect(await r2).toBeNull();
  });

  it('le rappel ajoute les étapes nouvelles DESSOUS (focus sur leur premier choix) ; aria-disabled pendant ; un refus reste dans la fenêtre', async () => {
    render(Dialogues);
    let fin: (v: { sorte: 'etapes'; etapes: ReturnType<typeof etape>[] }) => void = () => {};
    const rappel = vi
      .fn()
      .mockImplementationOnce(() => new Promise((ok) => (fin = ok)))
      .mockResolvedValueOnce({ sorte: 'refus', detail: 'Ces choix ne vont pas ensemble : une seule option.' })
      .mockResolvedValueOnce({ sorte: 'fini' });
    const r = choisirFomod('Choix', { etapes: [etape('Base', 'une', ['a'], ['a'])], rappel });
    await tick();
    await fireEvent.click(screen.getByRole('button', { name: 'Continuer ▸' }));
    await tick();
    const continuer = screen.getByRole('button', { name: 'Continuer ▸' });
    expect(continuer.getAttribute('aria-disabled')).toBe('true');
    expect(continuer.hasAttribute('disabled')).toBe(false);
    // Pendant le rappel, un appui ne change rien.
    await fireEvent.click(screen.getByRole('radio', { name: /Option a/ }));
    expect(rappel).toHaveBeenCalledTimes(1);
    fin({ sorte: 'etapes', etapes: [etape('Base', 'une', ['a'], ['a']), etape('Patchs', 'plusieurs', ['p1', 'p2'])] });
    for (let i = 0; i < 5; i++) await tick();
    expect(document.querySelectorAll('.boite fieldset').length).toBe(2);
    expect(document.querySelector('.boite fieldset:last-of-type legend')?.textContent).toBe('Patchs');
    expect(screen.getByRole('radio', { name: /Option a/ }).getAttribute('aria-checked')).toBe('true');
    expect(document.activeElement?.getAttribute('data-choix-fomod')).toBe('p1');
    expect(continuer.getAttribute('aria-disabled')).toBeNull();
    await fireEvent.click(screen.getByRole('checkbox', { name: /Option p2/ }));
    await fireEvent.click(continuer);
    for (let i = 0; i < 3; i++) await tick();
    expect(rappel).toHaveBeenLastCalledWith(['a', 'p2']);
    expect(screen.getByRole('alert').textContent).toContain('une seule option');
    await fireEvent.click(continuer);
    expect(await r).toEqual(['a', 'p2']);
  });

  it('au canapé : A coche l’option qui a le focus, B (Échap) annule', async () => {
    const { appliquer } = await import('$lib/taodbox/manette.svelte');
    render(Dialogues);
    const r = choisirFomod('Choix', { etapes: [etape('Extras', 'plusieurs', ['a', 'b'])], rappel: async () => ({ sorte: 'fini' }) });
    await tick();
    expect(document.activeElement?.getAttribute('data-choix-fomod')).toBe('a');
    appliquer('valider');
    await tick();
    expect(screen.getByRole('checkbox', { name: /Option a/ }).getAttribute('aria-checked')).toBe('true');
    appliquer('retour');
    expect(await r).toBeNull();
  });
});

describe('Menu en jeu au bureau : la manette dans une fenêtre maison (essai de Seb, 12/12, Kingdom Come)', () => {
  // La fenêtre du menu n'a pas toujours le premier plan de Windows : le navigateur n'y dessine alors ni `:focus` ni
  // `:focus-visible`, seule la marque `data-choisi` se voit. jsdom ne mesure rien : les boutons de la fenêtre sont
  // posés EN LIGNE (« Annuler » à gauche, « Quitter » à droite), comme dans la vraie fenêtre.
  let manette: typeof import('$lib/taodbox/manette.svelte');
  beforeEach(async () => {
    manette = await import('$lib/taodbox/manette.svelte');
    manette.demarrerManette({ manette: false, boucle: true });
  });
  afterEach(() => manette.arreterManette());

  function enLigne() {
    document.querySelectorAll<HTMLElement>('.boite button').forEach((b, i) => {
      b.getBoundingClientRect = () => ({ left: i * 120, top: 300, width: 100, height: 40, right: i * 120 + 100, bottom: 340, x: i * 120, y: 300, toJSON() {} }) as DOMRect;
    });
  }

  /** Le bouton « ⏹ Quitter le jeu » du menu, choisi à la manette avant d'ouvrir la question. */
  function boutonDuMenu() {
    const b = document.createElement('button');
    b.textContent = '⏹ Quitter le jeu';
    b.getBoundingClientRect = () => ({ left: 0, top: 0, width: 100, height: 40, right: 100, bottom: 40, x: 0, y: 0, toJSON() {} }) as DOMRect;
    document.body.appendChild(b);
    manette.selectionner(b);
    return b;
  }

  it('« Annuler » marqué dès l’ouverture ; la croix (les 4 directions) déplace la marque ; A valide le bouton marqué', async () => {
    const menu = boutonDuMenu();
    const clicsDerriere = vi.fn();
    menu.addEventListener('click', clicsDerriere);
    render(Dialogues);
    const r = confirmer('⏹ Quitter « Kingdom Come » ?', { message: 'Pense à sauvegarder.', libelleValider: 'Quitter', danger: true });
    await tick();
    const annuler = screen.getByRole('button', { name: 'Annuler' });
    const quitter = screen.getByRole('button', { name: 'Quitter' });
    // Une seule marque, sur « Annuler » (pas sur le bouton du menu, derrière le voile).
    expect(annuler.hasAttribute('data-choisi')).toBe(true);
    expect(menu.hasAttribute('data-choisi')).toBe(false);
    enLigne();
    manette.appliquerManette('droite');
    expect(quitter.hasAttribute('data-choisi')).toBe(true);
    expect(annuler.hasAttribute('data-choisi')).toBe(false);
    manette.appliquerManette('gauche');
    expect(annuler.hasAttribute('data-choisi')).toBe(true);
    // Haut / bas dans une rangée de boutons : le suivant / le précédent (avant : rien ne bougeait).
    manette.appliquerManette('bas');
    expect(quitter.hasAttribute('data-choisi')).toBe(true);
    manette.appliquerManette('haut');
    expect(annuler.hasAttribute('data-choisi')).toBe(true);
    manette.appliquerManette('bas');
    // Le focus reparti derrière la fenêtre (premier plan rendu, clic…) : A vaut pour le bouton MARQUÉ de la fenêtre,
    // jamais pour un bouton du menu caché par le voile.
    menu.focus();
    manette.appliquerManette('valider');
    expect(clicsDerriere).not.toHaveBeenCalled();
    expect(await r).toBe(true);
  });

  it('B annule ; la marque revient au bouton du menu d’où venait la question', async () => {
    const menu = boutonDuMenu();
    render(Dialogues);
    const r = confirmer('⏹ Quitter « Kingdom Come » ?', { libelleValider: 'Quitter', danger: true });
    await tick();
    enLigne();
    manette.appliquerManette('droite');
    manette.appliquerManette('retour');
    expect(await r).toBe(false);
    await tick();
    expect(menu.hasAttribute('data-choisi')).toBe(true);
    expect(document.activeElement).toBe(menu);
  });

  it('A sans avoir bougé : « Annuler » (deux appuis sur A ne quittent jamais le jeu)', async () => {
    boutonDuMenu();
    render(Dialogues);
    const r = confirmer('⏹ Quitter ?', { libelleValider: 'Quitter', danger: true });
    await tick();
    enLigne();
    manette.appliquerManette('valider');
    expect(await r).toBe(false);
  });
});

describe('Fenêtre principale au bureau, manette ARRÊTÉE : aucune marque de la manette (revue UI, 12/12)', () => {
  it('ni à l’ouverture, ni après un clic sur une option de « cocher » ou un bouton qui ne ferme pas', async () => {
    const { arreterManette, taodbox } = await import('$lib/taodbox/manette.svelte');
    arreterManette();
    expect(taodbox.actif).toBe(false);
    render(Dialogues);
    void cocher('Quels jeux ?', [{ libelle: 'Dune', valeur: 1 }, { libelle: 'Doom', valeur: 2 }], { toutCocher: true });
    await tick();
    expect(document.querySelector('[data-choisi]')).toBeNull();
    // Un clic souris : le navigateur donne le focus au bouton, puis le clic.
    const option = screen.getByRole('checkbox', { name: /Doom/ });
    option.focus();
    await fireEvent.click(option);
    const tout = screen.getByRole('button', { name: 'Tout cocher' });
    tout.focus();
    await fireEvent.click(tout);
    expect(pile.dialogues).toHaveLength(1);
    expect(document.querySelector('[data-choisi]')).toBeNull();
  });
});

describe('MS3a : l’accord court d’un mod (fenêtre maison « accord »)', () => {
  const ouvrir = () =>
    accord<number | null>('🧩 Installer « Sharp » ?', {
      lignes: ['⬇ « Sharp » : 4 Mo · ⏱ quelques secondes.', '🧩 Avec : « SkyUI ».'],
      alertes: ['🛡 Ce jeu a un anti-triche.'],
      elements: [
        { valeur: 31001, libelle: '« Ciel joli » (1,2 Ko)', detail: 'Facultatif : coche-le pour l’ajouter.', coche: false },
        { valeur: null, libelle: '⛔ « SKSE64 » : ne peut pas être posé.', detail: 'Pas sur Epic.', coche: null },
      ],
      detail: ['GARDE DES FICHIERS', '🤖 Préparé par l’IA.'],
      libelleValider: '⬇ Télécharger et installer',
    });

  it('les lignes et les alertes se voient ; le détail est replié derrière UN bouton qui garde le focus', async () => {
    render(Dialogues);
    void ouvrir();
    await tick();
    expect(screen.getByText('🧩 Avec : « SkyUI ».')).toBeTruthy();
    expect(screen.getByText('🛡 Ce jeu a un anti-triche.')).toBeTruthy();
    // Le focus d'office : « Télécharger et installer » (comme Confirmer).
    expect(document.activeElement?.textContent?.trim()).toBe('⬇ Télécharger et installer');
    const voir = screen.getByRole('button', { name: /Voir le détail/ });
    expect(voir.getAttribute('aria-expanded')).toBe('false');
    expect((screen.getByText('GARDE DES FICHIERS').parentElement as HTMLElement).hidden).toBe(true);
    voir.focus();
    await fireEvent.click(voir);
    expect(voir.getAttribute('aria-expanded')).toBe('true');
    expect((screen.getByText('GARDE DES FICHIERS').parentElement as HTMLElement).hidden).toBe(false);
    expect(document.activeElement).toBe(voir);
    expect(voir.textContent).toContain('Cacher le détail');
  });

  it('un facultatif : une case décochée (role=checkbox) ; un refusé : dit sans case ; valider sans rien cocher est permis', async () => {
    render(Dialogues);
    const r = ouvrir();
    await tick();
    const cases = screen.getAllByRole('checkbox');
    expect(cases).toHaveLength(1);
    expect(cases[0].getAttribute('aria-checked')).toBe('false');
    expect(screen.getByText('Pas sur Epic.')).toBeTruthy();
    const valider = screen.getByRole('button', { name: '⬇ Télécharger et installer' }) as HTMLButtonElement;
    expect(valider.disabled).toBe(false);
    await fireEvent.click(valider);
    expect(await r).toEqual([]);
  });

  it('cocher rend la valeur ; Annuler, Échap (B) : null', async () => {
    render(Dialogues);
    let r = ouvrir();
    await tick();
    await fireEvent.click(screen.getByRole('checkbox', { name: /Ciel joli/ }));
    expect(screen.getByRole('checkbox', { name: /Ciel joli/ }).getAttribute('aria-checked')).toBe('true');
    await fireEvent.click(screen.getByRole('button', { name: '⬇ Télécharger et installer' }));
    expect(await r).toEqual([31001]);
    r = ouvrir();
    await tick();
    await fireEvent.click(screen.getByRole('button', { name: 'Annuler' }));
    expect(await r).toBeNull();
    r = ouvrir();
    await tick();
    await fireEvent.keyDown(window, { key: 'Escape' });
    expect(await r).toBeNull();
  });
});

describe('MS3a : l’accord court, relecture des experts (14/12)', () => {
  it('des alertes (focusAnnuler) : le focus d’office va sur « Annuler », jamais sur le oui', async () => {
    render(Dialogues);
    void accord('🧩 Installer ?', { lignes: ['L1'], alertes: ['🛡 Anti-triche.'], libelleValider: '⬇ Télécharger et installer', focusAnnuler: true });
    await tick();
    expect(document.activeElement?.textContent?.trim()).toBe('Annuler');
  });

  it('la boîte est décrite par ses lignes et ses alertes (aria-describedby)', async () => {
    render(Dialogues);
    void accord('🧩 Installer ?', { lignes: ['Ligne une'], alertes: ['Alerte une'], libelleValider: 'OK' });
    await tick();
    const boite = screen.getByRole('alertdialog');
    const ids = (boite.getAttribute('aria-describedby') ?? '').split(' ');
    expect(ids).toHaveLength(2);
    expect(document.getElementById(ids[0])?.textContent).toContain('Ligne une');
    expect(document.getElementById(ids[1])?.textContent).toContain('Alerte une');
  });

  it('« Voir le détail » amène le détail en vue (au plus près) sans déplacer le focus', async () => {
    const vue = vi.fn();
    const avant = Element.prototype.scrollIntoView;
    Element.prototype.scrollIntoView = vue;
    try {
      render(Dialogues);
      void accord('🧩 Installer ?', { lignes: ['L'], detail: ['DÉTAIL'], libelleValider: 'OK' });
      await tick();
      const voir = screen.getByRole('button', { name: /Voir le détail/ });
      voir.focus();
      await fireEvent.click(voir);
      await tick();
      await tick();
      expect(vue).toHaveBeenCalledWith({ block: 'nearest' });
      expect(vue.mock.contexts[0]).toBe(screen.getByText('DÉTAIL').parentElement);
      expect(document.activeElement).toBe(voir);
    } finally {
      Element.prototype.scrollIntoView = avant;
    }
  });
});
