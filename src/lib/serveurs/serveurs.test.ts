// 🕹 Serveurs de jeux (contrat 1.56, SV1) : les textes montrés et la cadence du relevé.
import { describe, expect, it, vi } from 'vitest';
import { etatProgres } from '$lib/mods/progres.svelte';
import {
  ACTION_HORS_LIGNE,
  actionsServeur,
  adresseImageServeur,
  confirmationPilotage,
  estPilotage,
  pilotable,
  statutPendantGeste,
  type GestePilotage,
  copier,
  copierParUnChamp,
  demandeTexte,
  demarrageLance,
  derniereDemandeTexte,
  echapQuitteLesServeurs,
  depuisTexte,
  etatAffiche,
  joueursTexte,
  messageApresGeste,
  motifDeRefus,
  MOTIFS_CANAPE,
  type ResultatDemande,
  nomsTexte,
  prochainReleve,
  statutAffiche,
  type LectureServeurs,
  aideSteam,
  blocJouer,
  confirmationInstallation,
  fenetreRejoindre,
  messageBoutonInactif,
  partieVueDuServeur,
  type PartieVue,
  RECETTE_HORS_CONTRAT,
  type EtatJeu,
  type JeuServeur,
  blocMinecraft,
  accordInstallationMinecraft,
  avertissementSortieMinecraft,
  MESSAGE_INSTALLATION_LONGUE,
  messageInstallationEnCours,
  messageInstalle,
  nomHikari,
  fenetreMinecraft,
  messageFinMinecraft,
  aideAbime,
  PRISM_SEUL,
  type EtatMinecraft,
  type ProgrammeServeur,
  avertissementSortieRangement,
  blocageSortieRangement,
  fenetreRangement,
  messageAccordARedemander,
  messageInterrompu,
  messageRange,
  messageRangementEnCours,
  messageRemis,
  messageRemisRate,
  type VueRangement,
  TITRE_ATTENDS_LA_FIN,
  messageNouvelInstalleur,
  confirmationEffacerAbri,
  ligneRangementInterrompuCanape,
  RAPPEL_JAVA_CANAPE,
} from './serveurs';

describe('SV6 : installer Minecraft Hikari (textes purs)', () => {
  const PROGRAMME: ProgrammeServeur = { programme: 'prismlauncher.exe', arguments: [], appid_existant: '{6F1B6C5E-8A2D-4C3F-9B7E-48A1C9D0E2F1}', version_installeur: 'x' };
  const PREP = { nom: 'Minecraft Hikari', taille: 30334063, taille_typique: '≈ 1,9 Go', taille_installee: null, dossier: 'E:\\Jeux PC\\serveurs\\minecraft-hikari', deja_recus: 0 };

  it('la fenêtre d’accord : les lignes exactes, au bureau et au canapé ; le nom vient de jeu_nom', () => {
    const f = accordInstallationMinecraft(PREP, 'Minecraft', false);
    expect(f.titre).toBe('⬇ Installer Minecraft Hikari ?');
    expect(f.libelleValider).toBe('⬇ Installer');
    // Sans taille installée servie : la place à garder libre, d'après la taille typique.
    expect(f.message.split('\n')).toEqual([
      'Frogtend téléchargera son installeur depuis Firehouse : 28,9 Mo.',
      'Au premier lancement, Minecraft télécharge encore ≈ 1,9 Go (Java, le jeu, le pack du serveur).',
      'La place pour le jeu n’est pas encore connue : garde au moins 1,9 Go libres.',
      'Il ira dans E:\\Jeux PC\\serveurs\\minecraft-hikari.',
      'Rien à faire pendant l’installation, et pas de mot de passe administrateur.',
      'La première fois que tu joueras, Windows pourra demander d’autoriser Java : choisis « Autoriser ».',
    ]);
    const c = accordInstallationMinecraft(PREP, 'Minecraft', true).message.split('\n');
    expect(c[5]).toBe('La première fois que tu joueras, Windows pourra demander d’autoriser Java : choisis « Autoriser » (à la souris ; ⊞/Guide pour revenir à Frogtend).');
    // La recette réelle du 02/12 : la taille installée servie (1 335 290 992 octets) est annoncée.
    const reel = accordInstallationMinecraft({ ...PREP, taille_installee: 1335290992 }, 'Minecraft', false).message.split('\n');
    expect(reel[2]).toBe('Une fois installé, Minecraft prend environ 1,2 Go.');
    expect(reel.some((l) => l.startsWith('La place pour le jeu'))).toBe(false);
    // Une reprise : ce qui reste à télécharger, « (déjà commencé) ».
    expect(accordInstallationMinecraft({ ...PREP, deja_recus: 20 * 1024 * 1024 }, 'Minecraft', false).message.split('\n')[0]).toBe(
      'Frogtend téléchargera son installeur depuis Firehouse : 8,9 Mo (déjà commencé).',
    );
    // Rien de servi : ni taille typique ni place.
    const rien = accordInstallationMinecraft({ ...PREP, taille_typique: null }, 'Minecraft', false).message.split('\n');
    expect(rien.some((l) => l.startsWith('Au premier lancement') || l.startsWith('La place'))).toBe(false);
    expect(nomHikari('Minecraft')).toBe('Minecraft Hikari');
    expect(nomHikari('')).toBe('Minecraft Hikari');
  });

  it('le bloc : « ⬇ Installer » sur l’absence prouvée (aussi éteint, jamais pendant une partie), le bouton inactif pendant l’installation, la nouvelle version', () => {
    const bloc = (etat: EtatMinecraft, o: { statut?: string; installation?: boolean; nouvelleVersion?: boolean; primaireAilleurs?: boolean; partie?: PartieVue } = {}) =>
      blocMinecraft({ s: { statut: o.statut ?? 'en_ligne', programme: PROGRAMME, jeu_nom: 'Minecraft' }, etat, vuLe: null, partie: o.partie ?? null, primaireAilleurs: o.primaireAilleurs ?? false, installation: o.installation, nouvelleVersion: o.nouvelleVersion });
    expect(bloc('absent')?.boutons).toEqual([{ geste: 'installer', libelle: '⬇ Installer Minecraft Hikari', primaire: true, inactif: false }]);
    expect(bloc('absent', { primaireAilleurs: true })?.boutons[0].primaire).toBe(false);
    expect(bloc('absent', { statut: 'arrete' })?.boutons[0].primaire).toBe(false);
    expect(bloc('absent', { partie: 'autre' })?.boutons).toEqual([{ geste: 'autre_partie', libelle: '⏸ Une autre partie est en cours', primaire: false, inactif: true }]);
    expect(bloc('absent', { partie: 'emulateur' })?.boutons[0].geste).toBe('emulateur_ouvert');
    const enCours = { ligne: '', boutons: [{ geste: 'installation_en_cours', libelle: '⏳ Installation de Minecraft Hikari…', primaire: false, inactif: true }] };
    expect(bloc('absent', { installation: true })).toEqual(enCours);
    expect(bloc('installation')).toEqual(enCours);
    expect(bloc('installation', { statut: 'arrete' })).toEqual(enCours);
    expect(bloc('pret', { nouvelleVersion: true })).toEqual({
      ligne: 'Une nouvelle version de Minecraft Hikari existe ; Frogtend saura bientôt la poser. Tu peux jouer avec la tienne.',
      boutons: [{ geste: 'jouer', libelle: '▶ Jouer', primaire: true, inactif: false }],
    });
    expect(bloc('pret', { nouvelleVersion: true, statut: 'arrete' })).toBeNull();
    // Inconnu et abîmé : construits avec le nom servi.
    expect(bloc('inconnu')).toEqual({ ligne: 'Frogtend ne peut pas vérifier si Minecraft Hikari est sur ce PC.', boutons: [] });
    expect(blocMinecraft({ s: { statut: 'en_ligne', programme: PROGRAMME, jeu_nom: 'Craft' }, etat: 'abime', vuLe: null, partie: null, primaireAilleurs: false })?.ligne).toBe('⚠ Craft Hikari est abîmé sur ce PC.');
    expect(aideAbime('Craft Hikari').message).toBe('Demande à un adulte de réinstaller Craft Hikari. Bientôt, Frogtend pourra le réinstaller sans rien perdre.');
  });

  it('les toasts et l’avertissement de sortie', () => {
    expect(messageInstalle('Minecraft Hikari', true)).toBe('✅ Minecraft Hikari est installé.');
    expect(messageInstalle('Minecraft Hikari', false)).toBe('✅ Minecraft Hikari est installé. « ▶ Jouer » apparaîtra quand le serveur sera allumé.');
    expect(messageInstallationEnCours('Minecraft Hikari')).toBe('⏳ Minecraft Hikari s’installe : attends la fin.');
    expect(MESSAGE_INSTALLATION_LONGUE).toBe('⏳ L’installation prend plus de temps que prévu : Frogtend vérifiera plus tard.');
    expect(avertissementSortieMinecraft('Minecraft Hikari', 'telechargement')).toBe('« Minecraft Hikari » est en train de se télécharger : rien ne sera installé, ⬇ Installer reprendra où il en était.');
    expect(avertissementSortieMinecraft('Minecraft Hikari', 'installation')).toBe('« Minecraft Hikari » est en train de s’installer : laisse-le finir avant de fermer.');
    expect(avertissementSortieMinecraft('Minecraft Hikari', 'preparation')).toBeNull();
    expect(avertissementSortieMinecraft('Minecraft Hikari', null)).toBeNull();
  });

  it('la progression : « 12,4 Mo sur 28,9 Mo » et le pourcentage, puis « Installation… » sans compte', () => {
    const p = etatProgres({ etape: 'telechargement', faits: 13002342, total: 30334063, debit: 0 }, false);
    expect(p.chiffres).toBe('12,4 Mo sur 28,9 Mo');
    expect(p.pourcent).toBe(43);
    expect(etatProgres({ etape: 'installation', faits: 0, total: 0, debit: 0 }, false).pourcent).toBe(-1);
  });
});

describe('SV5 : Minecraft Hikari déjà sur ce PC (lancé en place)', () => {
  const PROGRAMME: ProgrammeServeur = {
    programme: 'prismlauncher.exe',
    arguments: ['--launch', 'Hikari', '--server', 'mc1.hikari-no-sekai.fr:25565'],
    appid_existant: '{6F1B6C5E-8A2D-4C3F-9B7E-48A1C9D0E2F1}',
    version_installeur: '20261124-1737',
    id_jeu: -42,
  };
  const s = (statut = 'en_ligne') => ({ statut, programme: PROGRAMME });
  const bloc = (etat: EtatMinecraft | null, o: { statut?: string; partie?: PartieVue; primaireAilleurs?: boolean; vuLe?: number | null } = {}) =>
    blocMinecraft({ s: s(o.statut), etat, vuLe: o.vuLe ?? null, partie: o.partie ?? null, primaireAilleurs: o.primaireAilleurs ?? false });

  it('les libellés de chaque état, sur un serveur allumé', () => {
    expect(bloc('pret')).toEqual({ ligne: '', boutons: [{ geste: 'jouer', libelle: '▶ Jouer', primaire: true, inactif: false }] });
    expect(bloc('deja_ouvert')).toEqual({ ligne: '', boutons: [{ geste: 'reprendre', libelle: '▶ Reprendre la partie', primaire: true, inactif: false }] });
    expect(bloc('prism_seul')).toEqual({ ligne: 'Prism Launcher est déjà ouvert : ferme-le, puis relance.', boutons: [{ geste: 'prism_seul', libelle: '▶ Jouer', primaire: false, inactif: true }] });
    // SV6 : « absent » = absence PROUVÉE → « ⬇ Installer » ; l'état inconnu : une ligne, sans bouton.
    expect(bloc('absent')).toEqual({ ligne: '', boutons: [{ geste: 'installer', libelle: '⬇ Installer Minecraft Hikari', primaire: true, inactif: false }] });
    expect(bloc('inconnu')).toEqual({ ligne: 'Frogtend ne peut pas vérifier si Minecraft Hikari est sur ce PC.', boutons: [] });
    expect(bloc('abime')).toEqual({ ligne: '⚠ Minecraft Hikari est abîmé sur ce PC.', boutons: [{ geste: 'aide', libelle: '❓ Comment faire', primaire: false, inactif: false }] });
    expect(aideAbime('Minecraft Hikari')).toEqual({ titre: '❓ Comment faire', message: 'Demande à un adulte de réinstaller Minecraft Hikari. Bientôt, Frogtend pourra le réinstaller sans rien perdre.' });
  });

  it('éteint : rien à jouer (la ligne « inconnu » reste) ; qui démarre : jamais principal ; un principal ailleurs : aucun ici', () => {
    for (const e of ['pret', 'deja_ouvert', 'prism_seul'] as EtatMinecraft[]) expect(bloc(e, { statut: 'arrete' })).toBeNull();
    expect(bloc('inconnu', { statut: 'arrete' })?.ligne).toBe('Frogtend ne peut pas vérifier si Minecraft Hikari est sur ce PC.');
    expect(bloc('absent', { statut: 'arrete' })?.boutons).toEqual([{ geste: 'installer', libelle: '⬇ Installer Minecraft Hikari', primaire: false, inactif: false }]);
    expect(bloc('pret', { statut: 'demarre' })?.boutons[0]).toEqual({ geste: 'jouer', libelle: '▶ Jouer', primaire: false, inactif: false });
    expect(bloc('pret', { primaireAilleurs: true })?.boutons[0].primaire).toBe(false);
    // État ancien, état pas encore lu, pas de programme : pas de bloc.
    expect(bloc('pret', { vuLe: 1 })).toBeNull();
    expect(bloc(null)).toBeNull();
    expect(blocMinecraft({ s: { statut: 'en_ligne', programme: null }, etat: 'pret', vuLe: null, partie: null, primaireAilleurs: false })).toBeNull();
  });

  it('pendant une partie : « ▶ En cours » pour CE serveur, « ⏸ Une autre partie » sinon — jamais « ⏸ Un émulateur est ouvert »', () => {
    expect(bloc('deja_ouvert', { partie: 'ce_jeu' })?.boutons).toEqual([{ geste: 'en_cours', libelle: '▶ En cours', primaire: false, inactif: true }]);
    expect(bloc('pret', { partie: 'autre' })?.boutons).toEqual([{ geste: 'autre_partie', libelle: '⏸ Une autre partie est en cours', primaire: false, inactif: true }]);
    // La partie d'un serveur passe avant tout : même sans lancement impossible vu par la ludothèque.
    const rien = { enJeu: null, lancement: null };
    expect(partieVueDuServeur(-42, rien, true, { cle: 'minecraft-hikari', enCours: 'minecraft-hikari' })).toBe('ce_jeu');
    expect(partieVueDuServeur(-42, rien, false, { cle: 'minecraft-hikari', enCours: 'minecraft-hikari' })).toBe('ce_jeu');
    // La carte de Palworld pendant la partie de Minecraft.
    expect(partieVueDuServeur(-2525584267351084, rien, true, { cle: 'palworld', enCours: 'minecraft-hikari' })).toBe('autre');
    // Sans partie de serveur : la règle d'avant (01/12) reste.
    expect(partieVueDuServeur(-42, rien, true, { cle: 'minecraft-hikari', enCours: null })).toBe('emulateur');
    expect(partieVueDuServeur(-42, { enJeu: 7, lancement: null }, true, { cle: 'minecraft-hikari', enCours: null })).toBe('autre');
    expect(partieVueDuServeur(-42, rien, false, { cle: 'minecraft-hikari', enCours: null })).toBeNull();
    // Les toasts des boutons inactifs.
    expect(messageBoutonInactif('en_cours', 'Minecraft')).toBe('▶ Minecraft est déjà en cours.');
    expect(messageBoutonInactif('prism_seul', 'Minecraft')).toBe('Prism Launcher est déjà ouvert : ferme-le, puis relance.');
    expect(PRISM_SEUL).toBe('Prism Launcher est déjà ouvert : ferme-le, puis relance.');
    expect(messageFinMinecraft('Minecraft')).toBe('Minecraft est fermé. Tu peux fermer la fenêtre de Prism Launcher.');
  });

  it('la fenêtre « 🎮 Rejoindre » : trois étapes, aucun Steam, rien à taper ; au canapé, clavier et souris et ⊞/Guide', () => {
    const srv = { nom: 'Hikari no Sekai', statut: 'en_ligne', jeu_nom: 'Minecraft' };
    const f = fenetreMinecraft(srv, { canape: false });
    expect(f.titre).toBe('🎮 Rejoindre Hikari no Sekai');
    expect(f.libelleValider).toBe('▶ Lancer Minecraft');
    expect(f.etapes).toEqual([
      { texte: 'Clique sur « ▶ Lancer Minecraft » : Minecraft s’ouvre et rejoint le serveur tout seul.' },
      { texte: 'Il se met d’abord à jour : ça peut prendre une minute.' },
      { texte: 'La première fois, Prism Launcher te demande ton compte Microsoft : connecte-toi dans sa fenêtre.' },
    ]);
    expect(f.message).toBe('');
    const tout = JSON.stringify(f);
    expect(tout).not.toContain('Steam');
    expect(tout).not.toContain('Tape l');
    expect(tout).not.toContain('mc1.');
    expect(f.etapes.every((e) => e.valeur === undefined)).toBe(true);
    const c = fenetreMinecraft(srv, { canape: true });
    // Au canapé : « Appuie » (comme Palworld), les deux autres étapes identiques.
    expect(c.etapes[0].texte).toBe('Appuie sur « ▶ Lancer Minecraft » : Minecraft s’ouvre et rejoint le serveur tout seul.');
    expect(c.etapes.slice(1)).toEqual(f.etapes.slice(1));
    expect(c.message).toContain('🖱 Minecraft se joue au clavier et à la souris.');
    expect(c.message).toContain('⊞/Guide pour revenir à Frogtend');
    expect(JSON.stringify(c)).not.toContain('Steam');
    expect(fenetreMinecraft({ ...srv, statut: 'demarre' }, { canape: false }).message).toBe('Le serveur démarre : il sera prêt dans une minute environ.');
  });
});

describe('les textes des serveurs', () => {
  it('le statut en mots simples ; un statut inconnu reste neutre, jamais vert', () => {
    expect(statutAffiche('en_ligne')).toEqual({ texte: 'Allumé', ton: 'ok' });
    expect(statutAffiche('demarre')).toEqual({ texte: 'Il démarre…', ton: 'warn' });
    expect(statutAffiche('arrete')).toEqual({ texte: 'Éteint', ton: '' });
    expect(statutAffiche('injoignable')).toEqual({ texte: 'Ne répond pas', ton: 'err' });
    expect(statutAffiche('inconnu')).toEqual({ texte: 'État inconnu', ton: '' });
    expect(statutAffiche('en_maintenance').ton).toBe('');
  });

  it('« depuis » en mots', () => {
    const t = 1_800_000_000;
    const m = (s: number) => (t + s) * 1000;
    expect(depuisTexte(null, m(0))).toBe('');
    expect(depuisTexte(t, m(30))).toBe('depuis moins d’une minute');
    expect(depuisTexte(t, m(-30))).toBe('depuis moins d’une minute');
    expect(depuisTexte(t, m(5 * 60))).toBe('depuis 5 min');
    expect(depuisTexte(t, m(2 * 3600 + 59))).toBe('depuis 2 h');
    expect(depuisTexte(t, m(86_400))).toBe('depuis 1 jour');
    expect(depuisTexte(t, m(3 * 86_400))).toBe('depuis 3 jours');
  });

  it('les joueurs : rien si le nombre n’est pas servi ; les noms seulement s’ils sont servis', () => {
    expect(joueursTexte({ nombre: 3, max: 20, noms: null })).toBe('👥 3 joueurs sur 20');
    expect(joueursTexte({ nombre: 0, max: 20, noms: null })).toBe('👥 0 joueur sur 20');
    expect(joueursTexte({ nombre: 1, max: null, noms: null })).toBe('👥 1 joueur');
    expect(joueursTexte({ nombre: null, max: null, noms: null })).toBe('');
    expect(nomsTexte({ nombre: 2, max: 20, noms: null })).toBe('');
    expect(nomsTexte({ nombre: 0, max: 20, noms: [] })).toBe('');
    expect(nomsTexte({ nombre: 2, max: 20, noms: ['Seb', 'Léa'] })).toBe('En jeu : Seb, Léa');
  });

  it('la demande en attente : la mienne, une autre, et son demandeur seulement s’il est servi', () => {
    expect(demandeTexte(null)).toBe('');
    expect(demandeTexte({ id: 4, cree_le: null, mienne: true, demandeur: null })).toBe('⏳ Tu as demandé le démarrage');
    expect(demandeTexte({ id: 4, cree_le: null, mienne: false, demandeur: null })).toBe('⏳ Démarrage demandé');
    expect(demandeTexte({ id: 4, cree_le: null, mienne: false, demandeur: 'Léa' })).toBe('⏳ Démarrage demandé par Léa');
  });

  it('l’image ne passe que par le cœur, et seulement si elle est servie par l’API', () => {
    expect(adresseImageServeur({ cle: 'minecraft-hikari', image: '/api/jeux/v1/serveurs/minecraft-hikari/image' }, 600)).toBe(
      'http://serveur.localhost/minecraft-hikari?largeur=600',
    );
    expect(adresseImageServeur({ cle: 'palworld', image: null }, 600)).toBeNull();
    // 4.41.5 : l'empreinte entre dans l'adresse (une image changée est relue par la page) ; sans image, rien.
    const image = '/api/jeux/v1/serveurs/minecraft-hikari/image';
    expect(adresseImageServeur({ cle: 'minecraft-hikari', image, image_empreinte: 'e7c8145d8f58b8fe3e4b7628' }, 800)).toBe(
      'http://serveur.localhost/minecraft-hikari?largeur=800&empreinte=e7c8145d8f58b8fe3e4b7628',
    );
    expect(adresseImageServeur({ cle: 'minecraft-hikari', image, image_empreinte: null }, 600)).toBe(
      'http://serveur.localhost/minecraft-hikari?largeur=600',
    );
    expect(adresseImageServeur({ cle: 'palworld', image: null, image_empreinte: 'e7c8145d8f58b8fe3e4b7628' }, 600)).toBeNull();
  });

  it('la ligne d’état : hors ligne (état vu à HH:MM), sans cache, relecture ratée', () => {
    const vue = Date.UTC(2026, 10, 29, 9, 5) / 1000;
    const l = (etat: LectureServeurs['etat'], vue_le: number | null = vue): LectureServeurs => ({ etat, vue_le, serveurs: [] });
    expect(etatAffiche(null, false, 0)).toBe('');
    expect(etatAffiche(l('ok'), false, vue * 1000)).toBe('');
    expect(etatAffiche(l('injoignable', null), false, 0)).toBe('Pas de connexion : l’état des serveurs n’est pas disponible pour l’instant.');
    const hh = new Date(vue * 1000).toLocaleTimeString('fr-FR', { hour: '2-digit', minute: '2-digit' });
    expect(etatAffiche(l('hors_ligne'), false, 0)).toBe(`📴 Firehouse ne répond pas : état vu à ${hh}.`);
    expect(etatAffiche(l('ok'), true, (vue + 7 * 60) * 1000)).toBe('⚠ État d’il y a 7 min.');
    expect(etatAffiche(l('ok'), true, (vue + 10) * 1000)).toBe('⚠ État d’il y a 1 min.');
  });
});

describe('la cadence du relevé', () => {
  const t = 1_000_000;
  it('60 s d’ordinaire', () => {
    expect(prochainReleve({ demarrage: false, echecs: 0, rapideDepuis: null, maintenant: t })).toEqual({ delai: 60_000, rapideDepuis: null });
  });
  it('20 s pendant un démarrage, 5 min au plus, puis 60 s ; et la fin du démarrage remet à zéro', () => {
    const a = prochainReleve({ demarrage: true, echecs: 0, rapideDepuis: null, maintenant: t });
    expect(a).toEqual({ delai: 20_000, rapideDepuis: t });
    expect(prochainReleve({ demarrage: true, echecs: 0, rapideDepuis: t, maintenant: t + 4 * 60_000 }).delai).toBe(20_000);
    expect(prochainReleve({ demarrage: true, echecs: 0, rapideDepuis: t, maintenant: t + 5 * 60_000 })).toEqual({ delai: 60_000, rapideDepuis: t });
    expect(prochainReleve({ demarrage: false, echecs: 0, rapideDepuis: t, maintenant: t + 6 * 60_000 })).toEqual({ delai: 60_000, rapideDepuis: null });
  });
  it('le délai double après chaque échec, plafond 5 min', () => {
    const d = (echecs: number) => prochainReleve({ demarrage: true, echecs, rapideDepuis: null, maintenant: t }).delai;
    expect([d(1), d(2), d(3), d(4), d(40)]).toEqual([120_000, 240_000, 300_000, 300_000, 300_000]);
  });
});

describe('la copie', () => {
  it('écrit le texte ; si le presse-papiers refuse, le repli ; et dit quand tout échoue', async () => {
    const writeText = vi.fn(async () => {});
    const repli = vi.fn(() => false);
    expect(await copier('pal-1.ecto1.me:8211', { writeText }, repli)).toBe(true);
    expect(writeText).toHaveBeenCalledWith('pal-1.ecto1.me:8211');
    expect(repli).not.toHaveBeenCalled();
    const refus = { writeText: async () => Promise.reject(new Error('refus')) };
    expect(await copier('x', refus, repli)).toBe(false);
    expect(repli).toHaveBeenCalledWith('x');
    expect(await copier('x', refus, () => true)).toBe(true);
    expect(await copier('x', null, () => true)).toBe(true);
    expect(await copier('x', null, () => false)).toBe(false);
  });

  it('le repli passe par un champ caché et la commande « copier », puis le retire', () => {
    const exec = vi.fn(() => true);
    Object.defineProperty(document, 'execCommand', { value: exec, configurable: true });
    let vu = '';
    exec.mockImplementation(() => {
      vu = (document.querySelector('textarea') as HTMLTextAreaElement | null)?.value ?? '';
      return true;
    });
    expect(copierParUnChamp('Pal-Secret-42')).toBe(true);
    expect(exec).toHaveBeenCalledWith('copy');
    expect(vu).toBe('Pal-Secret-42');
    expect(document.querySelector('textarea')).toBeNull();
    exec.mockImplementation(() => {
      throw new Error('non');
    });
    expect(copierParUnChamp('x')).toBe(false);
    expect(document.querySelector('textarea')).toBeNull();
  });
});

describe('un état ancien et le retour au canapé', () => {
  it('un état vu il y a un moment n’est jamais en vert, et dit quand il a été vu', () => {
    const vue = Date.UTC(2026, 10, 29, 9, 5) / 1000;
    const hh = new Date(vue * 1000).toLocaleTimeString('fr-FR', { hour: '2-digit', minute: '2-digit' });
    expect(statutAffiche('en_ligne', vue)).toEqual({ texte: `Allumé (vu à ${hh})`, ton: '' });
    expect(statutAffiche('injoignable', vue).ton).toBe('');
  });
  it('Échap quitte la vue des serveurs, sauf sous une fenêtre maison', () => {
    expect(echapQuitteLesServeurs('Escape', true, false)).toBe(true);
    expect(echapQuitteLesServeurs('Escape', true, true)).toBe(false);
    expect(echapQuitteLesServeurs('Escape', false, false)).toBe(false);
    expect(echapQuitteLesServeurs('Enter', true, false)).toBe(false);
  });
});

describe('SV2 : les actions d’une carte', () => {
  type S = Parameters<typeof actionsServeur>[0];
  const droits = (demander: boolean, valider: boolean) => ({ voir: true, demander, valider, piloter: false });
  const autre = { id: 1, cree_le: null, mienne: false, demandeur: null };
  const mienne = { id: 1, cree_le: null, mienne: true, demandeur: null };
  const gestes = (s: S, vuLe: number | null = null) => actionsServeur(s, vuLe).actions.map((a) => `${a.geste}:${a.libelle}:${a.primaire ? 'p' : 's'}`);

  it('arrêté, sans demande : demander (mineur) ou allumer (avancé/admin)', () => {
    expect(gestes({ statut: 'arrete', demande: null, droits: droits(true, false) })).toEqual(['demander:▶ Demander à l’allumer:p']);
    expect(gestes({ statut: 'arrete', demande: null, droits: droits(true, true) })).toEqual(['demander:▶ Allumer le serveur:p']);
  });
  it('rien à demander quand Firehouse ne le permet pas (la donnée décide, pas le statut seul)', () => {
    expect(gestes({ statut: 'arrete', demande: null, droits: droits(false, true) })).toEqual([]);
    for (const statut of ['en_ligne', 'demarre', 'injoignable', 'inconnu']) {
      expect(gestes({ statut, demande: null, droits: droits(true, true) })).toEqual([]);
    }
  });
  it('ma demande : l’annuler ; celle d’un autre : accepter puis refuser (valideur), sinon rien', () => {
    expect(gestes({ statut: 'arrete', demande: mienne, droits: droits(true, false) })).toEqual(['annuler:Annuler ma demande:s']);
    expect(gestes({ statut: 'arrete', demande: autre, droits: droits(true, true) })).toEqual([
      'valider:✅ Accepter et allumer:p',
      'refuser:✖ Refuser:s',
    ]);
    expect(gestes({ statut: 'arrete', demande: autre, droits: droits(true, false) })).toEqual([]);
    expect(gestes({ statut: 'arrete', demande: { ...autre, id: null }, droits: droits(true, true) })).toEqual([]);
  });
  it('un état ancien : aucun bouton, et la ligne « les boutons reviennent » seulement si une action le serait', () => {
    for (const s of [
      { statut: 'arrete', demande: null, droits: droits(true, false) },
      { statut: 'arrete', demande: mienne, droits: droits(true, false) },
      { statut: 'arrete', demande: autre, droits: droits(true, true) },
    ]) {
      expect(actionsServeur(s, 1_800_000_000)).toEqual({ actions: [], horsLigne: true });
    }
    expect(actionsServeur({ statut: 'en_ligne', demande: null, droits: droits(false, false) }, 1_800_000_000)).toEqual({ actions: [], horsLigne: false });
    expect(actionsServeur({ statut: 'arrete', demande: autre, droits: droits(true, false) }, 1_800_000_000).horsLigne).toBe(false);
    expect(ACTION_HORS_LIGNE).toBe('Les boutons reviennent quand Firehouse répond.');
  });
});

describe('SV2 : les messages, le motif', () => {
  const dem = (x: Partial<ResultatDemande>): ResultatDemande => ({ demarre: false, demande: 1, deja: false, motif: null, ...x });
  it('le toast après chaque geste', () => {
    expect(messageApresGeste('demander', dem({ motif: 'demande envoyée' }))).toBe('✅ Demande envoyée : elle doit être acceptée avant que le serveur s’allume.');
    expect(messageApresGeste('demander', dem({ demarre: true, demande: null, motif: 'démarrage lancé' }))).toBe('✅ Le serveur s’allume (environ une minute)');
    expect(messageApresGeste('demander', dem({ deja: true, motif: 'une demande est déjà en attente (faite par quelqu’un d’autre)' }))).toBe(
      'Une demande est déjà en attente (faite par quelqu’un d’autre)',
    );
    expect(messageApresGeste('demander', dem({ deja: true }))).toBe('Une demande est déjà en attente');
    expect(messageApresGeste('valider', { etat: 'demarree' })).toBe('✅ Le serveur s’allume (environ une minute)');
    expect(messageApresGeste('refuser', { etat: 'refusee' })).toBe('Demande refusée');
    expect(messageApresGeste('annuler', { etat: null })).toBe('Demande annulée');
  });
  it('un démarrage lancé force le relevé rapide', () => {
    expect(demarrageLance('valider', { etat: 'demarree' })).toBe(true);
    expect(demarrageLance('demander', dem({ demarre: true }))).toBe(true);
    expect(demarrageLance('demander', dem({}))).toBe(false);
    expect(demarrageLance('refuser', { etat: 'refusee' })).toBe(false);
  });
  it('le motif : null = ne pas refuser, "" = sans motif, coupé à 300 caractères', () => {
    expect(motifDeRefus(null)).toBeNull();
    expect(motifDeRefus('')).toBe('');
    expect(motifDeRefus('   ')).toBe('');
    expect(motifDeRefus('  Pas ce soir  ')).toBe('Pas ce soir');
    expect([...motifDeRefus('é'.repeat(400))!].length).toBe(300);
    expect([...motifDeRefus('🐸'.repeat(301))!].length).toBe(300);
  });
  it('au canapé : la sortie d’abord (un double A ne refuse jamais), puis trois motifs tout faits', () => {
    expect(MOTIFS_CANAPE.map((m) => m.libelle)).toEqual(['Ne pas refuser', 'Refuser sans motif', 'Pas maintenant', 'Il est trop tard']);
    expect(MOTIFS_CANAPE[0].valeur).toBeNull();
    expect(MOTIFS_CANAPE[1].valeur).toBe('');
  });
  it('la dernière demande traitée : seulement sans demande en attente et si l’état est du jour', () => {
    const dd = (etat: string, motif: string | null) => ({ statut: 'arrete', demande: null, derniere_demande: { id: 7, etat, motif, traite_le: null } });
    expect(derniereDemandeTexte(dd('refusee', 'pas ce soir'), null)).toBe('✖ Ta demande n’a pas été acceptée : pas ce soir');
    expect(derniereDemandeTexte(dd('refusee', null), null)).toBe('✖ Ta demande n’a pas été acceptée.');
    expect(derniereDemandeTexte(dd('refusee', '  '), null)).toBe('✖ Ta demande n’a pas été acceptée.');
    expect(derniereDemandeTexte(dd('echec', 'la machine ne répond pas'), null)).toBe('⚠ Le serveur n’a pas pu démarrer : la machine ne répond pas');
    expect(derniereDemandeTexte(dd('echec', null), null)).toBe('⚠ Le serveur n’a pas pu démarrer.');
    for (const etat of ['demarree', 'annulee', 'perdue']) expect(derniereDemandeTexte(dd(etat, 'x'), null)).toBe('');
    expect(derniereDemandeTexte(dd('refusee', 'x'), 1_800_000_000)).toBe('');
    expect(derniereDemandeTexte({ ...dd('refusee', 'x'), demande: { id: 8, cree_le: null, mienne: true, demandeur: null } }, null)).toBe('');
    expect(derniereDemandeTexte({ statut: 'arrete', demande: null, derniere_demande: null }, null)).toBe('');
    // Le serveur allumé (ou qui démarre) depuis : la ligne est sans objet.
    for (const statut of ['en_ligne', 'demarre']) expect(derniereDemandeTexte({ ...dd('echec', 'x'), statut }, null)).toBe('');
    for (const statut of ['injoignable', 'inconnu']) expect(derniereDemandeTexte({ ...dd('echec', 'x'), statut }, null)).not.toBe('');
  });
});

describe('SV3 : éteindre, redémarrer', () => {
  type S = Parameters<typeof actionsServeur>[0];
  const droits = (piloter: boolean, valider = true) => ({ voir: true, demander: false, valider, piloter });
  const gestes = (s: S, vuLe: number | null = null, enCours: GestePilotage | null = null) =>
    actionsServeur(s, vuLe, enCours).actions.map((a) => `${a.geste}:${a.libelle}:${a.danger ? 'd' : a.primaire ? 'p' : 's'}`);

  it('allumé ou qui démarre, avec piloter : Redémarrer puis Éteindre (rouge, en dernier)', () => {
    for (const statut of ['en_ligne', 'demarre']) {
      expect(gestes({ statut, demande: null, droits: droits(true) })).toEqual(['redemarrer:🔄 Redémarrer:s', 'arreter:⏹ Éteindre:d']);
    }
  });
  it('jamais sur un serveur arrêté, injoignable ou inconnu, ni sans piloter, ni avec un état ancien, ni pendant un geste', () => {
    for (const statut of ['arrete', 'injoignable', 'inconnu', 'en_maintenance']) {
      expect(gestes({ statut, demande: null, droits: droits(true) })).toEqual([]);
    }
    expect(gestes({ statut: 'en_ligne', demande: null, droits: droits(false) })).toEqual([]);
    expect(actionsServeur({ statut: 'en_ligne', demande: null, droits: droits(true) }, 1_800_000_000)).toEqual({ actions: [], horsLigne: true });
    expect(gestes({ statut: 'en_ligne', demande: null, droits: droits(true) }, null, 'arreter')).toEqual([]);
    // Arrêté avec demande d'allumage : le pilotage n'y ajoute rien.
    expect(gestes({ statut: 'arrete', demande: null, droits: { voir: true, demander: true, valider: true, piloter: true } })).toEqual([
      'demander:▶ Allumer le serveur:p',
    ]);
    expect(pilotable({ statut: 'demarre', droits: droits(true) })).toBe(true);
    expect(pilotable({ statut: 'arrete', droits: droits(true) })).toBe(false);
  });
  it('la confirmation selon les joueurs servis (la donnée décide, jamais le grade)', () => {
    const c = (nombre: number | null, noms: string[] | null, g: GestePilotage = 'arreter') =>
      confirmationPilotage(g, { nom: 'Hikari no Sekai', joueurs: { nombre, max: 20, noms } });
    const fin = 'Les joueurs connectés sont prévenus en jeu quelques secondes avant ; le monde est sauvegardé avant l’arrêt.';
    expect(c(null, null)).toEqual({ titre: '⏹ Éteindre Hikari no Sekai ?', message: fin, libelleValider: 'Éteindre' });
    expect(c(0, []).message).toBe('Personne n’est connecté. Le monde est sauvegardé avant l’arrêt.');
    expect(c(0, null, 'redemarrer').message).toBe('Personne n’est connecté. Le monde est sauvegardé avant le redémarrage.');
    expect(c(null, null, 'redemarrer').message).toBe(
      'Les joueurs connectés sont prévenus en jeu quelques secondes avant ; le monde est sauvegardé avant le redémarrage.',
    );
    expect(c(1, null).message).toBe(`1 joueur connecté.\n${fin}`);
    expect(c(1, ['Zoé']).message).toBe(`1 joueur connecté : Zoé.\n${fin}`);
    expect(c(3, ['A', 'B', 'C']).message).toBe(`3 joueurs connectés : A, B, C.\n${fin}`);
    expect(c(3, null).message).toBe(`3 joueurs connectés.\n${fin}`);
    expect(c(3, []).message).toBe(`3 joueurs connectés.\n${fin}`);
    const r = c(2, null, 'redemarrer');
    expect(r.titre).toBe('🔄 Redémarrer Hikari no Sekai ?');
    expect(r.libelleValider).toBe('Redémarrer');
    expect(r.message).toBe('2 joueurs connectés.\nLes joueurs connectés sont prévenus en jeu quelques secondes avant ; le monde est sauvegardé avant le redémarrage.');
  });
  it('la pastille pendant le geste, les toasts, et le relevé rapide après un redémarrage', () => {
    expect(statutPendantGeste('arreter')).toEqual({ texte: '⏹ Il s’arrête… (jusqu’à une minute)', ton: 'warn' });
    expect(statutPendantGeste('redemarrer')).toEqual({ texte: '🔄 Il redémarre… (une minute ou deux)', ton: 'warn' });
    expect(messageApresGeste('arreter', { geste: 'arreter' })).toBe('✅ Serveur éteint.');
    expect(messageApresGeste('redemarrer', { geste: 'redemarrer' })).toBe('✅ Le serveur redémarre (environ une minute).');
    expect(demarrageLance('redemarrer', { geste: 'redemarrer' })).toBe(true);
    expect(demarrageLance('arreter', { geste: 'arreter' })).toBe(false);
    expect(estPilotage('arreter') && estPilotage('redemarrer') && !estPilotage('demander')).toBe(true);
  });
});

describe('SV4 : le bloc « Pour jouer » et la fenêtre « Comment rejoindre »', () => {
  /** La recette réelle de Palworld, lue par le cœur (`serveurs::JeuServeur`). */
  const PAL: JeuServeur = {
    jeu: 'Palworld',
    boutique: 'steam',
    appid: '1623730',
    adresse: 'pal-1.ecto1.me:8211',
    a_la_main: 'dans le jeu : « Rejoindre une partie multijoueur », puis saisir l’adresse',
  };
  const s = (statut: string, jouer: JeuServeur | null = PAL, hors = false) => ({ statut, jouer, recette_hors_contrat: hors, jeu_nom: 'Palworld' });
  const bloc = (statut: string, etat: EtatJeu | null, o: { vuLe?: number | null; partie?: PartieVue; ailleurs?: boolean; jouer?: JeuServeur | null; hors?: boolean } = {}) =>
    blocJouer({ s: s(statut, o.jouer === undefined ? PAL : o.jouer, o.hors), etat, vuLe: o.vuLe ?? null, partie: o.partie ?? null, primaireAilleurs: o.ailleurs ?? false });
  const boutons = (b: ReturnType<typeof bloc>) => b?.boutons.map((x) => `${x.libelle}${x.primaire ? ' [P]' : ''}${x.inactif ? ' [inactif]' : ''}`) ?? null;

  it('allumé : Installer ou Jouer est LE bouton principal ; qui démarre : jamais principal ; éteint : jamais Jouer', () => {
    expect(boutons(bloc('en_ligne', 'pas_installe'))).toEqual(['⬇ Installer Palworld [P]']);
    expect(boutons(bloc('en_ligne', 'pret'))).toEqual(['▶ Jouer [P]']);
    expect(boutons(bloc('en_ligne', 'mise_a_jour'))).toEqual(['▶ Jouer (Steam fera d’abord une mise à jour) [P]']);
    expect(boutons(bloc('demarre', 'pret'))).toEqual(['▶ Jouer']);
    expect(boutons(bloc('demarre', 'pas_installe'))).toEqual(['⬇ Installer Palworld']);
    // Éteint : le principal reste « Demander / Allumer » de la rangée du serveur ; Installer possible, Jouer jamais.
    expect(boutons(bloc('arrete', 'pas_installe'))).toEqual(['⬇ Installer Palworld']);
    expect(bloc('arrete', 'pret')).toBeNull();
    expect(bloc('arrete', 'mise_a_jour')).toBeNull();
    expect(bloc('injoignable', 'pret')).toBeNull();
    // Un principal déjà dans la rangée du serveur : aucun ici.
    expect(boutons(bloc('en_ligne', 'pret', { ailleurs: true }))).toEqual(['▶ Jouer']);
  });

  it('Steam absent, en téléchargement, déjà ouvert, partie en cours : jamais un bouton mort sans explication', () => {
    expect(bloc('en_ligne', 'steam_absent')).toEqual({
      ligne: '⚠ Il faut Steam pour jouer à Palworld',
      boutons: [{ geste: 'aide', libelle: '❓ Comment faire', primaire: false, inactif: false }],
    });
    expect(boutons(bloc('arrete', 'steam_absent'))).toEqual(['❓ Comment faire']);
    expect(boutons(bloc('en_ligne', 'en_telechargement'))).toEqual(['⏳ Steam installe Palworld… [inactif]']);
    // Ouvert mais pas suivi par Frogtend : « ▶ Reprendre la partie », actif (attente des boutiques, 30/11) ; « ▶ En
    // cours » seulement quand Frogtend suit une partie.
    expect(boutons(bloc('en_ligne', 'deja_ouvert'))).toEqual(['▶ Reprendre la partie [P]']);
    expect(boutons(bloc('demarre', 'deja_ouvert'))).toEqual(['▶ Reprendre la partie']);
    expect(bloc('en_ligne', 'deja_ouvert')?.boutons[0].geste).toBe('reprendre');
    expect(boutons(bloc('en_ligne', 'deja_ouvert', { partie: 'ce_jeu' }))).toEqual(['▶ En cours [inactif]']);
    expect(bloc('arrete', 'deja_ouvert')).toBeNull();
    expect(boutons(bloc('en_ligne', 'pret', { partie: 'ce_jeu' }))).toEqual(['▶ En cours [inactif]']);
    expect(boutons(bloc('demarre', 'mise_a_jour', { partie: 'ce_jeu' }))).toEqual(['▶ En cours [inactif]']);
    // 01/12 : la partie d'un AUTRE jeu ne dit jamais « ▶ En cours » sur cette carte : un libellé neutre, inactif.
    expect(boutons(bloc('en_ligne', 'pret', { partie: 'autre' }))).toEqual(['⏸ Une autre partie est en cours [inactif]']);
    expect(boutons(bloc('en_ligne', 'deja_ouvert', { partie: 'autre' }))).toEqual(['⏸ Une autre partie est en cours [inactif]']);
    expect(bloc('en_ligne', 'pret', { partie: 'autre' })?.boutons[0].geste).toBe('autre_partie');
    // Installer reste possible pendant une partie.
    expect(boutons(bloc('en_ligne', 'pas_installe', { partie: 'ce_jeu' }))).toEqual(['⬇ Installer Palworld [P]']);
    expect(boutons(bloc('en_ligne', 'pas_installe', { partie: 'autre' }))).toEqual(['⬇ Installer Palworld [P]']);
    expect(messageBoutonInactif('attente', 'Palworld')).toBe('⏳ Steam installe Palworld : regarde sa fenêtre Téléchargements.');
    expect(messageBoutonInactif('en_cours', 'Palworld')).toBe('▶ Palworld est déjà en cours.');
    expect(messageBoutonInactif('autre_partie', 'Palworld')).toBe('⏸ Une autre partie est en cours : quitte-la pour jouer à Palworld.');
  });

  it('la partie vue par une carte : celle de SON jeu (id local servi par le cœur), une autre, un émulateur seul, ou rien (01/12)', () => {
    const p = (enJeu: number | null, lancement: number | null = null) => ({ enJeu, lancement });
    expect(partieVueDuServeur(-42, p(null), false)).toBeNull();
    expect(partieVueDuServeur(-42, p(-42), true)).toBe('ce_jeu');
    expect(partieVueDuServeur(-42, p(null, -42), true)).toBe('ce_jeu');
    expect(partieVueDuServeur(-42, p(7), true)).toBe('autre');
    expect(partieVueDuServeur(-42, p(7, -42), true)).toBe('autre');
    // Aucun id servi (cache ancien) : jamais « ce jeu ».
    expect(partieVueDuServeur(undefined, p(-42), true)).toBe('autre');
    expect(partieVueDuServeur(null, p(-42), true)).toBe('autre');
    // Aucune partie, mais le lancement est impossible : un émulateur ouvert seul.
    expect(partieVueDuServeur(-42, p(null), true)).toBe('emulateur');
    expect(boutons(bloc('en_ligne', 'pret', { partie: 'emulateur' }))).toEqual(['⏸ Un émulateur est ouvert [inactif]']);
    expect(bloc('en_ligne', 'deja_ouvert', { partie: 'emulateur' })?.boutons[0].geste).toBe('emulateur_ouvert');
    expect(messageBoutonInactif('emulateur_ouvert', 'Palworld')).toBe('⏸ Un émulateur est ouvert : ferme-le pour jouer à Palworld.');
  });

  it('pas de bloc : état ancien, pas de recette de SV4 (Minecraft), état pas encore lu ; une recette hors contrat : une ligne neutre', () => {
    expect(bloc('en_ligne', 'pret', { vuLe: 1 })).toBeNull();
    expect(bloc('en_ligne', 'pret', { jouer: null })).toBeNull();
    expect(bloc('en_ligne', null)).toBeNull();
    expect(bloc('en_ligne', null, { jouer: null, hors: true })).toEqual({ ligne: RECETTE_HORS_CONTRAT, boutons: [] });
    expect(bloc('en_ligne', null, { jouer: null, hors: true, vuLe: 1 })).toBeNull();
    // Le nom du jeu vient de la recette, sinon du nom servi dans la liste (jamais écrit en dur).
    expect(boutons(bloc('en_ligne', 'pas_installe', { jouer: { ...PAL, jeu: '' } }))).toEqual(['⬇ Installer Palworld [P]']);
    expect(boutons(bloc('en_ligne', 'pas_installe', { jouer: { ...PAL, jeu: 'Autre Jeu' } }))).toEqual(['⬇ Installer Autre Jeu [P]']);
  });

  it('« Comment rejoindre » : les étapes, l’adresse et le mot de passe en clair ; le texte servi repris', () => {
    const srv = { nom: 'Hikari no Sekai — Palworld', statut: 'en_ligne', mot_de_passe: 'Pal-Secret-42', jeu_nom: 'Palworld' };
    const f = fenetreRejoindre(srv, PAL, { canape: false, miseAJour: false });
    expect(f.titre).toBe('🎮 Rejoindre Hikari no Sekai — Palworld');
    expect(f.libelleValider).toBe('▶ Lancer Palworld');
    expect(f.message).toBe('');
    expect(f.etapes).toEqual([
      { texte: 'Clique sur « ▶ Lancer Palworld » : Palworld s’ouvre par Steam.' },
      { texte: 'Dans le jeu : « Rejoindre une partie multijoueur », puis saisir l’adresse.' },
      { texte: 'Tape l’adresse :', valeur: 'pal-1.ecto1.me:8211' },
      { texte: 'Puis le mot de passe :', valeur: 'Pal-Secret-42' },
    ]);
    // Au canapé, le même mot de passe en clair ; serveur qui démarre et mise à jour : dits.
    const c = fenetreRejoindre({ ...srv, statut: 'demarre' }, PAL, { canape: true, miseAJour: true });
    expect(c.etapes[0].texte).toBe('Appuie sur « ▶ Lancer Palworld » : Palworld s’ouvre par Steam.');
    expect(c.etapes[3].valeur).toBe('Pal-Secret-42');
    expect(c.message).toBe('Le serveur démarre : il sera prêt dans une minute environ.\nSteam fera d’abord une mise à jour : ça peut prendre quelques minutes.');
    // Sans mot de passe, sans texte servi.
    const sans = fenetreRejoindre({ ...srv, mot_de_passe: null }, { ...PAL, a_la_main: null }, { canape: false, miseAJour: false });
    expect(sans.etapes).toHaveLength(3);
    expect(sans.etapes[1].texte).toBe('Dans Palworld, choisis de rejoindre une partie multijoueur.');
    expect(fenetreRejoindre(srv, { ...PAL, a_la_main: 'fais ceci !' }, { canape: false, miseAJour: false }).etapes[1].texte).toBe('Fais ceci !');
  });

  it('Steam absent : une explication, rien ne se télécharge ; installer : Steam dit la taille', () => {
    expect(aideSteam('Palworld')).toEqual({
      titre: '❓ Il faut Steam pour jouer à Palworld',
      message: 'Demande à un adulte d’installer Steam et de s’y connecter.\nEnsuite, reviens ici : le bouton pour installer Palworld apparaîtra.',
    });
    expect(confirmationInstallation('Palworld', false, 'CANAPE')).toEqual({
      titre: '⬇ Installer Palworld ?',
      message: 'Steam va t’indiquer la taille et te demander de confirmer.',
      libelleValider: '⬇ Installer',
    });
    expect(confirmationInstallation('Palworld', true, 'CANAPE').message).toBe('Steam va t’indiquer la taille et te demander de confirmer.\nCANAPE');
  });
});

describe('SV7 : ranger Minecraft Hikari dans Frogtend (textes purs)', () => {
  const PROGRAMME: ProgrammeServeur = { programme: 'prismlauncher.exe', arguments: [], appid_existant: '{6F1B6C5E-8A2D-4C3F-9B7E-48A1C9D0E2F1}', version_installeur: 'x' };
  type O = { statut?: string; hors?: boolean; nePlus?: boolean; rangement?: VueRangement | null; enCours?: boolean; canape?: boolean; partie?: PartieVue; nouvelleVersion?: boolean };
  const bloc = (etat: EtatMinecraft, o: O = {}) =>
    blocMinecraft({
      s: { statut: o.statut ?? 'en_ligne', programme: PROGRAMME, jeu_nom: 'Minecraft' },
      etat,
      vuLe: null,
      partie: o.partie ?? null,
      primaireAilleurs: false,
      nouvelleVersion: o.nouvelleVersion,
      horsFrogtend: o.hors,
      nePlusProposer: o.nePlus,
      rangement: o.rangement,
      rangementEnCours: o.enCours,
      canape: o.canape,
    });
  const LIGNE = 'Minecraft Hikari est rangé hors de Frogtend. Tu peux jouer comme ça, ou le ranger avec tes autres jeux.';
  const RANGER = { geste: 'ranger', libelle: '📦 Ranger dans Frogtend', primaire: false, inactif: false };
  const JOUER = { geste: 'jouer', libelle: '▶ Jouer', primaire: true, inactif: false };
  const vueR = (etat: VueRangement['etat'], x: Partial<VueRangement> = {}): VueRangement => ({ etat, apres_retrait: true, abri_octets: 1288490188, abri_effacable: false, ...x });

  it('hors de Frogtend : au bureau la ligne, « ▶ Jouer » principal et « 📦 Ranger » secondaire ; serveur éteint, le bouton seul', () => {
    expect(bloc('pret', { hors: true })).toEqual({ ligne: LIGNE, boutons: [JOUER, RANGER] });
    expect(bloc('pret', { hors: true, statut: 'arrete' })).toEqual({ ligne: LIGNE, boutons: [RANGER] });
    expect(bloc('pret', { hors: true, nouvelleVersion: true })?.ligne).toBe(`${LIGNE}\nUne nouvelle version de Minecraft Hikari existe ; Frogtend saura bientôt la poser. Tu peux jouer avec la tienne.`);
    // Le jeu ouvert, ou une partie : la ligne, jamais le bouton.
    expect(bloc('deja_ouvert', { hors: true })?.boutons.map((b) => b.geste)).toEqual(['reprendre']);
    expect(bloc('pret', { hors: true, partie: 'autre' })?.boutons.map((b) => b.geste)).toEqual(['autre_partie']);
    // Caché (le cœur ne dit pas hors_frogtend) ou « ne plus me le proposer » : rien de plus que SV5.
    expect(bloc('pret')).toEqual({ ligne: '', boutons: [JOUER] });
    expect(bloc('pret', { hors: true, nePlus: true })).toEqual({ ligne: '', boutons: [JOUER] });
    expect(bloc('pret', { hors: true, nePlus: true, statut: 'arrete' })).toBeNull();
  });

  it('interrompu AVANT le retrait : « ▶ Jouer » reste principal, finir et remettre en secondaire ; au canapé la ligne et Jouer', () => {
    const v = vueR('interrompu', { apres_retrait: false });
    expect(bloc('pret', { rangement: v })).toEqual({
      ligne: '⚠ Le rangement de Minecraft Hikari a été interrompu. Tes affaires sont en sécurité.',
      boutons: [
        JOUER,
        { geste: 'finir_rangement', libelle: '▶ Finir le rangement', primaire: false, inactif: false },
        { geste: 'remettre', libelle: '↩ Remettre comme avant', primaire: false, inactif: false },
      ],
    });
    expect(bloc('pret', { rangement: v, canape: true })).toEqual({ ligne: ligneRangementInterrompuCanape('Minecraft Hikari'), boutons: [JOUER] });
    // I-a : interrupteur fermé, jamais « ▶ Finir » avant le retrait — seulement « ↩ Remettre », « ▶ Jouer » ouvert.
    expect(
      blocMinecraft({ s: { statut: 'en_ligne', programme: PROGRAMME, jeu_nom: 'Minecraft' }, etat: 'pret', vuLe: null, partie: null, primaireAilleurs: false, rangement: v, rangementOuvert: false })?.boutons.map((b) => b.geste),
    ).toEqual(['jouer', 'remettre']);
    expect(bloc('installation', { rangement: vueR('interrompu'), canape: true })).toEqual({ ligne: ligneRangementInterrompuCanape('Minecraft Hikari'), boutons: [] });
  });

  it('l’état « installation » qui ne se relit pas : « ↻ Relire », jamais « ⏳ » pour toujours', () => {
    expect(blocMinecraft({ s: { statut: 'en_ligne', programme: PROGRAMME, jeu_nom: 'Minecraft' }, etat: 'installation', vuLe: null, partie: null, primaireAilleurs: false, lectureRatee: true })).toEqual({
      ligne: '⚠ Frogtend n’a pas pu relire l’état de Minecraft Hikari.',
      boutons: [{ geste: 'relire_etat', libelle: '↻ Relire', primaire: false, inactif: false }],
    });
  });

  it('pendant une partie : jamais la ligne « Tu peux jouer comme ça, ou le ranger » sans son bouton', () => {
    expect(bloc('pret', { hors: true, partie: 'autre' })?.ligne).toBe('');
    expect(bloc('deja_ouvert', { hors: true })?.ligne).toBe('');
  });

  it('au canapé : la ligne seule, jamais de bouton de rangement', () => {
    expect(bloc('pret', { hors: true, canape: true })).toEqual({ ligne: 'Minecraft Hikari est rangé hors de Frogtend : pour le ranger, ouvre Frogtend sur l’ordinateur.', boutons: [JOUER] });
    expect(bloc('pret', { hors: true, canape: true, statut: 'arrete' })?.boutons).toEqual([]);
  });

  it('pendant le rangement : un bouton inactif, rien d’autre ; interrompu : finir ou remettre au bureau, la ligne seule au canapé', () => {
    const enCours = { ligne: '', boutons: [{ geste: 'rangement_en_cours', libelle: '⏳ Rangement de Minecraft Hikari…', primaire: false, inactif: true }] };
    expect(bloc('pret', { enCours: true })).toEqual(enCours);
    expect(bloc('installation', { rangement: vueR('en_cours') })).toEqual(enCours);
    const ligne = '⚠ Le rangement de Minecraft Hikari a été interrompu. Tes affaires sont en sécurité.';
    expect(bloc('installation', { rangement: vueR('interrompu') })).toEqual({
      ligne,
      boutons: [
        { geste: 'finir_rangement', libelle: '▶ Finir le rangement', primaire: true, inactif: false },
        { geste: 'remettre', libelle: '↩ Remettre comme avant', primaire: false, inactif: false },
      ],
    });
    expect(bloc('installation', { rangement: vueR('interrompu'), canape: true })).toEqual({ ligne: ligneRangementInterrompuCanape('Minecraft Hikari'), boutons: [] });
  });

  it('fini : la copie gardée ; « 🗑 Effacer la copie de sécurité » seulement après une partie réussie, au bureau', () => {
    expect(bloc('pret', { rangement: vueR('fini') })).toEqual({ ligne: '', boutons: [JOUER] });
    const effacer = { geste: 'effacer_abri', libelle: '🗑 Effacer la copie de sécurité (1,2 Go)', primaire: false, inactif: false };
    expect(bloc('pret', { rangement: vueR('fini', { abri_effacable: true }) })).toEqual({ ligne: '', boutons: [JOUER, effacer] });
    expect(bloc('pret', { rangement: vueR('fini', { abri_effacable: true }), statut: 'arrete' })).toEqual({ ligne: '', boutons: [effacer] });
    expect(bloc('pret', { rangement: vueR('fini', { abri_effacable: true }), canape: true })?.boutons).toEqual([JOUER]);
    expect(bloc('pret', { rangement: vueR('fini', { abri_effacable: true }), partie: 'ce_jeu' })?.boutons.map((b) => b.geste)).toEqual(['en_cours']);
  });

  it('les textes exacts : la fenêtre, les issues, la fermeture', () => {
    const f = fenetreRangement({ nom: 'Minecraft Hikari', dossier: 'E:\\Jeux\\serveurs\\minecraft-hikari', besoin: 5.8 * 1024 ** 3, lecteur: 'E:', installeur: 0, minutes: 7 });
    expect(f.titre).toBe('📦 Ranger Minecraft Hikari dans Frogtend ?');
    expect(f.message.split('\n')).toEqual([
      'Frogtend va déplacer Minecraft Hikari dans E:\\Jeux\\serveurs\\minecraft-hikari.',
      'Tu gardes ta connexion Microsoft, tes mondes, tes cartes, tes captures et tes réglages ; le reste de l’ancien dossier reste dans la copie de sécurité.',
      'Il faut 5,8 Go libres sur E: : une copie de sécurité est faite d’abord ; après ta prochaine partie, Frogtend te proposera de l’effacer.',
      'Ça prend environ 7 minutes : ne ferme pas Frogtend et ne joue pas pendant ce temps.',
      'Les raccourcis du Bureau et du menu Démarrer continueront de marcher.',
      '⚠ La première fois que tu joueras ensuite, Windows demandera d’autoriser Java : choisis « Autoriser ». Il peut demander le mot de passe d’un adulte (administrateur). Si personne ne l’a, laisse Minecraft où il est.',
    ]);
    expect(f.options.map((o) => o.libelle)).toEqual(['📦 Ranger dans Frogtend', 'Le laisser où il est', 'Le laisser où il est (ne plus me le proposer)']);
    expect(f.options.filter((o) => o.premier).map((o) => o.valeur)).toEqual(['laisser']); // le focus d’office sur le choix prudent
    expect(fenetreRangement({ nom: 'M', dossier: 'D:\\J', besoin: 1, lecteur: 'D:', installeur: 0, minutes: 1 }).message).toContain('Ça prend environ 1 minute : ne ferme pas');
    expect(messageRange('Minecraft Hikari')).toBe('✅ Minecraft Hikari est rangé dans Frogtend.');
    expect(messageRemis('Minecraft Hikari')).toBe('Minecraft Hikari est revenu à sa place : tu peux jouer comme avant. Rien n’a été perdu.');
    expect(messageRemisRate('Minecraft Hikari', 'D:\\A')).toBe('⚠ Minecraft Hikari n’a pas pu être rangé. Tes mondes, tes cartes et ta connexion sont gardés dans D:\\A. Ne supprime pas ce dossier. Demande de l’aide à la personne qui s’occupe de Frogtend.');
    expect(messageRemisRate('Minecraft Hikari', null)).toBe('⚠ Minecraft Hikari n’a pas pu être rangé. Tes mondes, tes cartes et ta connexion sont gardés dans la copie de sécurité de Frogtend. Demande de l’aide à la personne qui s’occupe de Frogtend.');
    expect(messageRemisRate('Minecraft Hikari', ' ')).not.toContain('gardés dans .');
    expect(messageRangementEnCours('Minecraft Hikari')).toBe('⏳ Minecraft Hikari est en train d’être rangé : attends la fin.');
    expect(avertissementSortieRangement('Minecraft Hikari')).toBe('« Minecraft Hikari » est en train d’être copié : si tu fermes, ton jeu ne bouge pas ; au prochain démarrage, Frogtend te proposera de finir ou de tout remettre comme avant.');
    expect(blocageSortieRangement('Minecraft Hikari')).toBe('Minecraft Hikari est à moitié rangé : laisse-le finir.');
    expect(TITRE_ATTENDS_LA_FIN).toBe('⏳ Attends la fin');
    expect(messageAccordARedemander('installer', 'Minecraft Hikari')).toBe('Le dossier des jeux a changé depuis ton accord : appuie de nouveau sur « ⬇ Installer Minecraft Hikari » pour voir le nouveau.');
    expect(messageAccordARedemander('ranger', 'Minecraft Hikari')).toBe('Le dossier des jeux a changé depuis ton accord : appuie de nouveau sur « 📦 Ranger dans Frogtend » pour voir le nouveau.');
    expect(messageNouvelInstalleur('Minecraft Hikari')).toBe('Firehouse propose un nouvel installeur de Minecraft Hikari : appuie de nouveau sur « ⬇ Installer Minecraft Hikari ».');
    // Effacer : jamais « n'est plus utile » ; ce qui n'est QUE dans la copie est dit.
    const e0 = confirmationEffacerAbri('Minecraft Hikari', 1288490188);
    expect(e0.message).toBe('Ta partie de Minecraft Hikari a bien marché depuis le rangement : tu peux effacer sa copie de sécurité (1,2 Go).');
    const e2 = confirmationEffacerAbri('Minecraft Hikari', 1288490188, 2);
    expect(e2.message.split('\n')[1]).toBe('2 fichiers ne sont que dans la copie (par exemple une autre instance de Prism).');
    expect(`${e0.message}${e2.message}`).not.toContain('plus utile');
    expect(ligneRangementInterrompuCanape('Minecraft Hikari')).toBe('⚠ Le rangement de Minecraft Hikari a été interrompu. Tes affaires sont en sécurité : pour le finir, ouvre Frogtend sur l’ordinateur.');
    expect(RAPPEL_JAVA_CANAPE).toBe('Fais ta première partie depuis l’ordinateur : Windows y demandera d’autoriser Java.');
    expect(messageInterrompu('Minecraft Hikari', null).split('\n')[0]).toBe('⚠ Le rangement de Minecraft Hikari a été interrompu. Tes affaires sont en sécurité.');
  });

  it('la progression : les étapes du rangement, dites en mots (jamais « 0 o » quand rien ne se compte)', () => {
    expect(etatProgres({ etape: 'copie', faits: 0, total: 1024, debit: 0 }, false).etape).toBe('Copie de sécurité');
    expect(etatProgres({ etape: 'verification_copie', faits: 512, total: 1024, debit: 0 }, false)).toMatchObject({ etape: 'Vérification de la copie', pourcent: 50 });
    expect(etatProgres({ etape: 'retrait_ancien', faits: 0, total: 0, debit: 0 }, false)).toEqual({ etape: 'Retrait de l’ancien dossier', chiffres: 'ça peut prendre quelques minutes', pourcent: -1 });
    expect(etatProgres({ etape: 'remise_affaires', faits: 3, total: 10, debit: 0 }, false)).toMatchObject({ etape: 'Remise de tes affaires', chiffres: '3 fichiers sur 10' });
    expect(etatProgres({ etape: 'verification_finale', faits: 0, total: 0, debit: 0 }, false)).toMatchObject({ etape: 'Vérification', pourcent: -1 });
  });
});
