// 🔎 M2b (03/12) : les textes des anciens téléchargements de mods. Exemples tirés des relevés réels du CONTRAT § 1.54
// (Cyber Engine Tweaks 107, v1.38.1, fichier 168615, 34 868 963 octets) et d'un autre jeu (XCOM 2, mod 345, exemple
// inventé à partir d'un nom d'archive de Vortex) : aucune règle ne suppose un jeu précis.
import { describe, expect, it } from 'vitest';
import type { ArchiveAncienne, PrevisionAnciens, ReconnaissanceAnciens } from '$lib/api';
import {
  bilanAnciens,
  comptesAnciens,
  detailArchive,
  empechementAnciens,
  idNexusDeSource,
  indexRanges,
  lienArchive,
  motifIncomplet,
  nomArchive,
  optionsCandidats,
  optionsSousDossiers,
  resumeAnciens,
  texteAccordAnciens,
} from './anciens';
import { chiffresMod } from './mods';
import { commandePc, dansOngletPc, detailPc, modsPcVus, repondAuFiltrePc, resumeModsPc } from './modsPc';

const archive = (x: Partial<ArchiveAncienne> = {}): ArchiveAncienne => ({
  nom: 'Cyber Engine Tweaks-107-1-38-1-1761213600.zip',
  nom_lisible: 'Cyber Engine Tweaks',
  taille: 34_868_963,
  modifie: 1,
  md5: '1f1eb9b2000000000000000000000107',
  etat: 'reconnu',
  mod_id: 107,
  file_id: 168615,
  nom_mod: 'Cyber Engine Tweaks',
  version: null,
  version_mod: '1.38.1',
  categorie: null,
  adulte: false,
  candidats: 0,
  ...x,
});
const rec = (archives: ArchiveAncienne[], incomplet: string | null = null): ReconnaissanceAnciens => ({ domaine: 'cyberpunk2077', nom_jeu: null, lu_le: '1796220000', archives, incomplet });
const prev = (x: Partial<PrevisionAnciens> = {}): PrevisionAnciens => ({
  etat: 'pret',
  domaine: 'xcom2',
  nom_jeu: 'XCOM 2',
  sous_dossier: null,
  candidats: [],
  sous_dossiers: [],
  archives: 1,
  octets: 1_234_567,
  octets_a_lire: 1_234_567,
  rar_7z: 1,
  en_ligne: 0,
  questions_max: 2,
  quota_restant: null,
  reprise: null,
  ...x,
});
const vm = (source: string, nom = source) => ({ source, nom, fichiers: 1 });

describe('les anciens téléchargements de mods', () => {
  it('le numéro Nexus d’un mod rangé se lit comme le cœur (horodatage retiré, puis le premier « -chiffres- »)', () => {
    expect(idNexusDeSource('ArchiveXL-4198-1-21-1-1737797101')).toBe(4198);
    expect(idNexusDeSource('00 Immersive Flash-8233-2-0-1705155439')).toBe(8233);
    expect(idNexusDeSource('A Better ADVENT Full Release 1.07-345-FR1-07')).toBe(345);
    // « -2k » n'est pas un numéro (suivi d'une lettre) ; le numéro qui suit l'est.
    expect(idNexusDeSource('Textures-2k-15309-1-1718586866')).toBe(15309);
    expect(idNexusDeSource('Sans numéro')).toBeNull();
    expect(idNexusDeSource('-12-')).toBeNull();
  });

  it('le lien avec l’ancien mod du jeu : le nom exact d’abord, le numéro Nexus en secours (autre fichier)', () => {
    const index = indexRanges([vm('Autre-9-1'), vm('Cyber Engine Tweaks-107-1-37-0-1750000000', 'CET ancien'), vm('cyber engine tweaks-107-1-38-1-1761213600', 'CET')]);
    expect(lienArchive(archive(), index)).toEqual({ mod: expect.objectContaining({ nom: 'CET' }), exact: true });
    expect(lienArchive(archive({ nom: 'CET autre.zip' }), index)).toEqual({ mod: expect.objectContaining({ nom: 'CET ancien' }), exact: false });
    // Pas reconnu : seulement par le nom exact.
    expect(lienArchive(archive({ nom: 'CET autre.zip', etat: 'non_reconnu', mod_id: null }), index)).toBeNull();
    expect(lienArchive(archive({ nom: 'Autre-9-1.rar', etat: 'non_reconnu', mod_id: null }), index)?.exact).toBe(true);
    expect(detailArchive(archive(), { mod: vm('x', 'CET'), exact: true })).toContain('c’est l’ancien mod « CET » du jeu');
    expect(detailArchive(archive(), { mod: vm('x', 'CET'), exact: false })).toContain('même mod sur Nexus que l’ancien mod « CET » du jeu, autre fichier');
  });

  it('chaque état se dit en clair ; jamais un nom de fichier ni un md5', () => {
    expect(detailArchive(archive())).toBe('🔎 Reconnu sur Nexus : Cyber Engine Tweaks (dernière version sur Nexus : 1.38.1)');
    expect(detailArchive(archive({ version: '1.38.1' }))).toBe('🔎 Reconnu sur Nexus : Cyber Engine Tweaks, version 1.38.1');
    expect(detailArchive(archive({ nom_mod: null, version_mod: null }))).toBe('🔎 Reconnu sur Nexus : un mod dont le nom n’est pas connu');
    expect(detailArchive(archive({ etat: 'non_reconnu' }))).toBe('❔ Non reconnu sur Nexus Mods');
    expect(detailArchive(archive({ etat: 'ambigu', candidats: 2 }))).toBe('❔ Plusieurs mods de Nexus ont exactement ce fichier : impossible de savoir lequel');
    expect(detailArchive(archive({ etat: 'pas_verifie' }))).toBe('⏳ Pas encore vérifié sur Nexus Mods');
    expect(detailArchive(archive({ etat: 'illisible' }))).toBe('⚠ Cette archive n’a pas pu être lue sur ce PC');
    expect(detailArchive(archive({ etat: 'en_ligne' }))).toBe('☁ Synchronisée par OneDrive : Frogtend ne la lit pas (rien n’est téléchargé)');
    for (const e of ['reconnu', 'non_reconnu', 'ambigu', 'pas_verifie', 'illisible', 'en_ligne'] as const) {
      expect(detailArchive(archive({ etat: e }))).not.toMatch(/\.zip|1f1eb9b2/);
      expect(nomArchive(archive({ etat: e }))).not.toMatch(/\.zip/);
    }
    expect(nomArchive(archive({ etat: 'non_reconnu', nom_mod: null, nom_lisible: 'Vieux mod' }))).toBe('Vieux mod');
  });

  it('le résumé et le bilan comptent par état et disent ce qui a arrêté ; le motif gardé est daté', () => {
    const r = rec(
      [archive(), archive({ nom: 'b', etat: 'non_reconnu' }), archive({ nom: 'c', etat: 'ambigu', candidats: 2 }), archive({ nom: 'd', etat: 'pas_verifie' }), archive({ nom: 'e', etat: 'en_ligne' })],
      'Nexus Mods ne répond pas en ce moment : réessaie dans 5 min.',
    );
    expect(comptesAnciens(r)).toEqual({ total: 5, reconnu: 1, non_reconnu: 1, ambigu: 1, pas_verifie: 1, illisible: 0, en_ligne: 1 });
    expect(resumeAnciens(r)).toBe('5 anciennes archives : 1 reconnue sur Nexus, 1 non reconnue, 1 avec plusieurs mods possibles, 1 pas encore vérifiée, 1 synchronisée par OneDrive');
    expect(bilanAnciens(r)).toContain('⚠ Pas allé au bout : Nexus Mods ne répond pas en ce moment : réessaie dans 5 min.');
    expect(motifIncomplet(r)).toMatch(/^le \d\d\/\d\d : Nexus Mods ne répond pas/);
    expect(motifIncomplet(rec([]))).toBeNull();
    expect(resumeAnciens(null)).toBe('');
    expect(bilanAnciens(rec([]))).toBe('🔎 Aucune ancienne archive.');
  });

  it('l’accord est chiffré (archives, octets, durée, questions au plus), explique l’empreinte et dit ce qui part', () => {
    const t = texteAccordAnciens(prev());
    expect(t).toContain('1 archive (1,2 Mo)');
    expect(t).toContain('(une signature du fichier, qui ne dit rien de son contenu)');
    expect(t).toContain('1 est un .rar ou un .7z : reconnu de la même façon, sans être ouvert.');
    expect(t).toContain('Nexus Mods (XCOM 2) : aucun nom de fichier, aucun chemin de ce PC. Au plus 2 questions à Nexus Mods.');
    expect(t).toContain('Rien n’est téléchargé, rien n’est écrit dans le jeu ni dans ce dossier.');
    expect(t).toMatch(/Lecture : moins d’une minute/);
    expect(texteAccordAnciens(prev({ archives: 287, octets: 6_080_000_000, octets_a_lire: 100_000_000, rar_7z: 0 }))).toContain('Seuls ');
    expect(texteAccordAnciens(prev({ octets_a_lire: 0 }))).toContain('les empreintes sont déjà connues');
    expect(texteAccordAnciens(prev({ archives: 3, en_ligne: 2, octets_a_lire: 10 }))).toContain('2 archives sont synchronisées par OneDrive : elles ne seront pas lues');
    // Le quota restant comparé aux questions au plus.
    expect(texteAccordAnciens(prev({ quota_restant: 100, questions_max: 288, reprise: 'vers 17:00' }))).toContain(
      '⚠ Le quota de questions de Nexus Mods ne suffit pas pour l’instant (100 questions restantes pour au plus 288) : réessaie vers 17:00.',
    );
    expect(texteAccordAnciens(prev({ quota_restant: 1990, questions_max: 288 }))).not.toContain('quota');
  });

  it('les jeux de Nexus proposés : le nom d’abord, ceux qui ont des archives en tête, jamais « peu sûr » répété', () => {
    const o = optionsCandidats([
      { domaine: 'xcom2', nom: 'XCOM 2', certitude: 'moyenne', archives: null },
      { domaine: 'xcom2wotc', nom: 'XCOM 2 War of the Chosen', certitude: 'moyenne', archives: 12 },
    ]);
    expect(o.map((x) => [x.libelle, x.detail])).toEqual([
      ['XCOM 2 War of the Chosen', '📁 12 anciennes archives trouvées'],
      ['XCOM 2', 'Aucun ancien téléchargement trouvé pour lui'],
    ]);
    expect(o.some((x) => /sûr/.test(x.detail ?? ''))).toBe(false);
    expect(optionsSousDossiers(prev({ etat: 'sans_dossier', sous_dossiers: [{ nom: 'xcom2-wotc', archives: 40 }] }))).toEqual([{ valeur: 'xcom2-wotc', libelle: '📁 xcom2-wotc', detail: '40 archives' }]);
  });

  it('ce qui empêche la reconnaissance est dit (sans nom technique), sinon rien ; un sous-dossier à choisir n’empêche rien', () => {
    expect(empechementAnciens(prev())).toBeNull();
    expect(empechementAnciens(prev({ etat: 'sans_dossier', sous_dossiers: [{ nom: 'a', archives: 1 }] }))).toBeNull();
    expect(empechementAnciens(prev({ etat: 'sans_dossier' }))?.message).not.toContain('xcom2');
    expect(empechementAnciens(prev({ etat: 'inconnu' }))?.titre).toBe('🔎 Jeu introuvable sur Nexus Mods');
    expect(empechementAnciens(prev({ etat: 'vide' }))?.titre).toBe('📁 Aucune archive');
    expect(empechementAnciens(prev({ etat: 'sans_reglage' }))?.titre).toBe('📁 Dossier pas choisi');
  });

  it('l’étape « lecture » compte en octets, « reconnaissance » en mods', () => {
    expect(chiffresMod({ suivi: 1, etape: 'lecture', faits: 1024 * 1024, total: 4 * 1024 * 1024, debit: 0 })).toBe('1 Mo sur 4 Mo');
    expect(chiffresMod({ suivi: 1, etape: 'reconnaissance', faits: 12, total: 250, debit: 0 })).toBe('12 mods sur 250');
  });

  it('dans la liste des mods d’un jeu PC : un onglet, un filtre, aucune commande, le lien, et le résumé', () => {
    const r = rec([archive(), archive({ nom: 'b.rar', nom_lisible: 'Vieux', etat: 'non_reconnu', mod_id: null })]);
    const vortex = { present: false, refus: null, mods: [], fichiers: 0, octets: 0, retrait: null, retires: [vm('Cyber Engine Tweaks-107-1-38-1-1761213600', 'CET')], remis: [], diagnostic: { version: null, version_precedente: null, refus: [], plante: null, erreurs_scripts: 0, outil_scripts: null }, en_cause: [], verrou: null };
    const l = modsPcVus([], [], vortex, r).filter((m) => m.sorte === 'archive');
    expect(l.map((m) => m.nom)).toEqual(['Cyber Engine Tweaks', 'Vieux']);
    expect(l[0].lie).toEqual({ mod: expect.objectContaining({ nom: 'CET' }), exact: true });
    expect(l.every((m) => dansOngletPc(m, 'archives') && !dansOngletPc(m, 'ranges'))).toBe(true);
    expect(l.map((m) => repondAuFiltrePc(m, 'non_reconnus'))).toEqual([false, true]);
    expect(l.map(commandePc)).toEqual([null, null]);
    expect(detailPc(l[1])).toBe('❔ Non reconnu sur Nexus Mods');
    expect(new Set(modsPcVus([], [], null, rec([archive(), archive()])).map((m) => m.cle)).size).toBe(1);
    expect(resumeModsPc(0, null, r)).toBe('Aucun mod posé par Frogtend · 2 anciens téléchargements, 1 reconnu sur Nexus');
    expect(resumeModsPc(0, null)).toBe('Aucun mod posé par Frogtend');
  });
});
