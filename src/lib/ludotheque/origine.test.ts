import { describe, expect, it } from 'vitest';
import type { Fiche, JeuResume, Possesseur } from '$lib/api';
import page from '../../../src-tauri/fixtures/contrat169/catalogue-page1.json';
import reponseFiche from '../../../src-tauri/fixtures/contrat169/jeu-31850.json';
import nonAdmin from '../../../src-tauri/fixtures/contrat169/possesseurs-non-admin.json';
import { actionFicheBoutique, DEMANDER_UNE_COPIE, estFicheBoutique, libelleDansTaBibliotheque, libellePossesseurs } from './origine';

// Les relevés réels du contrat 1.69 (src-tauri/fixtures/contrat169/LISEZMOI.md).
const lignes = page.jeux as unknown as JeuResume[];
const kcd = reponseFiche.jeu as unknown as Fiche;

describe('estFicheBoutique', () => {
  it('suit origine, sur les lignes relevées', () => {
    expect(lignes.map(estFicheBoutique)).toEqual([true, true, true, false]);
    expect(estFicheBoutique(kcd)).toBe(true);
  });
  it('jamais déduite de versions: 0 (un jeu en attente a aussi 0 version)', () => {
    expect(estFicheBoutique({ origine: undefined })).toBe(false);
    expect(estFicheBoutique(null)).toBe(false);
    expect(estFicheBoutique({ ...lignes[0], origine: 'firehouse' })).toBe(false);
  });
});

describe('libelleDansTaBibliotheque', () => {
  it('nomme la boutique du profil', () => {
    expect(libelleDansTaBibliotheque(lignes[0].boutiques)).toBe('🛒 Dans ta bibliothèque Epic Games');
    expect(libelleDansTaBibliotheque(lignes[2].boutiques)).toBe('🛒 Dans ta bibliothèque Steam');
    expect(libelleDansTaBibliotheque([{ source: 'steam', id: '1' }, { source: 'gog', id: '2' }, { source: 'steam', id: '3' }])).toBe('🛒 Dans ta bibliothèque Steam et GOG');
  });
  it('rien si le profil ne possède pas le jeu', () => {
    expect(libelleDansTaBibliotheque([])).toBe('');
    expect(libelleDansTaBibliotheque(undefined)).toBe('');
  });
});

describe('actionFicheBoutique', () => {
  it('possédé par ce profil : sa boutique', () => {
    expect(actionFicheBoutique(kcd)).toEqual({ sorte: 'possede', texte: '🛒 Dans ta bibliothèque Epic Games' });
  });
  it('possédé par un autre : une copie se demande, seulement avec un launchbox_id', () => {
    expect(actionFicheBoutique({ ...kcd, boutiques: [] })).toEqual({ sorte: 'demander', texte: DEMANDER_UNE_COPIE, launchbox_id: 20196 });
    expect(actionFicheBoutique({ boutiques: [], launchbox_id: undefined })).toEqual({ sorte: 'rien' });
  });
});

describe('libellePossesseurs', () => {
  // Décision de Seb (16/12) : chacun ne voit que ses propres jeux de boutique, admin compris.
  it('forme non admin (relevé) : toi seulement, rien sur les autres', () => {
    expect(libellePossesseurs(nonAdmin as Possesseur[])).toBe('toi (Epic Games)');
    expect(libellePossesseurs([...(nonAdmin as Possesseur[]), { boutique: 'steam' }])).toBe('toi (Epic Games)');
    expect(libellePossesseurs([{ boutique: 'steam' }, { boutique: 'gog' }])).toBe('');
  });
  it('forme admin (relevé) : « toi » pour son propre compte, jamais le nom d’un autre', () => {
    const admin = kcd.possesseurs ?? [];
    expect(libellePossesseurs(admin, 'sebastien')).toBe('toi (Epic Games)');
    expect(libellePossesseurs([...admin, { username: 'invite', boutique: 'steam' }], 'sebastien')).toBe('toi (Epic Games)');
    expect(libellePossesseurs([...admin, { username: 'sebastien', boutique: 'steam' }], 'sebastien')).toBe('toi (Epic Games, Steam)');
    // Le compte du jeton pas encore lu (ou d'un autre) : rien, pas même le nom.
    expect(libellePossesseurs(admin)).toBe('');
    expect(libellePossesseurs(admin, 'invite')).toBe('');
    expect(libellePossesseurs(admin, '')).toBe('');
  });
  it('rien à dire sans possesseur', () => {
    expect(libellePossesseurs([])).toBe('');
    expect(libellePossesseurs(null)).toBe('');
  });
});
