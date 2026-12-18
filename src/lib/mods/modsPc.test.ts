// 🧩 M2a : la page des mods d'un jeu PC, ses fonctions pures — pour N'IMPORTE QUEL jeu PC (✅ Seb 03/12). Les exemples
// viennent de plusieurs jeux (un jeu hors boutique, un jeu Steam, un jeu GOG) : aucune règle ne suppose un jeu précis.
import { describe, expect, it } from 'vitest';
import type { EtatVortex, ModInstalle, ModVortex } from '$lib/api';
import type { ModJeu } from './mods';
import {
  blocVortexEnTete,
  boutiqueAccepteLesMods,
  boutiqueDuLien,
  cleFiche,
  ficheCourte,
  ficheDuPose,
  fichesAManquer,
  PLAFOND_FICHE,
  texteDeFiche,
  ligneGardeDeCote,
  commandePc,
  dansOngletPc,
  detailPc,
  empreinte,
  estDuPasse,
  indexRecherchePc,
  libelleCommandePc,
  libellePasse,
  lignesATrouver,
  lignesInstalles,
  ONGLETS_PAGE_PC,
  ouvertureModsPc,
  resumeDansLeJeu,
  modNexusDuPose,
  modsPcVus,
  pourquoiVidePc,
  repondAuFiltrePc,
  resumeModsPc,
  urgenceVortex,
} from './modsPc';

const pose = (x: Partial<ModInstalle> = {}): ModInstalle => ({ cle: 'dxvk-1', mod_nom: 'DXVK', fichier: 'dxvk.zip', pose_le: '1', etat: 'installe', fichiers: [], ...x });
const fichier = { nom: 'widescreen.zip', taille: 2048, sha256: null, url: 'https://github.com/a/b/releases/download/v1/widescreen.zip', licence: 'MIT', licence_libre: true, pre_version: false, depot: 'a/b', depot_deplace: false, methode: 'extraire', cible: { base: 'jeu', dossier: '' }, a_confirmer: false, consignes_url: null };
const propose = (x: Partial<ModJeu> = {}): ModJeu => ({ nom: 'Widescreen Fix', description: 'Plays in 21:9.', fichiers: [fichier], ...x });
const vm = (nom: string, source = `${nom}-1`, fichiers = 3): ModVortex => ({ source, nom, fichiers });
function vortex(x: Partial<EtatVortex> = {}): EtatVortex {
  return {
    present: false,
    refus: null,
    mods: [],
    fichiers: 0,
    octets: 0,
    retrait: null,
    retires: [],
    remis: [],
    diagnostic: { version: null, version_precedente: null, refus: [], plante: null, erreurs_scripts: 0, outil_scripts: null },
    en_cause: [],
    verrou: null,
    ...x,
  };
}

describe('la fiche française d’un mod posé (06/12 : « la description du mod manque »)', () => {
  // Cyber Engine Tweaks, posé chez Seb avant que la fiche soit notée au manifeste.
  const cet = pose({ cle: 'cet', mod_nom: 'Cyber Engine Tweaks', domaine: 'cyberpunk2077', mod_id: 107, file_id: 168615 });
  const fiche = { description: 'Un outil qui permet à d’autres mods de fonctionner.', ce_que_ca_change: 'Rien de visible seul.', public: 'tous' };

  it('le mod de Nexus d’un mod posé : noté en clair, sinon lu dans son dépôt ; ni un outil ni un autre dépôt', () => {
    expect(modNexusDuPose(cet)).toEqual({ domaine: 'cyberpunk2077', modId: 107 });
    expect(modNexusDuPose(pose({ depot: 'nexus/witcher3/1021' }))).toEqual({ domaine: 'witcher3', modId: 1021 });
    expect(modNexusDuPose(pose({ depot: 'a/b' }))).toBeNull();
    expect(modNexusDuPose(pose({ depot: 'nexus/../1' }))).toBeNull();
    expect(modNexusDuPose(pose({ ...cet, outil: { cle: 'reframework', nom: 'REFramework', version: '1', revision: 'r' } }))).toBeNull();
  });

  it('à lire chez Firehouse : seulement les mods de Nexus posés sans fiche notée, une fois chacun', () => {
    const note = pose({ cle: 'n', mod_nom: 'Noté', domaine: 'cyberpunk2077', mod_id: 4198, fiche_fr: fiche });
    expect(fichesAManquer([cet, note, pose(), pose({ ...cet, cle: 'cet-2' })])).toEqual([{ domaine: 'cyberpunk2077', modId: 107 }]);
    // Une fiche notée qui n'est pas pour TOUS (ou sans public) : jamais montrée d'office, relue pour le profil ouvert.
    for (const p of ['adulte', undefined]) {
      const reserve = pose({ ...note, fiche_fr: { ...fiche, public: p } });
      expect(fichesAManquer([reserve])).toEqual([{ domaine: 'cyberpunk2077', modId: 4198 }]);
      expect(ficheDuPose(reserve, null)).toBeNull();
      expect(modsPcVus([reserve], null, null)[0].description).toBe('');
    }
  });

  it('la fiche notée à la pose d’abord, sinon celle lue chez Firehouse : la ligne dit ce qu’il fait, en français', () => {
    expect(ficheDuPose(pose({ ...cet, fiche_fr: fiche }), null)).toEqual(fiche);
    const lues = new Map([[cleFiche('cyberpunk2077', 107), fiche]]);
    const [l] = modsPcVus([cet], null, null, null, lues);
    expect(l.fiche).toEqual(fiche);
    expect(l.description).toBe(fiche.description);
    // Pas encore lue (ou Firehouse n'en a pas) : rien d'inventé.
    const [sans] = modsPcVus([cet], null, null, null, new Map([[cleFiche('cyberpunk2077', 107), null]]));
    expect([sans.fiche, sans.description]).toEqual([null, '']);
    // La recherche porte aussi sur ce qu'il fait.
    expect(indexRecherchePc([l])[0].libelle).toContain('autres mods');
    // Une fiche sans « ce qu'il fait » : la ligne dit ce que ça change — jamais l'anglais du mod proposé.
    const seule = new Map([[cleFiche('cyberpunk2077', 107), { description: null, ce_que_ca_change: 'Plus de vie.' }]]);
    const prop = { nom: 'Cyber Engine Tweaks', description: 'In English.', fichiers: [] };
    expect(modsPcVus([cet], [prop], null, null, seule)[0].description).toBe('Plus de vie.');
    expect(modsPcVus([cet], [prop], null, null, null)[0].description).toBe('In English.');
  });

  it('le texte d’une fiche : jamais de HTML, un « < » isolé reste, les sauts de ligne aussi, coupé au plafond', () => {
    expect(texteDeFiche('<p>Un <b>bon</b> mod</p>\n<script>x</script>')).toBe('Un bon mod\nx');
    expect(texteDeFiche('Si les FPS < 30, baisse les ombres ; a<3 et 2 <= 4.')).toBe('Si les FPS < 30, baisse les ombres ; a<3 et 2 <= 4.');
    expect(texteDeFiche('x <!-- note --> y')).toBe('x y');
    expect(texteDeFiche('  Un  \r\n\n\n\n deux\ttrois \n\n')).toBe('Un\n\ndeux trois');
    expect(texteDeFiche(' <br/> ')).toBeNull();
    const t = texteDeFiche('é'.repeat(PLAFOND_FICHE * 3))!;
    expect([...t]).toHaveLength(PLAFOND_FICHE);
    expect(t.endsWith('…')).toBe(true);
    // La fiche reçue de Firehouse reçoit le même traitement ; pas encore écrite : rien.
    expect(ficheCourte({ etat: 'pret', description: '<i>Bien</i>', ce_que_ca_change: '' })).toEqual({ description: 'Bien', ce_que_ca_change: null });
    expect(ficheCourte({ etat: 'a_ecrire' })).toBeNull();
    expect(ficheCourte(null)).toBeNull();
  });
});

describe('les boutiques acceptées pour les mods', () => {
  it('hors boutique, Steam, GOG et Epic (comme le cœur) ; une autre boutique jamais avant que le cœur l’accepte', () => {
    expect(boutiqueAccepteLesMods(null)).toBe(true);
    expect(boutiqueAccepteLesMods(undefined)).toBe(true);
    expect(boutiqueAccepteLesMods('steam')).toBe(true);
    expect(boutiqueAccepteLesMods('gog')).toBe(true);
    expect(boutiqueAccepteLesMods('epic')).toBe(true);
    for (const b of ['amazon', 'xbox', 'ea', 'ubisoft']) expect(boutiqueAccepteLesMods(b)).toBe(false);
  });

  it('le miroir du cœur : `jeu_pour_un_mod` et `garde_mods` acceptent les mêmes boutiques', async () => {
    const { readFileSync } = await import('node:fs');
    const coeur = readFileSync('src-tauri/src/commandes.rs', 'utf8');
    // Le corps d'une fonction du cœur : de sa signature à la fin de son bloc (`}` en début de ligne), quel que soit
    // l'ordre des fonctions dans le fichier.
    const corps = (signature: string) => {
      const debut = coeur.indexOf(signature);
      expect(debut, signature).toBeGreaterThanOrEqual(0);
      const fin = coeur.indexOf('\n}\n', debut);
      expect(fin, signature).toBeGreaterThan(debut);
      return coeur.slice(debut, fin);
    };
    const garde = corps('fn garde_mods(');
    expect(garde).toContain('b.source == "steam" || b.source == "gog" || b.source == "epic"');
    const pour = corps('async fn jeu_pour_un_mod_avec(');
    expect(pour).toContain('b.source == "gog"');
    expect(pour).toContain('b.source == "epic"');
    expect(pour).toContain('b.source != "steam"');
  });
});

describe('la liste de la page', () => {
  it('posés, remis, proposés (sauf ceux déjà posés), rangés : dans cet ordre, des clés sûres et stables', () => {
    const l = modsPcVus(
      [pose()],
      [propose(), propose({ nom: 'DXVK' })],
      vortex({ remis: [vm('Zeta « remis »', 'Zeta remis-9')], retires: [vm('Beta'), vm('Alpha', 'Alpha "1"')] }),
    );
    expect(l.map((m) => [m.sorte, m.nom])).toEqual([
      ['pose', 'DXVK'],
      ['remis', 'Zeta « remis »'],
      ['propose', 'Widescreen Fix'],
      ['range', 'Alpha'],
      ['range', 'Beta'],
    ]);
    for (const m of l) expect(m.cle).toMatch(/^(fr|vx)-[0-9a-f]{16}$/);
    // La même clé d'une lecture à l'autre (les lignes gardées, le focus rendu).
    expect(modsPcVus([pose()], null, null)[0].cle).toBe(l[0].cle);
    expect(empreinte('a')).not.toBe(empreinte('b'));
    // Un mod posé que Firehouse propose aussi : ce qu'il fait vient de Firehouse.
    expect(modsPcVus([pose({ mod_nom: 'Widescreen Fix' })], [propose()], null)[0].description).toBe('Plays in 21:9.');
  });

  it('la clé ne dépend pas de l’état : proposé puis posé, rangé puis remis (la ligne reste et garde le focus)', () => {
    const avant = modsPcVus([], [propose()], vortex({ retires: [vm('Beta')] }));
    const apres = modsPcVus([pose({ mod_nom: 'Widescreen Fix', cle: 'autre' })], [propose()], vortex({ remis: [vm('Beta')] }));
    expect(apres.map((m) => [m.sorte, m.cle])).toEqual([
      ['pose', avant[0].cle],
      ['remis', avant[1].cle],
    ]);
  });

  it('deux lignes qui se croiseraient prennent une clé à part (jamais une ligne perdue)', () => {
    const l = modsPcVus([pose({ cle: 'a' }), pose({ cle: 'b' })], null, vortex({ remis: [vm('X', 'S')], retires: [vm('X', 'S')] }));
    expect(l.map((m) => m.sorte)).toEqual(['pose', 'pose', 'remis', 'range']);
    expect(new Set(l.map((m) => m.cle)).size).toBe(4);
    // Firehouse injoignable : les mods posés et les anciens mods restent.
    expect(modsPcVus([pose()], null, vortex({ retires: [vm('Beta')] })).map((m) => m.sorte)).toEqual(['pose', 'range']);
  });

  it('un mod proposé deux fois sous le même nom : une seule ligne', () => {
    expect(modsPcVus([], [propose(), propose()], null)).toHaveLength(1);
  });

  it('les onglets et les filtres', () => {
    const l = modsPcVus([pose(), pose({ cle: 'x', mod_nom: 'Ancien', etat: 'en_cours' })], [propose(), propose({ nom: 'Page', fichiers: [], page: 'https://example.org/mod' })], vortex({ remis: [vm('R')], retires: [vm('S')] }));
    const dans = (o: string) => l.filter((m) => dansOngletPc(m, o)).map((m) => m.nom);
    expect(dans('tout')).toHaveLength(6);
    expect(dans('poses')).toEqual(['DXVK', 'Ancien']);
    expect(dans('dans_le_jeu')).toEqual(['R']);
    // MS2 : plus d'onglet « Proposés par Firehouse » ni de filtre « d'un clic » dans « Installés » (ils sont dans
    // « Trouver des mods »).
    expect(dans('proposes')).toEqual([]);
    expect(dans('ranges')).toEqual(['S']);
    expect(l.filter((m) => repondAuFiltrePc(m, 'a_regarder')).map((m) => m.nom)).toEqual(['Ancien']);
    expect(l.filter((m) => repondAuFiltrePc(m, 'un_clic')).map((m) => m.nom)).toEqual([]);
    expect(indexRecherchePc(l).find((x) => x.libelle.includes('21:9'))?.cle).toBe(l.find((m) => m.nom === 'Widescreen Fix')!.cle);
  });

  it('une commande par ligne, dite simplement', () => {
    const [p, r, pr, ra] = modsPcVus([pose()], [propose()], vortex({ remis: [vm('R', 'R-1', 1)], retires: [vm('S', 'S-1', 12)] }));
    expect([commandePc(p), libelleCommandePc(p), detailPc(p)]).toEqual(['retirer', '🗑 Retirer', '✅ Posé par Frogtend']);
    expect([commandePc(r), libelleCommandePc(r), detailPc(r)]).toEqual(['ranger', '🧹 Ranger', '🧩 Ancien mod de Vortex, remis dans le jeu (1 fichier)']);
    expect([commandePc(pr), detailPc(pr)]).toEqual(['installer', expect.stringMatching(/^S’installe d’un clic/)]);
    expect(libelleCommandePc(pr)).toMatch(/^⬇ Installer \(/);
    expect([commandePc(ra), libelleCommandePc(ra), detailPc(ra)]).toEqual(['remettre', '↩ Remettre', '📦 Ancien mod de Vortex, rangé à part dans le dossier du jeu (12 fichiers)']);
    const [interrompu] = modsPcVus([pose({ etat: 'en_cours' })], null, null);
    expect([commandePc(interrompu), libelleCommandePc(interrompu)]).toEqual(['reparer', '↩ Remettre le jeu comme avant']);
    const [majBoutique] = modsPcVus([pose({ steam_mis_a_jour: true })], null, null);
    expect(detailPc(majBoutique)).toMatch(/mis à jour par sa boutique/);
    const [nexus] = modsPcVus([], [propose({ fichiers: [], url: 'https://www.nexusmods.com/witcher3/mods/1021' })], null);
    expect(commandePc(nexus)).toBe('nexus');
    const [refuse] = modsPcVus([], [propose({ fichiers: [], refus: 'anti_triche', page: 'https://example.org' })], null);
    expect(commandePc(refuse)).toBeNull();
    expect(detailPc(refuse)).toMatch(/anti-triche|protégé/);
  });

  it('jamais un chemin ni une clé à l’écran', () => {
    const l = modsPcVus([pose({ fichiers: [{ chemin: 'D:\\Jeux\\X\\d3d11.dll', sorte: 'ajoute' }] })], [propose()], vortex({ retires: [vm('S', 'S-4198-1-21-1-1737797101')] }));
    const textes = l.flatMap((m) => [m.nom, detailPc(m), libelleCommandePc(m)]).join(' ');
    expect(textes).not.toMatch(/D:|\\|1737797101|dxvk-1|\.zip/);
  });

  it('pourquoi la liste est vide', () => {
    // MS2 : « Installés » vide renvoie vers « Trouver des mods » (seulement s'il existe : jeu modifiable).
    expect(pourquoiVidePc('tout', null, '', 0)).toBe('Aucun mod dans ce jeu pour l’instant : « 📚 Trouver des mods » en propose.');
    expect(pourquoiVidePc('tout', null, '', 0, false, false)).toBe('Aucun mod dans ce jeu pour l’instant.');
    expect(pourquoiVidePc('tout', null, '', 0, true)).toMatch(/^📴 Firehouse ne répond pas : tu peux retirer un mod, pas en ajouter/);
    expect(pourquoiVidePc('ranges', null, 'zz', 3)).toBe('Aucun mod ne correspond à « zz » dans « 📦 Anciens mods rangés » : essaie un autre mot.');
    expect(pourquoiVidePc('tout', 'a_regarder', '', 3)).toBe('Aucun mod « ⚠ À regarder » : enlève le filtre pour tout voir.');
  });
});

describe('MS2 « L’écran d’arrivée » (décision de Seb, 13/12)', () => {
  const ouverture = (x: Partial<Parameters<typeof ouvertureModsPc>[0]> = {}) =>
    ouvertureModsPc({ possibles: true, urgence: false, erreurPoses: null, proposes: [], poses: 0, remis: 0, ...x });

  it('la barre du haut : Installés, Trouver des mods, Packs (clés internes inchangées)', () => {
    expect(ONGLETS_PAGE_PC.map((o) => [o.cle, o.libelle])).toEqual([
      ['mes', '🧩 Installés'],
      ['tous', '📚 Trouver des mods'],
      ['packs', '📦 Packs'],
    ]);
  });

  it('l’ouverture : « Trouver des mods » quand rien n’est dans le jeu ; « Installés » sinon', () => {
    expect(ouverture()).toBe('tous');
    // Firehouse a répondu une liste vide : ce n'est pas « injoignable ».
    expect(ouverture({ proposes: [] })).toBe('tous');
    expect(ouverture({ poses: 1 })).toBe('mes');
    // Un outil seul, une installation interrompue : comptés dans les posés par l'appelant.
    expect(ouverture({ remis: 1 })).toBe('mes');
  });

  it('l’ouverture : « Installés » d’office quand il y a quelque chose à dire ou à faire là', () => {
    expect(ouverture({ possibles: false })).toBe('mes');
    expect(ouverture({ urgence: true })).toBe('mes');
    expect(ouverture({ erreurPoses: 'Le disque ne répond pas.' })).toBe('mes');
    // Firehouse injoignable (`null`) : jamais confondu avec une liste vide.
    expect(ouverture({ proposes: null })).toBe('mes');
  });

  it('« Installés » : seulement ce qui est dans le jeu ; le passé seulement section dépliée ; jamais un proposé', () => {
    const l = modsPcVus([pose()], [propose()], vortex({ remis: [vm('R')], retires: [vm('S')] }));
    expect(lignesInstalles(l, false).map((m) => [m.sorte, m.nom])).toEqual([
      ['pose', 'DXVK'],
      ['remis', 'R'],
    ]);
    expect(lignesInstalles(l, true).map((m) => m.sorte)).toEqual(['pose', 'remis', 'range']);
    expect(l.filter(estDuPasse).map((m) => m.nom)).toEqual(['S']);
    // Rien n'est perdu : la liste complète garde chaque ligne.
    expect(l).toHaveLength(4);
  });

  it('« Trouver des mods » : les proposés d’un clic, refusés — jamais une simple page (ZR1-c) ni les liens « Sur Nexus Mods »', () => {
    const l = modsPcVus(
      [pose({ mod_nom: 'Déjà posé' })],
      [
        propose(),
        propose({ nom: 'Page', fichiers: [], page: 'https://example.org/mod' }),
        propose({ nom: 'Refusé', fichiers: [], refus: 'anti_triche', page: 'https://example.org' }),
        propose({ nom: 'Sur Nexus', fichiers: [], url: 'https://www.nexusmods.com/witcher3/mods/1021' }),
        propose({ nom: 'Déjà posé' }),
      ],
      null,
    );
    const t = lignesATrouver(l);
    expect(t.map((m) => m.nom)).toEqual(['Widescreen Fix', 'Refusé']);
    expect(t.map((m) => commandePc(m))).toEqual(['installer', null]);
    // ZR1-c : la ligne « Page » (un réglage à faire en anglais) existe toujours, mais n'est plus montrée.
    expect(commandePc(l.find((m) => m.nom === 'Page')!)).toBe('page');
    expect(t.map((m) => detailPc(m)).join(' ')).not.toMatch(/Sur Nexus Mods|Mod Manager Download/);
    // Filtré à l'affichage seulement : la ligne « Sur Nexus » existe toujours (voie d'installation intacte).
    expect(commandePc(l.find((m) => m.nom === 'Sur Nexus')!)).toBe('nexus');
    // Firehouse injoignable : rien à trouver (et rien d'inventé).
    expect(lignesATrouver(modsPcVus([pose()], null, null))).toEqual([]);
  });

  it('le résumé de « Installés » (ce qui est dans le jeu) et le libellé de la section du passé (avec ses nombres)', () => {
    const retires = Array.from({ length: 283 }, (_, i) => vm(`M${i}`));
    expect(resumeDansLeJeu(0, null)).toBe('Aucun mod posé par Frogtend');
    expect(resumeDansLeJeu(2, vortex({ retires, remis: [vm('R')] }))).toBe('2 mods posés par Frogtend · 1 ancien mod remis dans le jeu');
    // Rien de rangé, aucune archive : une invitation qu'un novice comprend (revue interface).
    expect(libellePasse(null, null)).toBe('🗂 Retrouver des mods téléchargés autrefois');
    expect(libellePasse(vortex({ remis: [vm('R')] }), null)).toBe('🗂 Retrouver des mods téléchargés autrefois');
    expect(libellePasse(vortex({ retires: [vm('A')] }), null)).toBe('🕰 Anciens mods (Vortex, anciens téléchargements) : 1 rangé');
    const anciens = { domaine: 'cyberpunk2077', nom_jeu: 'Cyberpunk 2077', lu_le: '1', incomplet: null, archives: [{ nom: 'a.zip' }, { nom: 'b.zip' }] } as unknown as Parameters<typeof libellePasse>[1];
    expect(libellePasse(vortex({ retires }), anciens)).toBe(`🕰 Anciens mods (Vortex, anciens téléchargements) : ${(283).toLocaleString('fr-FR')} rangés · 2 anciens téléchargements`);
  });
});

describe('le résumé', () => {
  it('posés par Frogtend, remis, rangés', () => {
    expect(resumeModsPc(0, null)).toBe('Aucun mod posé par Frogtend');
    expect(resumeModsPc(1, vortex({ retires: [vm('A')] }))).toBe('1 mod posé par Frogtend · 1 ancien mod rangé');
    // Un exemple réel (Cyberpunk 2077 après le retrait de Seb : 283 rangés, 1 remis), à côté des autres.
    const retires = Array.from({ length: 283 }, (_, i) => vm(`M${i}`));
    expect(resumeModsPc(2, vortex({ retires, remis: [vm('R')] }))).toBe('2 mods posés par Frogtend · 1 ancien mod remis dans le jeu · 283 anciens mods rangés');
  });

  it('ce qui ne peut pas attendre : un retrait interrompu, Vortex encore là', () => {
    expect(urgenceVortex(null)).toBeNull();
    expect(urgenceVortex(vortex())).toBeNull();
    expect(urgenceVortex(vortex({ retrait: { en_cours: true, faits: 1, total: 2, laisses: 0, laisses_rompus: 0, sauvegardes_vortex: 0 } as EtatVortex['retrait'] }))).toMatch(/interrompu/);
    expect(urgenceVortex(vortex({ present: true, mods: [vm('A')] }))).toBe('⚠ 1 mod posé par Vortex est encore dans le jeu.');
    expect(urgenceVortex(vortex({ present: true, mods: [vm('A'), vm('B')] }))).toBe('⚠ 2 mods posés par Vortex sont encore dans le jeu.');
    // L'alerte de l'ancien en-tête : le jeu ne démarre plus (un chargeur de mods s'arrête).
    const plante = vortex({ present: true, mods: [vm('A')], diagnostic: { ...vortex().diagnostic, plante: { chargeur: 'Un chargeur', greffon: 'A' } } });
    expect(urgenceVortex(plante)).toBe('⚠ 1 mod posé par Vortex est encore dans le jeu · ⚠ le jeu ne démarre plus.');
    expect(urgenceVortex(vortex({ present: true }))).toBe('⚠ Des mods posés par Vortex sont encore dans le jeu.');
    expect(urgenceVortex(vortex({ refus: 'Rien n’est retiré.' }))).toBe('⚠ Rien n’est retiré.');
  });

  it('le bloc du lot M1 en tête de la page : Vortex encore là, un retrait interrompu, un refus — sinon non', () => {
    expect(blocVortexEnTete(null)).toBe(false);
    expect(blocVortexEnTete(vortex({ retires: [vm('A')] }))).toBe(false);
    expect(blocVortexEnTete(vortex({ present: true }))).toBe(true);
    expect(blocVortexEnTete(vortex({ refus: 'x' }))).toBe(true);
    expect(blocVortexEnTete(vortex({ retrait: { en_cours: true, faits: 0, total: 1, laisses: 0, laisses_rompus: 0, sauvegardes_vortex: 0 } }))).toBe(true);
  });
});

describe('un lien de Nexus et ce qui est gardé de côté, selon la boutique', () => {
  it('la boutique du jeu visé (un cœur plus ancien ne disait que `steam`)', () => {
    expect(boutiqueDuLien({ steam: false, boutique: 'gog' })).toBe('gog');
    expect(boutiqueDuLien({ steam: true })).toBe('steam');
    expect(boutiqueDuLien({ steam: false, boutique: null })).toBeNull();
    expect(boutiqueDuLien({ steam: false })).toBeNull();
  });

  it('le texte avant le oui : Steam, une autre boutique (jamais « Steam »), hors boutique', () => {
    expect(ligneGardeDeCote('steam')).toMatch(/nuage/);
    expect(ligneGardeDeCote('gog')).not.toMatch(/Steam/);
    expect(ligneGardeDeCote('gog')).toMatch(/sa boutique/);
    expect(ligneGardeDeCote(null)).toMatch(/jeu installé par Frogtend/);
  });
});
