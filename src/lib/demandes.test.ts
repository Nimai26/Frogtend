import { describe, expect, it } from 'vitest';
import type { ResultatRecherche } from '$lib/api';
import { etatDemande, fichesBoutiqueDe } from './demandes';
import recherche from '../../src-tauri/fixtures/contrat169/recherche-kingdom-come.json';

const jeu = (deja: ResultatRecherche['deja']): ResultatRecherche => ({
  launchbox_id: 161,
  titre: 'The Legend of Zelda: Ocarina of Time',
  titre_fr: '',
  plateforme: 'Nintendo 64',
  annee: 1998,
  genres: [],
  developpeur: '',
  jaquette: '',
  deja,
});

describe('etatDemande', () => {
  it('un jeu inconnu de Firehouse se demande', () => {
    expect(etatDemande(jeu(null), [])).toEqual({ texte: '', demandable: true, bouton: '📨 Demander' });
  });
  it('un jeu possédé ou déjà cherché ne se redemande pas', () => {
    expect(etatDemande(jeu({ id: 110, statut: 'possede' }), []).demandable).toBe(false);
    expect(etatDemande(jeu({ id: 110, statut: 'possede', origine: 'firehouse' }), []).texte).toBe('✅ Déjà dans le Catalogue Firehouse');
    expect(etatDemande(jeu({ id: 111, statut: 'recherche' }), []).texte).toContain('Firehouse le cherche');
  });
  it('une demande faite pendant la visite est retenue', () => {
    expect(etatDemande(jeu(null), [161])).toEqual({ texte: '📨 Demandé', demandable: false, bouton: '📨 Demander' });
  });
  it('contrat 1.69 : un jeu de boutique à CE profil dit sa boutique, sans demande (relevé réel)', () => {
    const [kcd] = recherche.resultats as unknown as ResultatRecherche[];
    expect(etatDemande(kcd, [], { '31850': [{ source: 'epic', id: 'Eel' }] })).toEqual({ texte: '🛒 Dans ta bibliothèque Epic Games', demandable: false, bouton: '📨 Demander' });
    expect(fichesBoutiqueDe(recherche.resultats as unknown as ResultatRecherche[])).toEqual([31850]);
  });
  it('contrat 1.69 : un jeu de boutique que le profil n’a pas se demande en copie, sans rien dire des autres (relevé réel)', () => {
    const [kcd, kcd2] = recherche.resultats as unknown as ResultatRecherche[];
    // Décision de Seb (16/12) : aucun texte qui dirait qu'un autre membre l'a.
    const autre = { texte: '', demandable: true, bouton: '📨 Demander une copie à Firehouse' };
    expect(etatDemande(kcd, [], { '31850': [] })).toEqual(autre);
    expect(etatDemande(kcd, [])).toEqual(autre);
    expect(etatDemande({ ...kcd, launchbox_id: 0 }, []).demandable).toBe(false);
    expect(etatDemande({ ...kcd, launchbox_id: 0 }, []).texte).toBe('');
    // `deja: null` (jeu sans fiche) : demandable comme avant.
    expect(etatDemande(kcd2, []).demandable).toBe(true);
    // Une fois demandé pendant la visite : plus de bouton.
    expect(etatDemande(kcd, [20196]).demandable).toBe(false);
  });
});
