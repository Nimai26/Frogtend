import { describe, expect, it } from 'vitest';
import kcd from '../../../src-tauri/fixtures/tables168/triche-recherche-kcd.json';
import type { TableCeServie, TablePoseeCe } from '$lib/api';
import { appelsEnMots, CE_TROP_ANCIEN, estTableServie, etatTableCe, poseesSansService, questionScript, TABLE_ABIMEE, tableCeAffichee, texteEntree, texteRefusTable, VERSION_CE_INCONNUE, versionAuMoins } from './tableCe';
import { adressePageTriches, focusApresAction, reprendreRetourTriches, retenirRetourTriches, trichesPendantLaPartie } from './pageTriches';

describe('une table Cheat Engine de /triche', () => {
  it('se lit sous la forme du contrat 13 (un lien)', () => {
    expect(tableCeAffichee({ titre: 'Table', version_jeu: '1.2', source: 'FearLess', page: 'https://exemple.org/t' })).toEqual({
      titre: 'Table',
      version: '1.2',
      origine: 'FearLess',
      page: 'https://exemple.org/t',
    });
  });

  it('se lit sous la forme du contrat 1.68, sans jamais « [object Object] »', () => {
    const a = tableCeAffichee({
      nom: 'Elden Ring — table de Hexinton',
      source: { sorte: 'fearless', url_affichee: 'https://fearlessrevolution.com/viewtopic.php?t=1', auteur: 'Hexinton' },
      cible: { plage: { texte: 'v1.16.1' } },
    });
    expect(a).toEqual({
      titre: 'Elden Ring — table de Hexinton',
      version: 'v1.16.1',
      origine: 'FearLess Revolution · Hexinton',
      page: 'https://fearlessrevolution.com/viewtopic.php?t=1',
    });
  });

  it('a toujours un titre, et n’ouvre qu’une page https', () => {
    const a = tableCeAffichee({ source: { sorte: 'depot', url_affichee: 'file:///C:/x' }, cible: null });
    expect(a).toEqual({ titre: 'Table Cheat Engine', version: '', origine: 'Firehouse', page: null });
    expect(tableCeAffichee({ page: 'javascript:alert(1)' }).page).toBeNull();
  });
});

// Contrat 1.68 (étape 1 du lot, 09/12) : la VRAIE réponse de Firehouse pour Kingdom Come: Deliverance (relevé du 08/12).
const servie = (kcd.cheat_engine as TableCeServie[])[0];
const complete = () => {
  if (!estTableServie(servie)) throw new Error('la table de KCD doit être une table servie');
  return structuredClone(servie);
};
const posee = (revision: number, x: Partial<TablePoseeCe> = {}): TablePoseeCe => ({
  cle: 'ce_1',
  revision,
  nom: `ce_1-r${revision}-KingdomCome.CT`,
  taille: 92390,
  script: false,
  ce_min: '7.5',
  intacte: true,
  ...x,
});

describe('une table servie (contrat 1.68)', () => {
  it('la table de KCD est complète ; un lien du contrat 13 ne l’est pas', () => {
    expect(estTableServie(servie)).toBe(true);
    expect(estTableServie({ titre: 'x', page: 'https://a' })).toBe(false);
    expect(estTableServie({ ...servie, revision: 0 })).toBe(false);
    expect(estTableServie({ ...servie, taille: undefined })).toBe(false);
    expect(tableCeAffichee(servie)).toEqual({
      titre: 'Kingdom Come: Deliverance — table',
      version: 'v1.9.6',
      origine: 'Firehouse',
      page: 'https://fearlessrevolution.com/viewtopic.php?t=33203',
    });
  });

  it('la version de Cheat Engine se compare champ par champ, les champs manquants valant 0', () => {
    expect(versionAuMoins('7.7.0.10621', '7.5')).toBe(true);
    expect(versionAuMoins('7.7', '7.7.0.0')).toBe(true);
    expect(versionAuMoins('7.7', '7.7.0.1')).toBe(false);
    expect(versionAuMoins('7.10', '7.9')).toBe(true);
    expect(versionAuMoins('7.7.0.10621', '7.8')).toBe(false);
    expect(versionAuMoins('7.7', '7.x')).toBeNull();
    expect(versionAuMoins('', '7.5')).toBeNull();
  });

  it('pas posée : rien d’ouvrable ; posée : ouvrable ; une version plus ancienne posée et intacte : « version plus récente »', () => {
    const t = complete();
    expect(etatTableCe(t, [], '7.7.0.10621')).toMatchObject({ posee: null, ancienne: null, nouvelleRevision: false, refus: null, ceTropAncien: false, script: false, emule: false });
    expect(etatTableCe(t, [], '7.7.0.10621').avertissements).toEqual([]);
    expect(etatTableCe(t, [posee(1)], null).posee).toEqual(posee(1));
    const r3 = { ...t, revision: 3 };
    const e = etatTableCe(r3, [posee(1), posee(2), { ...posee(5), cle: 'ce_9' }], null);
    expect(e.posee).toBeNull();
    expect(e.ancienne?.revision).toBe(2);
    expect(e.nouvelleRevision).toBe(true);
    // Une ancienne abîmée ne compte pas : ni ouvrable, ni « version plus récente » (c'est une première pose).
    const abimees = etatTableCe(r3, [posee(2, { intacte: false })], null);
    expect(abimees).toMatchObject({ ancienne: null, nouvelleRevision: false });
  });

  it('posée mais abîmée sur le disque : « Poser de nouveau », jamais ouverte', () => {
    const e = etatTableCe(complete(), [posee(1, { intacte: false })], null);
    expect(e).toMatchObject({ abimee: true });
    expect(e.avertissements).toContain(TABLE_ABIMEE);
    expect(etatTableCe(complete(), [posee(1)], null).abimee).toBe(false);
  });

  it('un script trouvé dans le fichier posé l’emporte sur la relecture servie', () => {
    expect(etatTableCe(complete(), [posee(1, { script: true })], null).script).toBe(true);
  });

  it('un refus servi s’affiche (ni pose ni ouverture) ; les avertissements servis sont dits tels quels', () => {
    const t = { ...complete(), refus: 'anti_triche', avertissements: [{ sorte: 'anti_triche', texte: 'Hors ligne seulement : …' }] };
    const e = etatTableCe(t, [posee(1)], null);
    expect(e.refus).toBe('Firehouse ne sert pas cette table : ce jeu a un anti-triche.');
    expect(e.avertissements).toEqual(['Hors ligne seulement : …']);
    expect(texteRefusTable('autre')).toBe('Firehouse ne sert pas cette table.');
    expect(etatTableCe({ ...complete(), refus: '  ' }, [], null).refus).toBeNull();
  });

  it('ce_min inconnu : l’avertissement « version » (le nôtre si Firehouse n’en sert pas) ; Cheat Engine trop ancien : dit', () => {
    const sans = complete();
    sans.securite = { ...sans.securite!, ce_min: null };
    expect(etatTableCe(sans, [], '7.7').avertissements).toEqual([VERSION_CE_INCONNUE]);
    const servi = { ...sans, avertissements: [{ sorte: 'version', texte: 'Version inconnue.' }] };
    expect(etatTableCe(servi, [], '7.7').avertissements).toEqual(['Version inconnue.']);
    const recente = complete();
    recente.securite = { ...recente.securite!, ce_min: '7.8' };
    const e = etatTableCe(recente, [], '7.7.0.10621');
    expect(e.ceTropAncien).toBe(true);
    expect(e.avertissements).toEqual([CE_TROP_ANCIEN]);
    expect(etatTableCe(recente, [], null).ceTropAncien).toBe(false);
  });

  it('une table à script, sans relecture servie, ou d’émulateur', () => {
    const lua = complete();
    lua.securite = { ...lua.securite!, lua_global: true };
    expect(etatTableCe(lua, [], null).script).toBe(true);
    expect(etatTableCe({ ...complete(), securite: null }, [], null).script).toBe(true);
    const emu = complete();
    emu.cible = { ...emu.cible!, emule: { emulateur: 'dolphin', coeur: null, serial: null, region: null, extension_memoire: null } };
    expect(etatTableCe(emu, [], null).emule).toBe(true);
  });
});

describe('la question d’une table à script, en français, sans jargon', () => {
  const base = { table_version: 45, ce_min: '7.5', lua: false, lua_global: false, appels_sensibles: [], verdict: 'sure', motif: null };
  it('pas de script : pas de question', () => {
    expect(questionScript(base)).toBeNull();
  });
  it('relue, rien de risqué', () => {
    expect(questionScript({ ...base, lua: true })).toBe('Cette table contient un script : un petit programme qui se lance avec elle. Firehouse l’a relu : rien de risqué.');
  });
  it('relue et acceptée par un administrateur : ce qu’il peut faire, en mots simples', () => {
    const q = questionScript({ ...base, lua_global: true, verdict: 'relue_admin', appels_sensibles: ['executer_programme', 'fichiers', 'inconnu'] });
    expect(q).toBe(
      'Cette table contient un script : un petit programme qui se lance avec elle. Il peut lancer un programme, écrire ou effacer des fichiers ; un administrateur l’a relu et accepté.',
    );
    expect(questionScript({ ...base, lua: true, verdict: 'relue_admin' })).toBe(
      'Cette table contient un script : un petit programme qui se lance avec elle. Il peut faire plus qu’une triche ordinaire ; un administrateur l’a relu et accepté.',
    );
    for (const mot of ['Lua', 'pointeur', 'processus', 'adresse']) expect(q).not.toContain(mot);
  });
  it('sans relecture : la question quand même', () => {
    expect(questionScript(null)).toContain('ouvre-la seulement si tu as confiance');
  });
  it('les appels sensibles en mots, sans doublon ni mot inconnu', () => {
    expect(appelsEnMots(['reseau', 'reseau', 'dll', 'charger_code', 'x'])).toEqual(['aller sur Internet', 'ajouter du code dans le jeu', 'charger d’autres morceaux de programme']);
    expect(appelsEnMots(null)).toEqual([]);
  });
});

describe('les tables posées que Firehouse ne dit pas', () => {
  it('plus servies, ou Firehouse injoignable : la plus récente version intacte de chaque table', () => {
    const l = [posee(1), posee(2), posee(3, { intacte: false }), posee(1, { cle: 'ce_7', nom: 'ce_7-r1-x.CT' })];
    expect(poseesSansService(l, null).map((p) => [p.cle, p.revision])).toEqual([
      ['ce_1', 2],
      ['ce_7', 1],
    ]);
    // ce_1 est servie : elle a sa ligne à elle.
    expect(poseesSansService(l, [complete()]).map((p) => p.cle)).toEqual(['ce_7']);
    expect(poseesSansService([], null)).toEqual([]);
  });
});

describe('le texte d’une entrée (1.68, Firehouse 4.67.0)', () => {
  it('la traduction, sinon la description servie', () => {
    expect(texteEntree({ description: 'Infinite Health', description_fr: 'Santé infinie' })).toBe('Santé infinie');
    expect(texteEntree({ description: 'Infinite Health', description_fr: null })).toBe('Infinite Health');
    expect(texteEntree({ description: 'Infinite Health', description_fr: '  ' })).toBe('Infinite Health');
  });
});

describe('la page 🎯 Triches et mods', () => {
  it('son adresse au bureau et au canapé', () => {
    expect(adressePageTriches(42, false)).toBe('/triches?jeu=42');
    expect(adressePageTriches(42, true)).toBe('/taodbox/triches?jeu=42');
  });
  it('le retour du focus : pour ce jeu seulement, une seule fois', () => {
    retenirRetourTriches(42);
    expect(reprendreRetourTriches(7)).toBe(false);
    retenirRetourTriches(42);
    expect(reprendreRetourTriches(42)).toBe(true);
    expect(reprendreRetourTriches(42)).toBe(false);
  });
});

describe('le focus après la pose d’une table (U2)', () => {
  const page = (html: string) => {
    const d = document.createElement('div');
    d.innerHTML = html;
    return d;
  };
  it('le bouton de la ligne ; sans bouton : le suivant dans la page, jamais la ligne ; sinon « ← Retour »', () => {
    const p = page(
      '<ul><li data-table-ce="a"><span>posée</span></li><li data-table-ce="b"><button id="b1" disabled>x</button><button id="b2">y</button></li></ul><button class="retour" id="r">←</button>',
    );
    const a = p.querySelector('[data-table-ce="a"]');
    const b = p.querySelector('[data-table-ce="b"]');
    expect(focusApresAction(b, p)?.id).toBe('b2');
    expect(focusApresAction(a, p)?.id).toBe('b2');
    const seule = page('<button id="avant">x</button><ul><li data-table-ce="a"></li></ul><button class="retour" id="r">←</button>');
    expect(focusApresAction(seule.querySelector('li'), seule)?.id).toBe('r');
    const sansRetour = page('<button id="avant">x</button><ul><li data-table-ce="a"></li></ul>');
    expect(focusApresAction(sansRetour.querySelector('li'), sansRetour)?.id).toBe('avant');
    expect(focusApresAction(null, seule)?.id).toBe('r');
    expect(focusApresAction(null, null)).toBeNull();
  });
});

describe('« 🎯 Triches et mods » dans le panneau pendant la partie (Seb 12/12)', () => {
  it('seulement pour le jeu en cours, installé ici, et pas importé par une autre personne', () => {
    const installe = { installation: { dossier: 'D:/Jeux/KCD' }, d_un_autre: false };
    expect(trichesPendantLaPartie(true, installe)).toBe(true);
    expect(trichesPendantLaPartie(false, installe)).toBe(false);
    expect(trichesPendantLaPartie(true, { installation: null })).toBe(false);
    expect(trichesPendantLaPartie(true, { ...installe, d_un_autre: true })).toBe(false);
    expect(trichesPendantLaPartie(true, undefined)).toBe(false);
  });
});
