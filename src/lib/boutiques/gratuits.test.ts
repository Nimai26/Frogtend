import { describe, expect, it } from 'vitest';
import { connexionApres, messageObtention, messagePsPlus, messageRecolte, sessionEpicPerdue } from './gratuits.svelte';

describe('sessionEpicPerdue (Seb 20/11 : prévenir quand la session Epic expire)', () => {
  it('seulement si le compte était connecté et que la vérification le trouve déconnecté', () => {
    expect(sessionEpicPerdue(true, false)).toBe(true);
    expect(sessionEpicPerdue(true, true)).toBe(false);
    expect(sessionEpicPerdue(true, null)).toBe(false);
    expect(sessionEpicPerdue(false, false)).toBe(false);
  });
});

describe('messageObtention', () => {
  it('dit clairement ce qui s’est passé', () => {
    expect(messageObtention('Jeu', { etat: 'obtenu' }).ton).toBe('ok');
    expect(messageObtention('Jeu', { etat: 'deja' }).texte).toContain('déjà');
    expect(messageObtention('Jeu', { etat: 'connexion' }).texte).toContain('Connecte-toi');
    expect(messageObtention('Jeu', { etat: 'captcha' }).texte).toContain('vérification');
    expect(messageObtention('Jeu', { etat: 'erreur', motif: 'délai dépassé' }).texte).toContain('délai dépassé');
  });

  it('montre l’étape de l’erreur, pas la liste des boutons (elle va au journal)', () => {
    const t = messageObtention('Jeu', { etat: 'erreur', motif: "pas de bouton d'achat | wishlist ; share" }).texte;
    expect(t).toContain("(pas de bouton d'achat)");
    expect(t).not.toContain('wishlist');
    expect(messageObtention('Jeu', { etat: 'erreur' }).texte).toContain('raison inconnue');
  });

  it('déduit du résultat si le compte de la boutique est connecté', () => {
    for (const e of ['obtenu', 'deja', 'connecte', 'faite', 'aucun', 'pas_abonne']) expect(connexionApres(e)).toBe(true);
    expect(connexionApres('connexion')).toBe(false);
    // Une erreur ou un captcha ne disent rien du compte : l'état connu est gardé.
    expect(connexionApres('erreur')).toBeNull();
    expect(connexionApres('captcha')).toBeNull();
  });

  it('résume un passage sur GOG (lot LU1 : plus de « Prime Gaming »)', () => {
    const base = { obtenus: [], deja: 0, a_finir: 0 };
    expect(messageRecolte('gog', { ...base, etat: 'faite', obtenus: ['Beyond Good & Evil'] }).texte).toContain('Beyond Good & Evil');
    expect(messageRecolte('gog', { ...base, etat: 'aucun' }).texte).toContain('pas de jeu offert');
    expect(messageRecolte('gog', { ...base, etat: 'faite', a_finir: 2 }).ton).toBe('alerte');
    expect(messageRecolte('gog', { ...base, etat: 'pas_abonne' }).texte).not.toContain('Prime');
    expect(messageRecolte('gog', { ...base, etat: 'connexion' }).texte).toContain('Connecte-toi à GOG');
  });

  it('résume un passage sur PS Plus', () => {
    expect(messagePsPlus({ etat: 'faite', ajoutes: 2, deja: 1, vus: 5 }).texte).toContain('2 jeux ajoutés');
    // Lot LU2b-4a : le pluriel accordé (jamais « jeu(x) »).
    expect(messagePsPlus({ etat: 'faite', ajoutes: 1, deja: 0, vus: 1 }).texte).toContain('1 jeu ajouté à');
    expect(messagePsPlus({ etat: 'faite', ajoutes: 0, deja: 1, vus: 1 }).texte).toContain('le jeu du mois est déjà');
    expect(messagePsPlus({ etat: 'faite', ajoutes: 0, deja: 2, vus: 2 }).texte).toContain('les 2 jeux du mois sont déjà');
    expect(messagePsPlus({ etat: 'faite', ajoutes: 0, deja: 0, vus: 1 }).texte).toContain('1 jeu vu,');
    expect(messageRecolte('gog', { etat: 'faite', obtenus: ['A'], deja: 0, a_finir: 1 }).texte).toContain('1 jeu récupéré : A · 1 offre d’autres');
    expect(messageRecolte('gog', { etat: 'faite', obtenus: ['A', 'B'], deja: 0, a_finir: 2 }).texte).toContain('2 jeux récupérés : A, B · 2 offres d’autres');
    expect(messageRecolte('gog', { etat: 'faite', obtenus: [], deja: 0, a_finir: 1 }).texte).toContain('1 offre d’autres');
    for (const r of [messagePsPlus({ etat: 'faite', ajoutes: 3, deja: 0, vus: 3 }), messageRecolte('gog', { etat: 'faite', obtenus: ['A', 'B'], deja: 0, a_finir: 3 })]) {
      expect(r.texte).not.toMatch(/\(s\)|\(x\)/);
    }
    expect(messagePsPlus({ etat: 'faite', ajoutes: 0, deja: 3, vus: 5 }).texte).toContain('déjà dans ta bibliothèque');
    expect(messagePsPlus({ etat: 'faite', ajoutes: 0, deja: 0, vus: 5 }).ton).toBe('alerte');
    expect(messagePsPlus({ etat: 'connexion' }).texte).toContain('Connecte-toi');
    expect(messagePsPlus({ etat: 'erreur', motif: 'délai dépassé' }).texte).toContain('délai dépassé');
  });
});
