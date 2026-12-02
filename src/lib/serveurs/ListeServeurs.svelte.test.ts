// 🕹 La liste des serveurs (contrat 1.56, SV1) : les cartes selon les données (noms seulement s'ils sont servis), le mot
// de passe masqué puis affiché, la copie, le hors-ligne, la relecture qui garde les données, le 401 qui arrête tout, et
// aucun relevé pendant une partie. SV2 : les boutons selon les données, l'envoi (« ⏳ Envoi… », double appui), le toast
// puis la relecture, le motif du refus, le résultat inconnu, le 401, le focus rendu, la vue détruite pendant l'envoi.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import { tick } from 'svelte';
import type { LectureServeurs, ResultatDemande, ResultatGeste, Serveur } from './serveurs';

// La partie suivie par Frogtend, RÉACTIVE (comme la vraie) : sa fin se voit sur la carte (01/12).
const partie = $state({ enJeu: null as number | null, lancement: null as number | null });
/** Un émulateur ouvert seul (sans partie) : le lancement est impossible (`seul.ts`). */
const emulateurSeul = $state({ ouvert: false });
/** SV7 : les réglages de ce PC (`etat.pc`), réactifs. */
const pcReactif = $state({ valeur: { rangementsRefuses: [] as { cle: string; nom: string }[] } });

const {
  lister,
  toast,
  demanderSv,
  gesteSv,
  piloterSv,
  demanderFenetre,
  choisirFenetre,
  confirmerFenetre,
  etat,
  etatJeuSv,
  installerSv,
  preparerSv,
  informerFenetre,
  rejoindreFenetre,
  jouerJeu,
  recharger,
  etatMcSv,
  jouerMcSv,
  reprendreMcSv,
  preparerMcSv,
  installerMcSv,
  installationMcSv,
  avecProgresFn,
  preparerRgSv,
  rangerSv,
  finirRgSv,
  remettreSv,
  effacerAbriSv,
  ouvrirAbriSv,
  reglerPcFn,
  interrupteurSv,
} = vi.hoisted(() => ({
  interrupteurSv: vi.fn<() => Promise<boolean>>(),
  preparerRgSv: vi.fn<(profil: string, cle: string) => Promise<unknown>>(),
  rangerSv: vi.fn<(profil: string, cle: string, ancien: string, dossier: string, sha256: string, suivi: number) => Promise<unknown>>(),
  finirRgSv: vi.fn<(profil: string, cle: string, suivi: number) => Promise<unknown>>(),
  remettreSv: vi.fn<(profil: string, cle: string, suivi: number) => Promise<unknown>>(),
  effacerAbriSv: vi.fn<(profil: string, cle: string) => Promise<number>>(),
  ouvrirAbriSv: vi.fn<(profil: string, cle: string) => Promise<void>>(),
  reglerPcFn: vi.fn<(chemin: string, valeur: unknown) => Promise<void>>(),
  lister: vi.fn<() => Promise<LectureServeurs>>(),
  toast: vi.fn(),
  etatJeuSv: vi.fn<(profil: string, cle: string) => Promise<string>>(),
  installerSv: vi.fn<(profil: string, cle: string) => Promise<void>>(),
  preparerSv: vi.fn<(profil: string, cle: string, reprise?: boolean) => Promise<number>>(),
  informerFenetre: vi.fn<(titre: string, message?: string) => Promise<void>>(),
  rejoindreFenetre: vi.fn<(titre: string, o: { message?: string; etapes: { texte: string; valeur?: string }[]; libelleValider: string; copier?: { libelle: string; action: () => void } }) => Promise<boolean>>(),
  jouerJeu: vi.fn<(id: number) => Promise<void>>(),
  recharger: vi.fn<() => Promise<void>>(),
  etatMcSv: vi.fn<(profil: string, cle: string) => Promise<string>>(),
  jouerMcSv: vi.fn<(profil: string, cle: string) => Promise<void>>(),
  reprendreMcSv: vi.fn<(profil: string, cle: string) => Promise<void>>(),
  preparerMcSv: vi.fn<(profil: string, cle: string) => Promise<unknown>>(),
  installerMcSv: vi.fn<(profil: string, cle: string, dossier: string, sha256: string, suivi: number) => Promise<{ issue: string }>>(),
  installationMcSv: vi.fn<(profil: string, cle: string) => Promise<{ en_cours: boolean; nouvelle_version: boolean; hors_frogtend?: boolean; rangement?: unknown }>>(),
  avecProgresFn: vi.fn(),
  demanderSv: vi.fn<(profil: string, cle: string) => Promise<ResultatDemande>>(),
  gesteSv: vi.fn<(profil: string, id: number, geste: string, motif: string | null) => Promise<ResultatGeste>>(),
  piloterSv: vi.fn<(profil: string, cle: string, geste: string) => Promise<{ geste: string }>>(),
  demanderFenetre: vi.fn<(titre: string, o?: unknown) => Promise<string | null>>(),
  confirmerFenetre: vi.fn<(titre: string, o?: unknown) => Promise<boolean>>(),
  choisirFenetre: vi.fn<(titre: string, options: { valeur: unknown; libelle: string }[], message?: string, o?: unknown) => Promise<unknown>>(),
  // SV7 : les réglages de ce PC, RÉACTIFS comme les vrais (`pcReactif`, lu à l'appel).
  etat: {
    profilOuvert: { id: 'p1' } as { id: string } | null,
    get pc(): { rangementsRefuses: { cle: string; nom: string }[] } {
      return pcReactif.valeur;
    },
    set pc(v: { rangementsRefuses: { cle: string; nom: string }[] }) {
      pcReactif.valeur = v;
    },
  },
}));
vi.mock('$lib/api', () => ({
  api: {
    serveursLister: () => lister(),
    serveurDemander: (p: string, c: string) => demanderSv(p, c),
    serveurDemandeGeste: (p: string, i: number, g: string, m: string | null = null) => gesteSv(p, i, g, m),
    serveurPiloter: (p: string, c: string, g: string) => piloterSv(p, c, g),
    serveurEtatJeu: (p: string, c: string) => etatJeuSv(p, c),
    serveurInstallerJeu: (p: string, c: string) => installerSv(p, c),
    serveurPreparerPartie: (p: string, c: string, r?: boolean) => (r === undefined ? preparerSv(p, c) : preparerSv(p, c, r)),
    serveurEtatMinecraft: (p: string, c: string) => etatMcSv(p, c),
    serveurJouerMinecraft: (p: string, c: string) => jouerMcSv(p, c),
    serveurReprendreMinecraft: (p: string, c: string) => reprendreMcSv(p, c),
    serveurMinecraftPreparer: (p: string, c: string) => preparerMcSv(p, c),
    serveurMinecraftInstaller: (p: string, c: string, d: string, h: string, s: number) => installerMcSv(p, c, d, h, s),
    serveurMinecraftInstallation: (p: string, c: string) => installationMcSv(p, c),
    serveurMinecraftPreparerRangement: (p: string, c: string) => preparerRgSv(p, c),
    serveurMinecraftRanger: (p: string, c: string, a: string, d: string, h: string, s: number) => rangerSv(p, c, a, d, h, s),
    serveurMinecraftFinirRangement: (p: string, c: string, s: number) => finirRgSv(p, c, s),
    serveurMinecraftRemettre: (p: string, c: string, s: number) => remettreSv(p, c, s),
    serveurMinecraftEffacerAbri: (p: string, c: string) => effacerAbriSv(p, c),
    serveurMinecraftOuvrirAbri: (p: string, c: string) => ouvrirAbriSv(p, c),
    serveurRangementOuvert: () => interrupteurSv(),
  },
  estErreurCoeur: (e: unknown) => typeof e === 'object' && e !== null && 'sorte' in e && 'motif' in e,
}));
vi.mock('$lib/dialogues/fenetres.svelte', () => ({
  toast: (...a: unknown[]) => toast(...a),
  demander: (t: string, o?: unknown) => demanderFenetre(t, o),
  confirmer: (t: string, o?: unknown) => confirmerFenetre(t, o),
  choisir: (t: string, o: { valeur: unknown; libelle: string }[], m?: string, x?: unknown) => (x === undefined ? choisirFenetre(t, o, m) : choisirFenetre(t, o, m, x)),
  informer: (t: string, m?: string) => informerFenetre(t, m),
  rejoindre: (t: string, o: Parameters<typeof rejoindreFenetre>[1]) => rejoindreFenetre(t, o),
}));
vi.mock('$lib/ludotheque/jeu.svelte', () => ({
  get partie() {
    return partie;
  },
  // Comme la vraie (SV5) : la partie d'un serveur, ou son ouverture, aussi (lue à l'appel, jamais à la création du faux).
  lancementImpossible: () => partie.enJeu !== null || partie.lancement !== null || emulateurSeul.ouvert || partieServeur.cle !== null || partieServeur.ouverture !== null,
  jouer: (id: number) => jouerJeu(id),
}));
vi.mock('$lib/ludotheque/telechargements.svelte', () => ({ rechargerJeuxDuPc: () => recharger() }));
vi.mock('$lib/boutiques/jeu-boutique', () => ({
  messageInstallationCanape: () => 'La fenêtre d’installation de Steam s’ouvre : valide-la (⊞/Guide pour revenir à Frogtend).',
}));
vi.mock('$lib/etat.svelte', () => ({ etat, reglerPc: (c: string, v: unknown) => reglerPcFn(c, v) }));
// SV6 : le toast de progression (son écoute du cœur n'existe pas ici) : le travail est lancé tel quel.
vi.mock('$lib/mods/progres.svelte', () => ({
  avecProgres: (m: string, a: boolean, travail: (suivi: number) => Promise<unknown>, depart?: unknown, sur?: (p: { etape: string }) => void) =>
    avecProgresFn(m, a, travail, depart, sur),
}));
// jsdom n'a pas `scrollIntoView` : la sélection manette se réduit ici au focus (et sa marque).
vi.mock('$lib/taodbox/manette.svelte', () => ({
  selectionner: (e: HTMLElement) => {
    e.setAttribute('data-choisi', '');
    e.focus();
  },
}));

import ListeServeurs from './ListeServeurs.svelte';
import { piloter, pilotages } from './pilotage.svelte';
import { etatsJeu, gestesJeu } from './jouer.svelte';
import { avertissementSortieHikari, blocageSortieHikari, etatsMinecraft, installHikari, interrupteurRangement } from './minecraft.svelte';
import ReglageRangement from './ReglageRangement.svelte';
import { partieServeur, surEvenementPartieServeur } from './partie-serveur.svelte';

const serveur = (x: Partial<Serveur> = {}): Serveur => ({
  cle: 'minecraft-hikari',
  nom: 'Hikari no Sekai',
  jeu: 'minecraft',
  jeu_nom: 'Minecraft',
  description: '',
  image: null,
  statut: 'en_ligne',
  depuis: Math.floor(Date.now() / 1000) - 2 * 3600,
  version: '26.3',
  motd: 'Bienvenue',
  caracteristiques: [
    ['Version', '26.3 (Fabric)'],
    ['Mode', 'survie'],
  ],
  mot_de_passe: null,
  a_mot_de_passe: false,
  adresse: 'mc1.hikari-no-sekai.fr:25565',
  joueurs: { nombre: 0, max: 20, noms: null },
  demande: null,
  droits: { voir: true, demander: false, valider: false, piloter: false },
  ...x,
});
const PALWORLD = serveur({
  cle: 'palworld',
  nom: 'Palworld',
  jeu: 'palworld',
  jeu_nom: 'Palworld',
  statut: 'arrete',
  motd: null,
  caracteristiques: [],
  mot_de_passe: 'Pal-Secret-42',
  a_mot_de_passe: true,
  adresse: 'pal-1.ecto1.me:8211',
  joueurs: { nombre: null, max: null, noms: null },
  demande: { id: 4, cree_le: null, mienne: false, demandeur: null },
});
const ok = (serveurs: Serveur[]): LectureServeurs => ({ etat: 'ok', vue_le: Math.floor(Date.now() / 1000), serveurs });

async function attendre() {
  for (let i = 0; i < 8; i++) {
    await tick();
    await Promise.resolve();
  }
}
const texte = () => document.body.textContent ?? '';

beforeEach(() => {
  lister.mockReset();
  toast.mockReset();
  demanderSv.mockReset();
  gesteSv.mockReset();
  piloterSv.mockReset();
  confirmerFenetre.mockReset();
  for (const k of Object.keys(pilotages)) delete pilotages[k];
  demanderFenetre.mockReset();
  choisirFenetre.mockReset();
  partie.enJeu = null;
  partie.lancement = null;
  etat.profilOuvert = { id: 'p1' };
  etatJeuSv.mockReset();
  etatJeuSv.mockResolvedValue('pret');
  installerSv.mockReset();
  preparerSv.mockReset();
  informerFenetre.mockReset();
  rejoindreFenetre.mockReset();
  jouerJeu.mockReset();
  recharger.mockReset();
  recharger.mockResolvedValue();
  for (const k of Object.keys(etatsJeu)) delete etatsJeu[k];
  for (const k of Object.keys(gestesJeu)) delete gestesJeu[k];
  emulateurSeul.ouvert = false;
  etatMcSv.mockReset();
  etatMcSv.mockResolvedValue('pret');
  jouerMcSv.mockReset();
  jouerMcSv.mockResolvedValue();
  reprendreMcSv.mockReset();
  reprendreMcSv.mockResolvedValue();
  for (const k of Object.keys(etatsMinecraft)) delete etatsMinecraft[k];
  preparerMcSv.mockReset();
  installerMcSv.mockReset();
  installationMcSv.mockReset();
  installationMcSv.mockResolvedValue({ en_cours: false, nouvelle_version: false });
  avecProgresFn.mockReset();
  avecProgresFn.mockImplementation((_m: string, _a: boolean, travail: (suivi: number) => Promise<unknown>) => travail(7));
  Object.assign(installHikari, { cle: null, nom: '', phase: null, operation: null });
  Object.assign(interrupteurRangement, { ouvert: false, lu: false });
  etat.pc = { rangementsRefuses: [] };
  for (const f of [preparerRgSv, rangerSv, finirRgSv, remettreSv, effacerAbriSv, ouvrirAbriSv, reglerPcFn, interrupteurSv]) f.mockReset();
  interrupteurSv.mockResolvedValue(true);
  reglerPcFn.mockImplementation(async (c: string, v: unknown) => {
    if (c === 'rangementsRefuses') etat.pc = { rangementsRefuses: v as { cle: string; nom: string }[] };
  });
  Object.assign(partieServeur, { cle: null, nom: null, id: null, ouverture: null });
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

describe('la liste des serveurs', () => {
  it('montre chaque carte selon ses données, sans jamais un mot technique', async () => {
    lister.mockResolvedValue(ok([serveur(), PALWORLD]));
    render(ListeServeurs);
    await attendre();
    const t = texte();
    expect(t).toContain('Hikari no Sekai');
    expect(t).toContain('Allumé');
    expect(t).toContain('depuis 2 h');
    expect(t).toContain('👥 0 joueur sur 20');
    expect(t).toContain('« Bienvenue »');
    expect(t).toContain('mc1.hikari-no-sekai.fr:25565');
    expect(t).toContain('Éteint');
    expect(t).toContain('⏳ Démarrage demandé');
    expect(t).not.toContain('par ');
    expect(t).not.toContain('En jeu');
    for (const mot of ['recette', 'revision', 'motd', 'sha256', 'en_ligne', 'arrete']) expect(t).not.toContain(mot);
    // Les caractéristiques, repliées, dans l'ordre.
    const details = document.querySelector('details')!;
    expect(details.open).toBe(false);
    expect([...details.querySelectorAll('dt')].map((d) => d.textContent)).toEqual(['Version', 'Mode']);
    // Pas d'image servie par l'API : un bandeau au nom du jeu, jamais une image cassée.
    expect(document.querySelector('img')).toBeNull();
    expect(document.querySelector('.bandeau')?.textContent).toBe('Minecraft');
  });

  it('les noms des joueurs et le demandeur seulement quand Firehouse les sert ; ma demande dite comme la mienne', async () => {
    lister.mockResolvedValue(
      ok([
        serveur({ joueurs: { nombre: 2, max: 20, noms: ['Seb', 'Léa'] } }),
        { ...PALWORLD, demande: { id: 4, cree_le: null, mienne: false, demandeur: 'Léa' } },
        serveur({ cle: 'autre', nom: 'Autre', demande: { id: 5, cree_le: null, mienne: true, demandeur: null } }),
      ]),
    );
    render(ListeServeurs);
    await attendre();
    expect(texte()).toContain('En jeu : Seb, Léa');
    expect(texte()).toContain('⏳ Démarrage demandé par Léa');
    expect(texte()).toContain('⏳ Tu as demandé le démarrage');
  });

  it('le mot de passe est masqué, s’affiche, se copie (le toast ne le répète pas)', async () => {
    const writeText = vi.fn(async () => {});
    Object.defineProperty(navigator, 'clipboard', { value: { writeText }, configurable: true });
    lister.mockResolvedValue(ok([PALWORLD]));
    render(ListeServeurs);
    await attendre();
    expect(texte()).toContain('••••••');
    expect(texte()).not.toContain('Pal-Secret-42');
    await fireEvent.click(screen.getByRole('button', { name: '👁 Afficher' }));
    expect(texte()).toContain('Pal-Secret-42');
    await fireEvent.click(screen.getByRole('button', { name: '🙈 Cacher' }));
    expect(texte()).not.toContain('Pal-Secret-42');
    await fireEvent.click(screen.getByRole('button', { name: '📋 Copier' }));
    await attendre();
    expect(writeText).toHaveBeenCalledWith('Pal-Secret-42');
    expect(toast).toHaveBeenCalledWith('✅ Copié');
    await fireEvent.click(screen.getByRole('button', { name: '📋 Copier l’adresse' }));
    await attendre();
    expect(writeText).toHaveBeenLastCalledWith('pal-1.ecto1.me:8211');
    expect(JSON.stringify(toast.mock.calls)).not.toContain('Pal-Secret');
  });

  it('au canapé : rien à copier, le mot de passe derrière « Afficher »', async () => {
    lister.mockResolvedValue(ok([PALWORLD]));
    render(ListeServeurs, { canape: true });
    await attendre();
    expect(screen.queryByRole('button', { name: /Copier/ })).toBeNull();
    expect(screen.getByRole('button', { name: '👁 Afficher' })).toBeTruthy();
    expect(document.querySelector('.serveur.canape')).not.toBeNull();
    // Le résumé des caractéristiques est atteint par la croix (focalisable).
    cleanup();
    lister.mockResolvedValue(ok([serveur()]));
    render(ListeServeurs, { canape: true });
    await attendre();
    expect(document.querySelector('summary')?.getAttribute('tabindex')).toBe('0');
  });

  it('hors ligne : la dernière liste avec son heure ; sans cache : indisponible', async () => {
    lister.mockResolvedValue({ etat: 'hors_ligne', vue_le: Math.floor(Date.now() / 1000) - 600, serveurs: [serveur()] });
    render(ListeServeurs);
    await attendre();
    expect(texte()).toMatch(/📴 Firehouse ne répond pas : état vu à \d\d:\d\d\./);
    expect(texte()).toContain('Hikari no Sekai');
    cleanup();
    lister.mockResolvedValue({ etat: 'injoignable', vue_le: null, serveurs: [] });
    render(ListeServeurs);
    await attendre();
    expect(texte()).toContain('Pas de connexion : l’état des serveurs n’est pas disponible pour l’instant.');
  });

  it('une relecture ratée garde les cartes (« État d’il y a N min ») ; un 401 est dit une fois et arrête les relevés', async () => {
    vi.useFakeTimers();
    lister.mockResolvedValueOnce(ok([PALWORLD]));
    render(ListeServeurs);
    await vi.advanceTimersByTimeAsync(0);
    await attendre();
    expect(lister).toHaveBeenCalledTimes(1);
    // Firehouse ne répond plus : les cartes restent (avec le mot de passe de la lecture d'avant), marquées.
    lister.mockResolvedValueOnce({ etat: 'hors_ligne', vue_le: 1, serveurs: [] });
    await vi.advanceTimersByTimeAsync(60_000);
    await attendre();
    expect(lister).toHaveBeenCalledTimes(2);
    expect(texte()).toContain('Palworld');
    expect(texte()).toMatch(/⚠ État d’il y a \d+ min\./);
    // Échec : 120 s avant le suivant (doublement).
    lister.mockRejectedValue({ sorte: 'jeton_refuse', motif: 'Firehouse refuse le jeton de ce profil.' });
    await vi.advanceTimersByTimeAsync(119_000);
    expect(lister).toHaveBeenCalledTimes(2);
    await vi.advanceTimersByTimeAsync(1_000);
    await attendre();
    expect(lister).toHaveBeenCalledTimes(3);
    expect(toast).toHaveBeenCalledTimes(1);
    expect(toast.mock.calls[0][0]).toContain('refuse le jeton');
    await vi.advanceTimersByTimeAsync(30 * 60_000);
    expect(lister).toHaveBeenCalledTimes(3);
    expect(toast).toHaveBeenCalledTimes(1);
  });

  it('montée pendant une partie : UNE lecture (jamais « Lecture des serveurs… » pour toujours), puis aucun relevé ; 20 s pendant un démarrage', async () => {
    // 01/12 : avant, la liste ouverte pendant une partie ne lisait rien et restait sur « Lecture des serveurs… ».
    vi.useFakeTimers();
    partie.enJeu = 7;
    lister.mockResolvedValue(ok([serveur({ statut: 'demarre' })]));
    render(ListeServeurs);
    await vi.advanceTimersByTimeAsync(0);
    await attendre();
    expect(lister).toHaveBeenCalledTimes(1);
    expect(texte()).not.toContain('Lecture des serveurs…');
    expect(texte()).toContain('Il démarre…');
    expect(texte()).toContain('Pendant ta partie, la liste n’est pas remise à jour.');
    // Plus aucun relevé pendant la partie (même pas le rapide de 20 s d'un démarrage).
    await vi.advanceTimersByTimeAsync(5 * 60_000);
    expect(lister).toHaveBeenCalledTimes(1);
    // La partie finie : les relevés reprennent, et la ligne part.
    partie.enJeu = null;
    await vi.advanceTimersByTimeAsync(60_000);
    await attendre();
    expect(lister).toHaveBeenCalledTimes(2);
    expect(texte()).not.toContain('Pendant ta partie');
    await vi.advanceTimersByTimeAsync(20_000);
    await attendre();
    expect(lister).toHaveBeenCalledTimes(3);
  });

  it('page cachée au montage, même pendant une partie : aucune lecture', async () => {
    vi.useFakeTimers();
    const cache = vi.spyOn(document, 'hidden', 'get').mockReturnValue(true);
    try {
      partie.enJeu = 7;
      lister.mockResolvedValue(ok([PALWORLD]));
      render(ListeServeurs);
      await vi.advanceTimersByTimeAsync(5 * 60_000);
      expect(lister).not.toHaveBeenCalled();
      expect(texte()).toContain('Lecture des serveurs…');
      expect(texte()).not.toContain('Pendant ta partie');
    } finally {
      cache.mockRestore();
    }
  });

  it.each(['hors_ligne', 'injoignable'] as const)('montée pendant une partie, réponse « %s » : l’état gardé est montré, puis aucun relevé', async (e) => {
    vi.useFakeTimers();
    partie.enJeu = 7;
    const vue = Math.floor(Date.now() / 1000) - 600;
    lister.mockResolvedValue({ etat: e, vue_le: vue, serveurs: [PALWORLD] });
    render(ListeServeurs);
    await vi.advanceTimersByTimeAsync(0);
    await attendre();
    expect(lister).toHaveBeenCalledTimes(1);
    expect(texte()).toContain('Palworld');
    expect(texte()).not.toContain('Lecture des serveurs…');
    expect(texte()).toContain('Pendant ta partie, la liste n’est pas remise à jour.');
    await vi.advanceTimersByTimeAsync(10 * 60_000);
    expect(lister).toHaveBeenCalledTimes(1);
  });

  it('un 401 au montage pendant une partie : le motif dans la page, sans toast, plus aucun relevé', async () => {
    vi.useFakeTimers();
    partie.enJeu = 7;
    lister.mockRejectedValue({ sorte: 'jeton_refuse', motif: 'Firehouse refuse le jeton de ce profil.' });
    render(ListeServeurs);
    await vi.advanceTimersByTimeAsync(0);
    await attendre();
    expect(texte()).toContain('Firehouse refuse le jeton de ce profil.');
    expect(texte()).not.toContain('Lecture des serveurs…');
    expect(toast).not.toHaveBeenCalled();
    partie.enJeu = null;
    await vi.advanceTimersByTimeAsync(30 * 60_000);
    expect(lister).toHaveBeenCalledTimes(1);
    expect(toast).not.toHaveBeenCalled();
  });

  it('un état ancien n’est jamais en vert ni « depuis » ; hors ligne, le mot de passe est annoncé sans être montré', async () => {
    const vue = Math.floor(Date.now() / 1000) - 600;
    lister.mockResolvedValue({
      etat: 'hors_ligne',
      vue_le: vue,
      serveurs: [serveur(), { ...PALWORLD, mot_de_passe: null }],
    });
    render(ListeServeurs);
    await attendre();
    const tag = document.querySelector('.serveur .tag')!;
    expect(tag.classList.contains('ok')).toBe(false);
    expect(tag.textContent).toMatch(/^Allumé \(vu à \d\d:\d\d\)$/);
    expect(texte()).not.toContain('depuis');
    expect(texte()).toContain('Mot de passe : visible quand Firehouse répond');
    expect(screen.queryByRole('button', { name: '👁 Afficher' })).toBeNull();
    // En ligne, la même carte : en vert, « depuis ».
    cleanup();
    lister.mockResolvedValue(ok([serveur()]));
    render(ListeServeurs);
    await attendre();
    expect(document.querySelector('.serveur .tag')!.classList.contains('ok')).toBe(true);
    expect(texte()).toContain('depuis 2 h');
  });

  it('si aucune copie ne marche : le mot de passe est montré et sélectionné, pour le copier à la main', async () => {
    Object.defineProperty(navigator, 'clipboard', { value: { writeText: async () => Promise.reject(new Error('refus')) }, configurable: true });
    Object.defineProperty(document, 'execCommand', { value: () => false, configurable: true });
    lister.mockResolvedValue(ok([PALWORLD]));
    render(ListeServeurs);
    await attendre();
    expect(texte()).not.toContain('Pal-Secret-42');
    await fireEvent.click(screen.getByRole('button', { name: '📋 Copier' }));
    await attendre();
    expect(texte()).toContain('Pal-Secret-42');
    expect(getSelection()?.toString()).toBe('Pal-Secret-42');
    expect(toast).toHaveBeenCalledWith('⚠ Copie impossible : sélectionne le texte et copie-le à la main.', 'alerte');
    expect(JSON.stringify(toast.mock.calls)).not.toContain('Pal-Secret');
  });

  it('au canapé, chaque carte est atteinte par la croix ; au bureau, non (focalisable seulement par le code)', async () => {
    lister.mockResolvedValue(ok([serveur({ caracteristiques: [], adresse: null })]));
    render(ListeServeurs, { canape: true });
    await attendre();
    expect(document.querySelector('article.serveur')?.getAttribute('tabindex')).toBe('0');
    cleanup();
    render(ListeServeurs);
    await attendre();
    expect(document.querySelector('article.serveur')?.getAttribute('tabindex')).toBe('-1');
  });

  it('un 401 sans carte à l’écran : le motif dans la page, sans toast, même après un aller-retour', async () => {
    lister.mockRejectedValue({ sorte: 'jeton_refuse', motif: 'Firehouse refuse le jeton de ce profil.' });
    render(ListeServeurs);
    await attendre();
    expect(texte()).toContain('Firehouse refuse le jeton de ce profil.');
    expect(toast).not.toHaveBeenCalled();
    cleanup();
    render(ListeServeurs);
    await attendre();
    expect(toast).not.toHaveBeenCalled();
  });

  it('un profil ou un jeton changé pendant la lecture : plus rien de ce qui était montré', async () => {
    vi.useFakeTimers();
    lister.mockResolvedValueOnce(ok([PALWORLD]));
    render(ListeServeurs);
    await vi.advanceTimersByTimeAsync(0);
    await attendre();
    expect(texte()).toContain('Palworld');
    lister.mockRejectedValueOnce({ sorte: 'perimee', motif: 'changé' });
    await vi.advanceTimersByTimeAsync(60_000);
    await attendre();
    expect(texte()).not.toContain('Palworld');
    expect(toast).not.toHaveBeenCalled();
  });

  it('un 404 dit que Firehouse ne propose pas encore de serveurs', async () => {
    lister.mockRejectedValue({ sorte: 'introuvable', motif: 'Firehouse ne propose pas encore de serveurs.' });
    render(ListeServeurs);
    await attendre();
    expect(texte()).toContain('Firehouse ne propose pas encore de serveurs.');
    expect(toast).not.toHaveBeenCalled();
  });
});

describe('SV2 : demander, valider, refuser, annuler', () => {
  const droits = (demander: boolean, valider: boolean) => ({ voir: true, demander, valider, piloter: false });
  /** Palworld éteint, rien en attente, vu par un mineur. */
  const ETEINT = { ...PALWORLD, demande: null, droits: droits(true, false) };
  const MIENNE = { ...ETEINT, demande: { id: 1, cree_le: null, mienne: true, demandeur: null } };
  const D_AUTRE = { ...ETEINT, demande: { id: 1, cree_le: null, mienne: false, demandeur: 'zoe' }, droits: droits(true, true) };
  const bouton = (nom: string) => screen.queryByRole('button', { name: nom });
  /** Une promesse qu'on résout quand on veut. */
  function enAttente<T>() {
    let resoudre!: (v: T) => void;
    let rejeter!: (e: unknown) => void;
    const p = new Promise<T>((r, j) => {
      resoudre = r;
      rejeter = j;
    });
    return { p, resoudre, rejeter };
  }

  it('demander : « ⏳ Envoi… » sans double envoi, le toast, la liste relue, et le focus sur le bouton qui remplace', async () => {
    lister.mockResolvedValueOnce(ok([ETEINT]));
    render(ListeServeurs);
    await attendre();
    const b = bouton('▶ Demander à l’allumer')!;
    expect(b.classList.contains('primary')).toBe(true);
    b.focus();
    const envoi = enAttente<ResultatDemande>();
    demanderSv.mockReturnValueOnce(envoi.p);
    await fireEvent.click(b);
    await attendre();
    expect(b.textContent?.trim()).toBe('⏳ Envoi…');
    expect(b.getAttribute('aria-busy')).toBe('true');
    expect(b.getAttribute('aria-disabled')).toBe('true');
    expect(b.hasAttribute('disabled')).toBe(false);
    await fireEvent.click(b);
    expect(demanderSv).toHaveBeenCalledTimes(1);
    expect(demanderSv).toHaveBeenCalledWith('p1', 'palworld');
    // La réponse ; la relecture montre la demande : « Annuler ma demande » prend le focus.
    lister.mockResolvedValueOnce(ok([MIENNE]));
    envoi.resoudre({ demarre: false, demande: 1, deja: false, motif: 'demande envoyée' });
    await attendre();
    expect(toast).toHaveBeenCalledWith('✅ Demande envoyée : elle doit être acceptée avant que le serveur s’allume.', 'ok');
    expect(lister).toHaveBeenCalledTimes(2);
    expect(texte()).toContain('⏳ Tu as demandé le démarrage');
    const annuler = bouton('Annuler ma demande')!;
    expect(annuler.classList.contains('primary')).toBe(false);
    expect(document.activeElement).toBe(annuler);
  });

  it('un 2e appui entre la réponse et la liste relue ne renvoie rien', async () => {
    lister.mockResolvedValueOnce(ok([ETEINT]));
    render(ListeServeurs);
    await attendre();
    demanderSv.mockResolvedValue({ demarre: false, demande: 1, deja: false, motif: null });
    const relecture = enAttente<LectureServeurs>();
    lister.mockReturnValueOnce(relecture.p);
    const b = bouton('▶ Demander à l’allumer')!;
    await fireEvent.click(b);
    await attendre();
    // La réponse est là, la liste pas encore : le bouton montre l'état d'avant, toujours gardé.
    expect(demanderSv).toHaveBeenCalledTimes(1);
    expect(lister).toHaveBeenCalledTimes(2);
    expect(b.getAttribute('aria-disabled')).toBe('true');
    await fireEvent.click(b);
    await attendre();
    expect(demanderSv).toHaveBeenCalledTimes(1);
    relecture.resoudre(ok([MIENNE]));
    await attendre();
    expect(bouton('Annuler ma demande')?.hasAttribute('aria-disabled')).toBe(false);
  });

  it('la garde ne tient jamais plus de 15 s si la relecture traîne', async () => {
    vi.useFakeTimers();
    lister.mockResolvedValueOnce(ok([ETEINT]));
    render(ListeServeurs);
    await vi.advanceTimersByTimeAsync(0);
    await attendre();
    demanderSv.mockResolvedValue({ demarre: false, demande: 1, deja: false, motif: null });
    lister.mockReturnValueOnce(new Promise(() => {}));
    const b = bouton('▶ Demander à l’allumer')!;
    await fireEvent.click(b);
    await vi.advanceTimersByTimeAsync(14_000);
    expect(b.getAttribute('aria-disabled')).toBe('true');
    await vi.advanceTimersByTimeAsync(1_500);
    await attendre();
    expect(b.hasAttribute('aria-disabled')).toBe(false);
    expect(b.textContent?.trim()).toBe('▶ Demander à l’allumer');
  });

  it('le profil changé pendant la fenêtre du motif : rien ne part', async () => {
    vi.useFakeTimers();
    lister.mockResolvedValue(ok([D_AUTRE]));
    render(ListeServeurs);
    await vi.advanceTimersByTimeAsync(0);
    await attendre();
    const fenetre = enAttente<string | null>();
    demanderFenetre.mockReturnValueOnce(fenetre.p);
    await fireEvent.click(bouton('✖ Refuser')!);
    await attendre();
    // Un autre profil a lu la liste entre-temps.
    etat.profilOuvert = { id: 'p2' };
    await vi.advanceTimersByTimeAsync(60_000);
    await attendre();
    expect(lister).toHaveBeenCalledTimes(2);
    fenetre.resoudre('pas ce soir');
    await attendre();
    expect(gesteSv).not.toHaveBeenCalled();
  });

  it('annuler : « Demande annulée » ; le bouton disparu, le focus va sur la carte', async () => {
    lister.mockResolvedValueOnce(ok([MIENNE]));
    render(ListeServeurs);
    await attendre();
    gesteSv.mockResolvedValueOnce({ etat: null });
    lister.mockResolvedValueOnce(ok([{ ...ETEINT, droits: droits(false, false) }]));
    bouton('Annuler ma demande')!.focus();
    await fireEvent.click(bouton('Annuler ma demande')!);
    await attendre();
    expect(gesteSv).toHaveBeenCalledWith('p1', 1, 'annuler', null);
    expect(toast).toHaveBeenCalledWith('Demande annulée', 'neutre');
    expect(document.querySelectorAll('.actions button').length).toBe(0);
    expect(document.activeElement).toBe(document.querySelector('article.serveur'));
  });

  it('un valideur : « Accepter et allumer » puis « Refuser » ; accepter force le relevé de 20 s', async () => {
    vi.useFakeTimers();
    lister.mockResolvedValue(ok([D_AUTRE]));
    render(ListeServeurs);
    await vi.advanceTimersByTimeAsync(0);
    await attendre();
    expect(texte()).toContain('⏳ Démarrage demandé par zoe');
    expect([...document.querySelectorAll('.actions button')].map((b) => b.textContent?.trim())).toEqual(['✅ Accepter et allumer', '✖ Refuser']);
    gesteSv.mockResolvedValueOnce({ etat: 'demarree' });
    await fireEvent.click(bouton('✅ Accepter et allumer')!);
    await vi.advanceTimersByTimeAsync(0);
    await attendre();
    expect(gesteSv).toHaveBeenCalledWith('p1', 1, 'valider', null);
    expect(toast).toHaveBeenCalledWith('✅ Le serveur s’allume (environ une minute)', 'ok');
    expect(lister).toHaveBeenCalledTimes(2);
    // Aucun statut « demarre » dans la liste relue, mais le relevé rapide est forcé : 20 s.
    await vi.advanceTimersByTimeAsync(20_000);
    await attendre();
    expect(lister).toHaveBeenCalledTimes(3);
  });

  it('refuser au bureau : annuler la fenêtre ne refuse pas ; vide = sans motif ; un motif est coupé à 300', async () => {
    lister.mockResolvedValue(ok([D_AUTRE]));
    render(ListeServeurs);
    await attendre();
    demanderFenetre.mockResolvedValueOnce(null);
    await fireEvent.click(bouton('✖ Refuser')!);
    await attendre();
    expect(demanderFenetre).toHaveBeenCalledWith('✖ Refuser la demande', {
      message: 'Un mot pour expliquer (facultatif, 300 caractères au plus) : il sera montré à la personne qui a demandé.',
      libelleValider: 'Refuser',
      longueurMax: 300,
    });
    expect(gesteSv).not.toHaveBeenCalled();
    expect(document.activeElement).toBe(bouton('✖ Refuser'));
    demanderFenetre.mockResolvedValueOnce('');
    gesteSv.mockResolvedValue({ etat: 'refusee' });
    await fireEvent.click(bouton('✖ Refuser')!);
    await attendre();
    expect(gesteSv).toHaveBeenLastCalledWith('p1', 1, 'refuser', null);
    expect(toast).toHaveBeenCalledWith('Demande refusée', 'neutre');
    demanderFenetre.mockResolvedValueOnce('x'.repeat(400));
    await fireEvent.click(bouton('✖ Refuser')!);
    await attendre();
    expect(gesteSv).toHaveBeenLastCalledWith('p1', 1, 'refuser', 'x'.repeat(300));
  });

  it('refuser au canapé : des motifs tout faits, et « Ne pas refuser »', async () => {
    lister.mockResolvedValue(ok([D_AUTRE]));
    render(ListeServeurs, { canape: true });
    await attendre();
    choisirFenetre.mockResolvedValueOnce('Pas maintenant');
    gesteSv.mockResolvedValue({ etat: 'refusee' });
    await fireEvent.click(bouton('✖ Refuser')!);
    await attendre();
    expect(choisirFenetre.mock.calls[0][1].map((o) => o.libelle)).toEqual(['Ne pas refuser', 'Refuser sans motif', 'Pas maintenant', 'Il est trop tard']);
    expect(gesteSv).toHaveBeenCalledWith('p1', 1, 'refuser', 'Pas maintenant');
    expect(demanderFenetre).not.toHaveBeenCalled();
    choisirFenetre.mockResolvedValueOnce(null);
    await fireEvent.click(bouton('✖ Refuser')!);
    await attendre();
    expect(gesteSv).toHaveBeenCalledTimes(1);
    expect(document.activeElement).toBe(bouton('✖ Refuser'));
    expect(document.activeElement?.hasAttribute('data-choisi')).toBe(true);
  });

  it('un relevé ordinaire qui retire le bouton qui avait le focus : le focus reste dans la carte (manette)', async () => {
    vi.useFakeTimers();
    lister.mockResolvedValueOnce(ok([D_AUTRE]));
    render(ListeServeurs, { canape: true });
    await vi.advanceTimersByTimeAsync(0);
    await attendre();
    bouton('✖ Refuser')!.focus();
    // Un autre valideur a déjà accepté : la demande a disparu.
    lister.mockResolvedValueOnce(ok([{ ...D_AUTRE, demande: null, statut: 'demarre', droits: droits(false, true) }]));
    await vi.advanceTimersByTimeAsync(60_000);
    await attendre();
    expect(bouton('✖ Refuser')).toBeNull();
    expect(document.activeElement).toBe(document.querySelector('article.serveur'));
    expect(document.activeElement?.hasAttribute('data-choisi')).toBe(true);
  });

  it('un demandeur sans droit de valider : seulement la ligne, aucun bouton', async () => {
    lister.mockResolvedValue(ok([{ ...D_AUTRE, droits: droits(true, false) }]));
    render(ListeServeurs);
    await attendre();
    expect(texte()).toContain('⏳ Démarrage demandé');
    expect(document.querySelectorAll('.actions button').length).toBe(0);
  });

  it('un résultat inconnu, un refus servi : dit, puis la liste relue ; jamais renvoyé', async () => {
    lister.mockResolvedValue(ok([ETEINT]));
    render(ListeServeurs);
    await attendre();
    demanderSv.mockRejectedValueOnce({ sorte: 'reseau', motif: 'Je ne sais pas si c’est parti : la liste est relue.' });
    await fireEvent.click(bouton('▶ Demander à l’allumer')!);
    await attendre();
    expect(toast).toHaveBeenCalledWith('⚠ Je ne sais pas si c’est parti : la liste est relue.', 'alerte');
    expect(demanderSv).toHaveBeenCalledTimes(1);
    expect(lister).toHaveBeenCalledTimes(2);
    demanderSv.mockRejectedValueOnce({ sorte: 'refus', motif: 'le serveur tourne déjà' });
    await fireEvent.click(bouton('▶ Demander à l’allumer')!);
    await attendre();
    expect(toast).toHaveBeenLastCalledWith('⚠ Le serveur tourne déjà', 'alerte');
    expect(lister).toHaveBeenCalledTimes(3);
  });

  it('un 401 sur une action : dit une fois, plus aucun relevé, plus aucun bouton', async () => {
    vi.useFakeTimers();
    lister.mockResolvedValue(ok([ETEINT]));
    render(ListeServeurs);
    await vi.advanceTimersByTimeAsync(0);
    await attendre();
    demanderSv.mockRejectedValueOnce({ sorte: 'jeton_refuse', motif: 'Firehouse refuse le jeton de ce profil.' });
    await fireEvent.click(bouton('▶ Demander à l’allumer')!);
    await vi.advanceTimersByTimeAsync(0);
    await attendre();
    expect(toast).toHaveBeenCalledTimes(1);
    expect(toast.mock.calls[0][0]).toContain('refuse le jeton');
    expect(bouton('▶ Demander à l’allumer')).toBeNull();
    await vi.advanceTimersByTimeAsync(30 * 60_000);
    expect(lister).toHaveBeenCalledTimes(1);
  });

  it('hors ligne : aucun bouton, la ligne « les boutons reviennent »', async () => {
    lister.mockResolvedValue({ etat: 'hors_ligne', vue_le: Math.floor(Date.now() / 1000) - 600, serveurs: [ETEINT] });
    render(ListeServeurs);
    await attendre();
    expect(document.querySelectorAll('.actions button').length).toBe(0);
    expect(texte()).toContain('Les boutons reviennent quand Firehouse répond.');
  });

  it('sans profil connu : aucun bouton', async () => {
    etat.profilOuvert = null;
    lister.mockResolvedValue(ok([ETEINT]));
    render(ListeServeurs);
    await attendre();
    expect(bouton('▶ Demander à l’allumer')).toBeNull();
  });

  it('la vue détruite pendant l’envoi (B au canapé) : rien à l’arrivée de la réponse', async () => {
    lister.mockResolvedValue(ok([ETEINT]));
    render(ListeServeurs, { canape: true });
    await attendre();
    const envoi = enAttente<ResultatDemande>();
    demanderSv.mockReturnValueOnce(envoi.p);
    await fireEvent.click(bouton('▶ Demander à l’allumer')!);
    await attendre();
    cleanup();
    envoi.resoudre({ demarre: true, demande: null, deja: false, motif: 'démarrage lancé' });
    await attendre();
    expect(toast).not.toHaveBeenCalled();
    expect(lister).toHaveBeenCalledTimes(1);
  });

  it('une relecture déjà en cours : refaite juste après le geste', async () => {
    vi.useFakeTimers();
    lister.mockResolvedValueOnce(ok([ETEINT]));
    render(ListeServeurs);
    await vi.advanceTimersByTimeAsync(0);
    await attendre();
    // Le relevé suivant (60 s) reste en route pendant le geste.
    const releve = enAttente<LectureServeurs>();
    lister.mockReturnValueOnce(releve.p);
    await vi.advanceTimersByTimeAsync(60_000);
    expect(lister).toHaveBeenCalledTimes(2);
    demanderSv.mockResolvedValueOnce({ demarre: false, demande: 1, deja: false, motif: null });
    await fireEvent.click(bouton('▶ Demander à l’allumer')!);
    await vi.advanceTimersByTimeAsync(0);
    await attendre();
    expect(lister).toHaveBeenCalledTimes(2);
    lister.mockResolvedValueOnce(ok([MIENNE]));
    releve.resoudre(ok([ETEINT]));
    await vi.advanceTimersByTimeAsync(0);
    await attendre();
    expect(lister).toHaveBeenCalledTimes(3);
    expect(texte()).toContain('⏳ Tu as demandé le démarrage');
  });

  it('le nom du jeu servi (bandeau) et la dernière demande refusée', async () => {
    lister.mockResolvedValue(
      ok([{ ...ETEINT, jeu_nom: 'Palworld (Steam)', derniere_demande: { id: 7, etat: 'refusee', motif: 'pas ce soir', traite_le: null } }]),
    );
    render(ListeServeurs);
    await attendre();
    expect(document.querySelector('.bandeau')?.textContent).toBe('Palworld (Steam)');
    expect(texte()).toContain('✖ Ta demande n’a pas été acceptée : pas ce soir');
  });
});

describe('SV3 : éteindre, redémarrer', () => {
  const ADMIN = { voir: true, demander: false, valider: true, piloter: true };
  /** Minecraft allumé, vu par un admin, 3 joueurs dont les pseudos servis. */
  const ALLUME = serveur({ droits: ADMIN, joueurs: { nombre: 3, max: 20, noms: ['A', 'B', 'C'] } });
  const bouton = (nom: string) => screen.queryByRole('button', { name: nom });
  function enAttente<T>() {
    let resoudre!: (v: T) => void;
    let rejeter!: (e: unknown) => void;
    const p = new Promise<T>((r, j) => {
      resoudre = r;
      rejeter = j;
    });
    return { p, resoudre, rejeter };
  }

  it('Redémarrer puis Éteindre (rouge, en dernier) dans la même rangée ; rien sur un serveur éteint ni sans piloter', async () => {
    lister.mockResolvedValueOnce(ok([ALLUME, { ...PALWORLD, demande: null, droits: ADMIN }, serveur({ cle: 'm2', nom: 'Mineur' })]));
    render(ListeServeurs);
    await attendre();
    const carte = document.querySelector('[data-cle="minecraft-hikari"]')!;
    const rangee = [...carte.querySelectorAll('.actions button')].map((b) => b.textContent?.trim());
    expect(rangee).toEqual(['🔄 Redémarrer', '⏹ Éteindre']);
    expect(carte.querySelector('[data-geste="arreter"]')!.classList.contains('danger')).toBe(true);
    expect(carte.querySelector('[data-geste="redemarrer"]')!.classList.contains('danger')).toBe(false);
    expect(document.querySelector('[data-cle="palworld"] [data-geste="arreter"]')).toBeNull();
    expect(document.querySelector('[data-cle="m2"] [data-geste="arreter"]')).toBeNull();
    // Seule la pastille est annoncée (jamais « depuis N min » à chaque relevé).
    expect(carte.querySelector('.etat')!.hasAttribute('aria-live')).toBe(false);
    expect(carte.querySelector('.etat .tag')!.getAttribute('aria-live')).toBe('polite');
  });

  it('Éteindre : la confirmation (danger), annuler n’envoie rien ; accepter → « Il s’arrête… », le toast, la liste relue', async () => {
    lister.mockResolvedValueOnce(ok([ALLUME]));
    render(ListeServeurs);
    await attendre();
    const b = bouton('⏹ Éteindre')!;
    b.focus();
    confirmerFenetre.mockResolvedValueOnce(false);
    await fireEvent.click(b);
    await attendre();
    expect(confirmerFenetre).toHaveBeenCalledWith('⏹ Éteindre Hikari no Sekai ?', {
      message: '3 joueurs connectés : A, B, C.\nLes joueurs connectés sont prévenus en jeu quelques secondes avant ; le monde est sauvegardé avant l’arrêt.',
      libelleValider: 'Éteindre',
      danger: true,
    });
    expect(piloterSv).not.toHaveBeenCalled();
    expect(document.activeElement).toBe(bouton('⏹ Éteindre'));
    // Accepter.
    const envoi = enAttente<{ geste: string }>();
    piloterSv.mockReturnValueOnce(envoi.p);
    confirmerFenetre.mockResolvedValueOnce(true);
    await fireEvent.click(bouton('⏹ Éteindre')!);
    await attendre();
    expect(piloterSv).toHaveBeenCalledWith('p1', 'minecraft-hikari', 'arreter');
    expect(texte()).toContain('⏹ Il s’arrête…');
    expect(texte()).not.toContain('Allumé');
    expect(texte()).not.toContain('depuis');
    expect(bouton('⏹ Éteindre')).toBeNull();
    expect(bouton('🔄 Redémarrer')).toBeNull();
    // Le focus n'est pas perdu (la carte).
    expect(document.activeElement).toBe(document.querySelector('[data-cle="minecraft-hikari"]'));
    lister.mockResolvedValueOnce(ok([{ ...ALLUME, statut: 'arrete', depuis: null, joueurs: { nombre: null, max: null, noms: null } }]));
    envoi.resoudre({ geste: 'arreter' });
    await attendre();
    expect(toast).toHaveBeenCalledWith('✅ Serveur éteint.', 'ok');
    expect(lister).toHaveBeenCalledTimes(2);
    expect(texte()).toContain('Éteint');
    expect(texte()).not.toContain('Il s’arrête');
    expect(pilotages).toEqual({});
  });

  it('Redémarrer : sa confirmation, puis « Il redémarre… » et son toast', async () => {
    lister.mockResolvedValue(ok([serveur({ droits: ADMIN, joueurs: { nombre: 0, max: 20, noms: [] } })]));
    render(ListeServeurs);
    await attendre();
    confirmerFenetre.mockResolvedValueOnce(true);
    const envoi = enAttente<{ geste: string }>();
    piloterSv.mockReturnValueOnce(envoi.p);
    await fireEvent.click(bouton('🔄 Redémarrer')!);
    await attendre();
    expect(confirmerFenetre.mock.calls[0][0]).toBe('🔄 Redémarrer Hikari no Sekai ?');
    expect(confirmerFenetre.mock.calls[0][1]).toMatchObject({ libelleValider: 'Redémarrer', danger: true });
    expect((confirmerFenetre.mock.calls[0][1] as { message: string }).message).toBe('Personne n’est connecté. Le monde est sauvegardé avant le redémarrage.');
    expect(piloterSv).toHaveBeenCalledWith('p1', 'minecraft-hikari', 'redemarrer');
    expect(texte()).toContain('🔄 Il redémarre…');
    envoi.resoudre({ geste: 'redemarrer' });
    await attendre();
    expect(toast).toHaveBeenCalledWith('✅ Le serveur redémarre (environ une minute).', 'ok');
  });

  it('le geste SURVIT à la vue : le toast à la réponse, carte détruite ; au retour pendant le geste, « Il s’arrête… »', async () => {
    lister.mockResolvedValue(ok([ALLUME]));
    render(ListeServeurs, { canape: true });
    await attendre();
    confirmerFenetre.mockResolvedValueOnce(true);
    const envoi = enAttente<{ geste: string }>();
    piloterSv.mockReturnValueOnce(envoi.p);
    await fireEvent.click(bouton('⏹ Éteindre')!);
    await attendre();
    cleanup();
    // Retour dans la vue pendant l'arrêt : l'état local, pas « Éteindre ».
    render(ListeServeurs, { canape: true });
    await attendre();
    expect(texte()).toContain('⏹ Il s’arrête…');
    expect(bouton('⏹ Éteindre')).toBeNull();
    cleanup();
    const appels = lister.mock.calls.length;
    envoi.resoudre({ geste: 'arreter' });
    await attendre();
    expect(toast).toHaveBeenCalledWith('✅ Serveur éteint.', 'ok');
    expect(lister.mock.calls.length).toBe(appels);
    // Aucune liste montée n'a lu depuis : l'état local reste (la liste dirait encore « Allumé »)…
    expect(pilotages['minecraft-hikari']?.geste).toBe('arreter');
    // … jusqu'à la première vraie lecture, au retour dans la vue.
    lister.mockResolvedValue(ok([{ ...ALLUME, statut: 'arrete' }]));
    render(ListeServeurs, { canape: true });
    await attendre();
    expect(pilotages).toEqual({});
    expect(texte()).toContain('Éteint');
    expect(texte()).not.toContain('Il s’arrête');
  });

  it('sans aucune vraie lecture, l’état local part au bout de 2 min au plus', async () => {
    vi.useFakeTimers();
    piloterSv.mockResolvedValueOnce({ geste: 'arreter' });
    const { fin } = piloter('p1', 'minecraft-hikari', 'arreter');
    await vi.advanceTimersByTimeAsync(119_000);
    expect(pilotages['minecraft-hikari']).toBeDefined();
    await vi.advanceTimersByTimeAsync(2_000);
    await fin;
    expect(pilotages).toEqual({});
  });

  it('liste en pause à la réponse (partie en cours) : l’état local reste jusqu’à une vraie lecture', async () => {
    lister.mockResolvedValue(ok([ALLUME]));
    render(ListeServeurs);
    await attendre();
    confirmerFenetre.mockResolvedValueOnce(true);
    const envoi = enAttente<{ geste: string }>();
    piloterSv.mockReturnValueOnce(envoi.p);
    await fireEvent.click(bouton('⏹ Éteindre')!);
    await attendre();
    partie.enJeu = 110;
    const appels = lister.mock.calls.length;
    envoi.resoudre({ geste: 'arreter' });
    await attendre();
    expect(toast).toHaveBeenCalledWith('✅ Serveur éteint.', 'ok');
    expect(lister.mock.calls.length).toBe(appels);
    expect(texte()).toContain('⏹ Il s’arrête…');
    expect(bouton('⏹ Éteindre')).toBeNull();
    // La partie finie, la page revient : une vraie lecture, l'état local part.
    partie.enJeu = null;
    lister.mockResolvedValue(ok([{ ...ALLUME, statut: 'arrete' }]));
    document.dispatchEvent(new Event('visibilitychange'));
    await attendre();
    expect(pilotages).toEqual({});
    expect(texte()).toContain('Éteint');
  });

  it('un geste lancé par un AUTRE profil : la pastille et le blocage pour tous', async () => {
    const envoi = enAttente<{ geste: string }>();
    piloterSv.mockReturnValueOnce(envoi.p);
    const premier = piloter('p2', 'minecraft-hikari', 'redemarrer');
    lister.mockResolvedValue(ok([ALLUME]));
    render(ListeServeurs);
    await attendre();
    expect(texte()).toContain('🔄 Il redémarre… (une minute ou deux)');
    expect(bouton('⏹ Éteindre')).toBeNull();
    envoi.resoudre({ geste: 'redemarrer' });
    await premier.fin;
    await attendre();
    expect(bouton('⏹ Éteindre')).not.toBeNull();
  });

  it('une 2e fenêtre de confirmation ne s’ouvre jamais par-dessus la première', async () => {
    lister.mockResolvedValue(ok([ALLUME]));
    render(ListeServeurs);
    await attendre();
    const fenetre = enAttente<boolean>();
    confirmerFenetre.mockReturnValueOnce(fenetre.p);
    await fireEvent.click(bouton('⏹ Éteindre')!);
    await fireEvent.click(bouton('🔄 Redémarrer')!);
    await fireEvent.click(bouton('⏹ Éteindre')!);
    await attendre();
    expect(confirmerFenetre).toHaveBeenCalledTimes(1);
    fenetre.resoudre(false);
    await attendre();
    confirmerFenetre.mockResolvedValueOnce(false);
    await fireEvent.click(bouton('⏹ Éteindre')!);
    await attendre();
    expect(confirmerFenetre).toHaveBeenCalledTimes(2);
    expect(piloterSv).not.toHaveBeenCalled();
  });

  it('le refus du verrou du cœur est dit, jamais muet', async () => {
    lister.mockResolvedValue(ok([ALLUME]));
    render(ListeServeurs);
    await attendre();
    confirmerFenetre.mockResolvedValueOnce(true);
    piloterSv.mockRejectedValueOnce({ sorte: 'refus', motif: 'Un geste est déjà en cours sur ce serveur.' });
    await fireEvent.click(bouton('⏹ Éteindre')!);
    await attendre();
    expect(toast).toHaveBeenCalledWith('⚠ Un geste est déjà en cours sur ce serveur.', 'alerte');
  });

  it('un 2e geste sur le même serveur pendant le premier : rien ne part, et c’est dit', async () => {
    const envoi = enAttente<{ geste: string }>();
    piloterSv.mockReturnValueOnce(envoi.p);
    const premier = piloter('p1', 'minecraft-hikari', 'arreter');
    expect(premier.lance).toBe(true);
    const deuxieme = piloter('p1', 'minecraft-hikari', 'redemarrer');
    expect(deuxieme.lance).toBe(false);
    expect(toast).toHaveBeenCalledWith('⚠ Un geste est déjà en cours sur ce serveur.', 'alerte');
    // Un autre profil non plus.
    expect(piloter('p2', 'minecraft-hikari', 'arreter').lance).toBe(false);
    expect(piloterSv).toHaveBeenCalledTimes(1);
    // La carte montée pendant ce temps ne propose rien (et le dit).
    lister.mockResolvedValueOnce(ok([ALLUME]));
    render(ListeServeurs);
    await attendre();
    expect(bouton('🔄 Redémarrer')).toBeNull();
    expect(texte()).toContain('⏹ Il s’arrête…');
    lister.mockResolvedValueOnce(ok([ALLUME]));
    envoi.resoudre({ geste: 'arreter' });
    await premier.fin;
    await attendre();
    expect(bouton('🔄 Redémarrer')).not.toBeNull();
  });

  it('revérifié après la fenêtre : un relevé passé entre-temps (serveur éteint) ou un profil changé → rien ne part', async () => {
    lister.mockResolvedValueOnce(ok([ALLUME]));
    render(ListeServeurs);
    await attendre();
    const fenetre = enAttente<boolean>();
    confirmerFenetre.mockReturnValueOnce(fenetre.p);
    await fireEvent.click(bouton('⏹ Éteindre')!);
    await attendre();
    // Un relevé pendant la fenêtre : le serveur s'est éteint.
    lister.mockResolvedValueOnce(ok([{ ...ALLUME, statut: 'arrete' }]));
    document.dispatchEvent(new Event('visibilitychange'));
    await attendre();
    fenetre.resoudre(true);
    await attendre();
    expect(piloterSv).not.toHaveBeenCalled();
    cleanup();
    // Le profil changé pendant la fenêtre (la liste relue pour un autre).
    lister.mockResolvedValueOnce(ok([ALLUME]));
    render(ListeServeurs);
    await attendre();
    const f2 = enAttente<boolean>();
    confirmerFenetre.mockReturnValueOnce(f2.p);
    await fireEvent.click(bouton('⏹ Éteindre')!);
    await attendre();
    etat.profilOuvert = { id: 'p2' };
    lister.mockResolvedValueOnce(ok([ALLUME]));
    document.dispatchEvent(new Event('visibilitychange'));
    await attendre();
    f2.resoudre(true);
    await attendre();
    expect(piloterSv).not.toHaveBeenCalled();
  });

  it('un refus servi est dit ; un profil changé pendant le geste : silence', async () => {
    lister.mockResolvedValue(ok([ALLUME]));
    render(ListeServeurs);
    await attendre();
    confirmerFenetre.mockResolvedValue(true);
    piloterSv.mockRejectedValueOnce({ sorte: 'refus', motif: 'le serveur ne s’est pas arrêté (ssh: …)' });
    await fireEvent.click(bouton('⏹ Éteindre')!);
    await attendre();
    expect(toast).toHaveBeenCalledWith('⚠ Le serveur ne s’est pas arrêté (ssh: …)', 'alerte');
    expect(bouton('⏹ Éteindre')).not.toBeNull();
    toast.mockReset();
    piloterSv.mockRejectedValueOnce({ sorte: 'perimee', motif: 'Le profil a changé' });
    await fireEvent.click(bouton('⏹ Éteindre')!);
    await attendre();
    expect(toast).not.toHaveBeenCalled();
  });
});

describe('SV4 : 🎮 Pour jouer', () => {
  /** La recette réelle de Palworld, telle que le cœur la rend. */
  const JEU = {
    jeu: 'Palworld',
    boutique: 'steam',
    appid: '1623730',
    adresse: 'pal-1.ecto1.me:8211',
    a_la_main: 'dans le jeu : « Rejoindre une partie multijoueur », puis saisir l’adresse',
  };
  const ALLUME: Serveur = { ...PALWORLD, statut: 'en_ligne', demande: null, jouer: JEU, droits: { voir: true, demander: false, valider: false, piloter: false } };
  const ETEINT: Serveur = { ...ALLUME, statut: 'arrete', droits: { voir: true, demander: true, valider: false, piloter: false } };
  const bouton = (nom: string) => screen.queryByRole('button', { name: nom });
  const principaux = () => [...document.querySelectorAll('article .btn.primary')].map((b) => b.textContent?.trim());
  const bloc = () => document.querySelector('section.jouer');

  it('allumé et prêt : « ▶ Jouer » est le seul bouton principal ; Minecraft (pas de recette de SV4) : aucun bloc', async () => {
    lister.mockResolvedValue(ok([serveur(), ALLUME]));
    render(ListeServeurs);
    await attendre();
    expect(etatJeuSv).toHaveBeenCalledWith('p1', 'palworld');
    expect(etatJeuSv).not.toHaveBeenCalledWith('p1', 'minecraft-hikari');
    expect(document.querySelectorAll('section.jouer')).toHaveLength(1);
    expect(bloc()?.textContent).toContain('🎮 Pour jouer');
    expect(principaux()).toEqual(['▶ Jouer']);
    // Le bloc est AVANT la rangée du serveur, sous la ligne d'état.
    const carte = bloc()!.closest('article')!;
    expect(carte.querySelector('.etat')!.compareDocumentPosition(bloc()!) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  });

  it('éteint : « Demander » reste le principal, « Installer » à côté si le jeu manque ; jamais « Jouer »', async () => {
    etatJeuSv.mockResolvedValue('pas_installe');
    lister.mockResolvedValue(ok([ETEINT]));
    render(ListeServeurs);
    await attendre();
    expect(principaux()).toEqual(['▶ Demander à l’allumer']);
    expect(bouton('⬇ Installer Palworld')).not.toBeNull();
    etatJeuSv.mockResolvedValue('pret');
    window.dispatchEvent(new Event('focus'));
    await attendre();
    expect(bloc()).toBeNull();
    expect(bouton('▶ Jouer')).toBeNull();
  });

  it('▶ Jouer : la fenêtre « Comment rejoindre » d’abord (mot de passe en clair), puis le chemin normal du jeu Steam', async () => {
    lister.mockResolvedValue(ok([ALLUME]));
    preparerSv.mockResolvedValue(-42);
    rejoindreFenetre.mockResolvedValue(true);
    render(ListeServeurs);
    await attendre();
    await fireEvent.click(bouton('▶ Jouer')!);
    await attendre();
    const [titre, o] = rejoindreFenetre.mock.calls[0];
    expect(titre).toBe('🎮 Rejoindre Palworld');
    expect(o.libelleValider).toBe('▶ Lancer Palworld');
    expect(o.etapes.map((e) => e.valeur).filter(Boolean)).toEqual(['pal-1.ecto1.me:8211', 'Pal-Secret-42']);
    expect(o.copier?.libelle).toBe('📋 Copier l’adresse');
    // Le mot de passe ne part jamais vers le cœur : seule la clé du serveur.
    expect(preparerSv).toHaveBeenCalledWith('p1', 'palworld');
    expect(JSON.stringify(preparerSv.mock.calls)).not.toContain('Pal-Secret');
    expect(recharger).toHaveBeenCalled();
    expect(jouerJeu).toHaveBeenCalledWith(-42);
    expect(recharger.mock.invocationCallOrder[0]).toBeLessThan(jouerJeu.mock.invocationCallOrder[0]);
  });

  it('▶ Jouer annulé dans la fenêtre : rien ne se prépare ; au canapé, rien à copier', async () => {
    lister.mockResolvedValue(ok([ALLUME]));
    // Comme la vraie fenêtre : en se fermant, elle rend le focus au bouton, SANS le contour de la manette.
    rejoindreFenetre.mockImplementation(async () => {
      document.querySelector<HTMLElement>('[data-geste-jeu="jouer"]')!.focus();
      return false;
    });
    render(ListeServeurs, { props: { canape: true } });
    await attendre();
    await fireEvent.click(bouton('▶ Jouer')!);
    await attendre();
    expect(rejoindreFenetre).toHaveBeenCalledTimes(1);
    const o = rejoindreFenetre.mock.calls[0][1];
    expect(o.copier).toBeUndefined();
    expect(o.etapes[0].texte.startsWith('Appuie')).toBe(true);
    expect(o.etapes.some((e) => e.valeur === 'Pal-Secret-42')).toBe(true);
    expect(preparerSv).not.toHaveBeenCalled();
    expect(jouerJeu).not.toHaveBeenCalled();
    // La fenêtre refermée : le contour de la manette revient sur « ▶ Jouer ».
    expect(bouton('▶ Jouer')!.hasAttribute('data-choisi')).toBe(true);
  });

  it('pendant la fenêtre : « ⏳ Un instant… », un 2e appui n’ouvre rien', async () => {
    lister.mockResolvedValue(ok([ALLUME]));
    let fermer!: (v: boolean) => void;
    rejoindreFenetre.mockImplementation(() => new Promise<boolean>((r) => (fermer = r)));
    render(ListeServeurs);
    await attendre();
    const b = bouton('▶ Jouer')!;
    await fireEvent.click(b);
    await attendre();
    expect(b.textContent?.trim()).toBe('⏳ Un instant…');
    expect(b.getAttribute('aria-busy')).toBe('true');
    await fireEvent.click(b);
    await attendre();
    expect(rejoindreFenetre).toHaveBeenCalledTimes(1);
    fermer(false);
    await attendre();
    expect(b.textContent?.trim()).toBe('▶ Jouer');
  });

  it('un refus du cœur au lancement est dit, la liste est relue ; jamais lancé', async () => {
    lister.mockResolvedValue(ok([ALLUME]));
    rejoindreFenetre.mockResolvedValue(true);
    preparerSv.mockRejectedValue({ sorte: 'refus', motif: 'Le serveur n’est pas allumé : la liste est relue.' });
    render(ListeServeurs);
    await attendre();
    const lectures = lister.mock.calls.length;
    await fireEvent.click(bouton('▶ Jouer')!);
    await attendre();
    expect(toast).toHaveBeenCalledWith('⚠ Le serveur n’est pas allumé : la liste est relue.', 'alerte');
    expect(jouerJeu).not.toHaveBeenCalled();
    expect(lister.mock.calls.length).toBeGreaterThan(lectures);
  });

  it('⬇ Installer : la confirmation maison d’abord ; non → rien ; oui → Steam s’ouvre (seule la clé part)', async () => {
    etatJeuSv.mockResolvedValue('pas_installe');
    lister.mockResolvedValue(ok([ALLUME]));
    render(ListeServeurs);
    await attendre();
    expect(principaux()).toEqual(['⬇ Installer Palworld']);
    confirmerFenetre.mockResolvedValueOnce(false);
    await fireEvent.click(bouton('⬇ Installer Palworld')!);
    await attendre();
    expect(confirmerFenetre).toHaveBeenCalledWith('⬇ Installer Palworld ?', { message: 'Steam va t’indiquer la taille et te demander de confirmer.', libelleValider: '⬇ Installer' });
    expect(installerSv).not.toHaveBeenCalled();
    confirmerFenetre.mockResolvedValueOnce(true);
    installerSv.mockResolvedValue();
    etatJeuSv.mockResolvedValue('en_telechargement');
    await fireEvent.click(bouton('⬇ Installer Palworld')!);
    await attendre();
    expect(installerSv).toHaveBeenCalledWith('p1', 'palworld');
    expect(toast).toHaveBeenCalledWith('Steam s’ouvre : confirme l’installation de Palworld dans sa fenêtre.', 'neutre');
    // L'état est relu : Steam installe.
    const attente = bouton('⏳ Steam installe Palworld…')!;
    expect(attente.getAttribute('aria-disabled')).toBe('true');
    expect(attente.hasAttribute('disabled')).toBe(false);
  });

  it('au canapé, installer dit comment revenir à Frogtend', async () => {
    etatJeuSv.mockResolvedValue('pas_installe');
    lister.mockResolvedValue(ok([ALLUME]));
    confirmerFenetre.mockResolvedValue(true);
    installerSv.mockResolvedValue();
    render(ListeServeurs, { props: { canape: true } });
    await attendre();
    await fireEvent.click(bouton('⬇ Installer Palworld')!);
    await attendre();
    expect((confirmerFenetre.mock.calls[0][1] as { message: string }).message).toContain('⊞/Guide');
    expect(toast).toHaveBeenCalledWith('La fenêtre d’installation de Steam s’ouvre : valide-la (⊞/Guide pour revenir à Frogtend).', 'neutre');
  });

  it('Steam installe : un appui explique ; l’état est relu toutes les 5 s, puis « ▶ Jouer » apparaît', async () => {
    vi.useFakeTimers();
    etatJeuSv.mockResolvedValue('en_telechargement');
    lister.mockResolvedValue(ok([ALLUME]));
    render(ListeServeurs);
    await attendre();
    await fireEvent.click(bouton('⏳ Steam installe Palworld…')!);
    expect(toast).toHaveBeenCalledWith('⏳ Steam installe Palworld : regarde sa fenêtre Téléchargements.', 'neutre');
    const avant = etatJeuSv.mock.calls.length;
    etatJeuSv.mockResolvedValue('pret');
    await vi.advanceTimersByTimeAsync(5_000);
    await attendre();
    expect(etatJeuSv.mock.calls.length).toBeGreaterThan(avant);
    expect(bouton('▶ Jouer')).not.toBeNull();
    // Plus de relecture toutes les 5 s une fois prêt.
    const apres = etatJeuSv.mock.calls.length;
    await vi.advanceTimersByTimeAsync(15_000);
    expect(etatJeuSv.mock.calls.length).toBe(apres);
  });

  it('Steam absent : la ligne et « Comment faire » (une explication, rien ne se télécharge)', async () => {
    etatJeuSv.mockResolvedValue('steam_absent');
    lister.mockResolvedValue(ok([ALLUME]));
    informerFenetre.mockResolvedValue();
    render(ListeServeurs);
    await attendre();
    expect(bloc()?.textContent).toContain('⚠ Il faut Steam pour jouer à Palworld');
    await fireEvent.click(bouton('❓ Comment faire')!);
    await attendre();
    expect(informerFenetre).toHaveBeenCalledWith(
      '❓ Il faut Steam pour jouer à Palworld',
      'Demande à un adulte d’installer Steam et de s’y connecter.\nEnsuite, reviens ici : le bouton pour installer Palworld apparaîtra.',
    );
    expect(installerSv).not.toHaveBeenCalled();
    expect(principaux()).toEqual([]);
  });

  it('Steam dit le jeu ouvert mais Frogtend ne le suit pas : « ▶ Reprendre la partie », actif, sans « Comment rejoindre »', async () => {
    lister.mockResolvedValue(ok([ALLUME]));
    etatJeuSv.mockResolvedValue('deja_ouvert');
    preparerSv.mockResolvedValue(-42);
    render(ListeServeurs);
    await attendre();
    const b = bouton('▶ Reprendre la partie')!;
    expect(b.getAttribute('aria-disabled')).toBeNull();
    await fireEvent.click(b);
    await attendre();
    expect(rejoindreFenetre).not.toHaveBeenCalled();
    expect(preparerSv).toHaveBeenCalledWith('p1', 'palworld', true);
    expect(jouerJeu).toHaveBeenCalledWith(-42);
  });

  it('montée pendant la partie d’un AUTRE jeu : « ⏸ Une autre partie est en cours », jamais « ▶ En cours » ni « Jouer »', async () => {
    // 01/12 : « ▶ En cours » s'affichait pendant N'IMPORTE QUELLE partie.
    partie.enJeu = 7;
    lister.mockResolvedValue(ok([ALLUME]));
    render(ListeServeurs);
    await attendre();
    expect(bouton('▶ En cours')).toBeNull();
    expect(bouton('▶ Jouer')).toBeNull();
    const b = bouton('⏸ Une autre partie est en cours')!;
    expect(b.getAttribute('aria-disabled')).toBe('true');
    await fireEvent.click(b);
    expect(toast).toHaveBeenCalledWith('⏸ Une autre partie est en cours : quitte-la pour jouer à Palworld.', 'neutre');
    expect(rejoindreFenetre).not.toHaveBeenCalled();
    expect(preparerSv).not.toHaveBeenCalled();
  });

  it('la partie du jeu de CE serveur (lancée depuis la ludothèque) : « ▶ En cours », un appui l’explique et ne lance rien ; une autre partie : libellé neutre', async () => {
    // L'id local du jeu est servi par le cœur (`jouer.id_jeu`, calculé depuis la recette) : rien n'a été préparé
    // depuis cette carte, la partie a été lancée ailleurs (ludothèque).
    lister.mockResolvedValue(ok([{ ...ALLUME, jouer: { ...JEU, id_jeu: -42 } }]));
    etatJeuSv.mockResolvedValue('deja_ouvert');
    render(ListeServeurs);
    await attendre();
    expect(bouton('▶ Reprendre la partie')).not.toBeNull();
    // Frogtend suit une AUTRE partie : jamais « ▶ En cours » sur cette carte.
    partie.enJeu = 7;
    etatJeuSv.mockResolvedValue('pret');
    window.dispatchEvent(new Event('focus'));
    await attendre();
    expect(bouton('▶ En cours')).toBeNull();
    expect(bouton('⏸ Une autre partie est en cours')?.getAttribute('aria-disabled')).toBe('true');
    // Frogtend suit la partie du jeu de ce serveur : « ▶ En cours » (plus « Reprendre »).
    partie.enJeu = -42;
    etatJeuSv.mockResolvedValue('deja_ouvert');
    window.dispatchEvent(new Event('focus'));
    await attendre();
    expect(bouton('⏸ Une autre partie est en cours')).toBeNull();
    const b = bouton('▶ En cours')!;
    expect(b.getAttribute('aria-disabled')).toBe('true');
    await fireEvent.click(b);
    expect(toast).toHaveBeenCalledWith('▶ Palworld est déjà en cours.', 'neutre');
    expect(rejoindreFenetre).not.toHaveBeenCalled();
    expect(preparerSv).not.toHaveBeenCalled();
  });

  it('la partie finie : l’état « ouvert » lu pendant la partie est relu, la carte revient à « ▶ Jouer » (jamais « Reprendre »)', async () => {
    // Essai de Seb, 01/12 : après avoir quitté Palworld, la carte proposait « ▶ Reprendre la partie » d'un jeu fermé.
    partie.enJeu = -42;
    lister.mockResolvedValue(ok([{ ...ALLUME, jouer: { ...JEU, id_jeu: -42 } }]));
    etatJeuSv.mockResolvedValue('deja_ouvert');
    render(ListeServeurs);
    await attendre();
    expect(bouton('▶ En cours')).not.toBeNull();
    const lectures = etatJeuSv.mock.calls.length;
    // Le jeu se ferme : la partie finit, le cœur dit le jeu prêt.
    etatJeuSv.mockResolvedValue('pret');
    partie.enJeu = null;
    await attendre();
    expect(etatJeuSv.mock.calls.length).toBe(lectures + 1);
    expect(bouton('▶ Reprendre la partie')).toBeNull();
    expect(bouton('▶ Jouer')).not.toBeNull();
    // Rien ne change ensuite : aucune autre lecture en boucle.
    await attendre();
    expect(etatJeuSv.mock.calls.length).toBe(lectures + 1);
  });

  it('la partie finie mais le jeu encore vu ouvert : relu une 2e fois 5 s plus tard, puis plus jamais', async () => {
    // Steam ou un programme annexe du jeu peut mettre quelques secondes à se fermer (avis de l'expert, 01/12).
    vi.useFakeTimers();
    partie.enJeu = -42;
    lister.mockResolvedValue(ok([{ ...ALLUME, jouer: { ...JEU, id_jeu: -42 } }]));
    etatJeuSv.mockResolvedValue('deja_ouvert');
    render(ListeServeurs);
    await vi.advanceTimersByTimeAsync(0);
    await attendre();
    expect(bouton('▶ En cours')).not.toBeNull();
    const lectures = etatJeuSv.mock.calls.length;
    partie.enJeu = null;
    await vi.advanceTimersByTimeAsync(0);
    await attendre();
    expect(etatJeuSv.mock.calls.length).toBe(lectures + 1);
    expect(bouton('▶ Reprendre la partie')).not.toBeNull();
    etatJeuSv.mockResolvedValue('pret');
    await vi.advanceTimersByTimeAsync(5_000);
    await attendre();
    expect(etatJeuSv.mock.calls.length).toBe(lectures + 2);
    expect(bouton('▶ Reprendre la partie')).toBeNull();
    expect(bouton('▶ Jouer')).not.toBeNull();
    await vi.advanceTimersByTimeAsync(20_000);
    await attendre();
    expect(etatJeuSv.mock.calls.length).toBe(lectures + 2);
  });

  it('aucune partie mais un émulateur ouvert seul : « ⏸ Un émulateur est ouvert », un appui l’explique', async () => {
    emulateurSeul.ouvert = true;
    lister.mockResolvedValue(ok([{ ...ALLUME, jouer: { ...JEU, id_jeu: -42 } }]));
    render(ListeServeurs);
    await attendre();
    expect(bouton('▶ Jouer')).toBeNull();
    expect(bouton('⏸ Une autre partie est en cours')).toBeNull();
    const b = bouton('⏸ Un émulateur est ouvert')!;
    expect(b.getAttribute('aria-disabled')).toBe('true');
    await fireEvent.click(b);
    expect(toast).toHaveBeenCalledWith('⏸ Un émulateur est ouvert : ferme-le pour jouer à Palworld.', 'neutre');
    expect(rejoindreFenetre).not.toHaveBeenCalled();
  });

  it('hors ligne : aucun bloc ; une recette hors contrat : une ligne neutre, aucun bouton', async () => {
    lister.mockResolvedValue({ etat: 'hors_ligne', vue_le: 1, serveurs: [ALLUME] });
    render(ListeServeurs);
    await attendre();
    expect(bloc()).toBeNull();
    expect(etatJeuSv).not.toHaveBeenCalled();
    cleanup();
    lister.mockResolvedValue(ok([{ ...ALLUME, jouer: null, recette_hors_contrat: true }]));
    render(ListeServeurs);
    await attendre();
    expect(bloc()?.textContent).toContain('Frogtend ne sait pas encore préparer ce jeu');
    expect(bloc()?.querySelector('button')).toBeNull();
  });
});

describe('SV5 : 🎮 Pour jouer à Minecraft (installation Hikari déjà sur ce PC)', () => {
  /** La recette réelle de Minecraft, telle que le cœur la rend (forme « programme »). */
  const PROGRAMME = {
    programme: 'prismlauncher.exe',
    arguments: ['--launch', 'Hikari', '--server', 'mc1.hikari-no-sekai.fr:25565'],
    appid_existant: '{6F1B6C5E-8A2D-4C3F-9B7E-48A1C9D0E2F1}',
    version_installeur: '20261124-1737',
    id_jeu: -7,
  };
  const MC: Serveur = serveur({ programme: PROGRAMME });
  const PAL: Serveur = {
    ...PALWORLD,
    statut: 'en_ligne',
    demande: null,
    droits: { voir: true, demander: false, valider: false, piloter: false },
    jouer: { jeu: 'Palworld', boutique: 'steam', appid: '1623730', adresse: 'pal-1.ecto1.me:8211', a_la_main: null, id_jeu: -42 },
  };
  const bouton = (nom: string) => screen.queryByRole('button', { name: nom });
  const blocDe = (cle: string) => document.querySelector(`article[data-cle="${cle}"] section.jouer`);

  it('prêt : le bloc est là, « ▶ Jouer » principal ; seule la clé part vers le cœur', async () => {
    lister.mockResolvedValue(ok([MC]));
    render(ListeServeurs);
    await attendre();
    expect(etatMcSv).toHaveBeenCalledWith('p1', 'minecraft-hikari');
    expect(etatJeuSv).not.toHaveBeenCalled();
    expect(blocDe('minecraft-hikari')?.textContent).toContain('🎮 Pour jouer');
    expect([...document.querySelectorAll('article .btn.primary')].map((b) => b.textContent?.trim())).toEqual(['▶ Jouer']);
  });

  it('▶ Jouer : la fenêtre « 🎮 Rejoindre » (sans Steam, sans adresse à taper, rien à copier), puis Prism lancé par le cœur', async () => {
    lister.mockResolvedValue(ok([MC]));
    rejoindreFenetre.mockResolvedValue(true);
    render(ListeServeurs);
    await attendre();
    await fireEvent.click(bouton('▶ Jouer')!);
    await attendre();
    const [titre, o] = rejoindreFenetre.mock.calls[0];
    expect(titre).toBe('🎮 Rejoindre Hikari no Sekai');
    expect(o.libelleValider).toBe('▶ Lancer Minecraft');
    expect(o.etapes.map((e) => e.texte)).toEqual([
      'Clique sur « ▶ Lancer Minecraft » : Minecraft s’ouvre et rejoint le serveur tout seul.',
      'Il se met d’abord à jour : ça peut prendre une minute.',
      'La première fois, Prism Launcher te demande ton compte Microsoft : connecte-toi dans sa fenêtre.',
    ]);
    expect(o.copier).toBeUndefined();
    expect(JSON.stringify(rejoindreFenetre.mock.calls)).not.toContain('Steam');
    expect(JSON.stringify(rejoindreFenetre.mock.calls)).not.toContain('Tape l');
    expect(jouerMcSv).toHaveBeenCalledWith('p1', 'minecraft-hikari');
    expect(preparerSv).not.toHaveBeenCalled();
    expect(jouerJeu).not.toHaveBeenCalled();
    // L'adresse reste sur la carte, comme avant.
    expect(texte()).toContain('mc1.hikari-no-sekai.fr:25565');
  });

  it('▶ Jouer annulé : rien ne part ; au canapé : la même fenêtre, avec clavier et souris et ⊞/Guide', async () => {
    lister.mockResolvedValue(ok([MC]));
    rejoindreFenetre.mockResolvedValue(false);
    render(ListeServeurs, { canape: true });
    await attendre();
    await fireEvent.click(bouton('▶ Jouer')!);
    await attendre();
    expect(jouerMcSv).not.toHaveBeenCalled();
    const [, o] = rejoindreFenetre.mock.calls[0];
    expect(o.message).toContain('🖱 Minecraft se joue au clavier et à la souris.');
    expect(o.message).toContain('⊞/Guide pour revenir à Frogtend');
    expect(o.etapes).toHaveLength(3);
    expect(o.copier).toBeUndefined();
    // Le focus revient dans le bloc (manette).
    expect(blocDe('minecraft-hikari')?.contains(document.activeElement)).toBe(true);
  });

  it('un refus du cœur au lancement est dit, la liste est relue', async () => {
    lister.mockResolvedValue(ok([MC]));
    rejoindreFenetre.mockResolvedValue(true);
    jouerMcSv.mockRejectedValue({ sorte: 'refus', motif: 'Prism Launcher est déjà ouvert : ferme-le, puis relance.' });
    render(ListeServeurs);
    await attendre();
    const lectures = lister.mock.calls.length;
    await fireEvent.click(bouton('▶ Jouer')!);
    await attendre();
    expect(toast).toHaveBeenCalledWith('⚠ Prism Launcher est déjà ouvert : ferme-le, puis relance.', 'alerte');
    expect(lister.mock.calls.length).toBeGreaterThan(lectures);
  });

  it('pendant la partie de CE serveur : « ▶ En cours » (jamais « Un émulateur est ouvert ») ; Palworld : « Une autre partie »', async () => {
    lister.mockResolvedValue(ok([MC, PAL]));
    etatMcSv.mockResolvedValue('deja_ouvert');
    surEvenementPartieServeur({ sorte: 'debut', cle: 'minecraft-hikari', nom: 'Minecraft', id: -7 });
    render(ListeServeurs);
    await attendre();
    const b = blocDe('minecraft-hikari')!.querySelector('button')!;
    expect(b.textContent?.trim()).toBe('▶ En cours');
    expect(b.getAttribute('aria-disabled')).toBe('true');
    expect(texte()).not.toContain('Un émulateur est ouvert');
    expect(blocDe('palworld')!.querySelector('button')!.textContent?.trim()).toBe('⏸ Une autre partie est en cours');
    await fireEvent.click(b);
    expect(toast).toHaveBeenCalledWith('▶ Minecraft est déjà en cours.', 'neutre');
    expect(rejoindreFenetre).not.toHaveBeenCalled();
    expect(jouerMcSv).not.toHaveBeenCalled();
  });

  it('pendant une AUTRE partie : « ⏸ Une autre partie est en cours » sur Minecraft', async () => {
    partie.enJeu = -42;
    lister.mockResolvedValue(ok([MC]));
    render(ListeServeurs);
    await attendre();
    expect(bouton('⏸ Une autre partie est en cours')).not.toBeNull();
    expect(bouton('▶ Jouer')).toBeNull();
  });

  it('la partie finie : l’état est relu, « ▶ Jouer » revient ; Prism resté ouvert (ouvert par Frogtend) : dit', async () => {
    lister.mockResolvedValue(ok([MC]));
    etatMcSv.mockResolvedValue('deja_ouvert');
    surEvenementPartieServeur({ sorte: 'debut', cle: 'minecraft-hikari', nom: 'Minecraft', id: -7 });
    render(ListeServeurs);
    await attendre();
    expect(bouton('▶ En cours')).not.toBeNull();
    const lectures = etatMcSv.mock.calls.length;
    etatMcSv.mockResolvedValue('pret');
    surEvenementPartieServeur({ sorte: 'fin', cle: 'minecraft-hikari', nom: 'Minecraft', prism_reste: true });
    await attendre();
    expect(etatMcSv.mock.calls.length).toBe(lectures + 1);
    expect(bouton('▶ Jouer')).not.toBeNull();
    expect(bouton('▶ Reprendre la partie')).toBeNull();
    expect(toast).toHaveBeenCalledWith('Minecraft est fermé. Tu peux fermer la fenêtre de Prism Launcher.', 'neutre');
    // Prism fermé avec le jeu : rien à dire.
    toast.mockReset();
    surEvenementPartieServeur({ sorte: 'debut', cle: 'minecraft-hikari', nom: 'Minecraft', id: -7 });
    surEvenementPartieServeur({ sorte: 'fin', cle: 'minecraft-hikari', nom: 'Minecraft', prism_reste: false });
    await attendre();
    expect(toast).not.toHaveBeenCalled();
  });

  it('déjà ouvert mais pas suivi : « ▶ Reprendre la partie », suivi sans fenêtre ni relance', async () => {
    lister.mockResolvedValue(ok([MC]));
    etatMcSv.mockResolvedValue('deja_ouvert');
    render(ListeServeurs);
    await attendre();
    const b = bouton('▶ Reprendre la partie')!;
    expect(b.classList.contains('primary')).toBe(true);
    await fireEvent.click(b);
    await attendre();
    expect(reprendreMcSv).toHaveBeenCalledWith('p1', 'minecraft-hikari');
    expect(jouerMcSv).not.toHaveBeenCalled();
    expect(rejoindreFenetre).not.toHaveBeenCalled();
  });

  it('Prism ouvert seul : le bouton est inactif, un appui l’explique, rien ne part', async () => {
    lister.mockResolvedValue(ok([MC]));
    etatMcSv.mockResolvedValue('prism_seul');
    render(ListeServeurs);
    await attendre();
    const b = blocDe('minecraft-hikari')!.querySelector('button')!;
    expect(b.getAttribute('aria-disabled')).toBe('true');
    await fireEvent.click(b);
    expect(toast).toHaveBeenCalledWith('Prism Launcher est déjà ouvert : ferme-le, puis relance.', 'neutre');
    expect(rejoindreFenetre).not.toHaveBeenCalled();
    expect(jouerMcSv).not.toHaveBeenCalled();
  });

  it('rien d’installé sans preuve (inconnu) : une ligne sans bouton ; abîmé : la ligne et « ❓ Comment faire »', async () => {
    lister.mockResolvedValue(ok([MC]));
    etatMcSv.mockResolvedValue('inconnu');
    render(ListeServeurs);
    await attendre();
    expect(blocDe('minecraft-hikari')?.textContent).toContain('Frogtend ne peut pas vérifier si Minecraft Hikari est sur ce PC.');
    expect(blocDe('minecraft-hikari')?.querySelector('button')).toBeNull();
    etatMcSv.mockResolvedValue('abime');
    window.dispatchEvent(new Event('focus'));
    await attendre();
    expect(blocDe('minecraft-hikari')?.textContent).toContain('⚠ Minecraft Hikari est abîmé sur ce PC.');
    await fireEvent.click(bouton('❓ Comment faire')!);
    await attendre();
    expect(informerFenetre).toHaveBeenCalledWith('❓ Comment faire', 'Demande à un adulte de réinstaller Minecraft Hikari. Bientôt, Frogtend pourra le réinstaller sans rien perdre.');
  });

  it('pendant la partie Minecraft : aucun relevé, et c’est dit ; la partie finie, les relevés reprennent', async () => {
    vi.useFakeTimers();
    lister.mockResolvedValue(ok([MC]));
    render(ListeServeurs);
    await vi.advanceTimersByTimeAsync(0);
    await attendre();
    expect(lister).toHaveBeenCalledTimes(1);
    surEvenementPartieServeur({ sorte: 'debut', cle: 'minecraft-hikari', nom: 'Minecraft', id: -7 });
    await attendre();
    expect(texte()).toContain('Pendant ta partie, la liste n’est pas remise à jour.');
    await vi.advanceTimersByTimeAsync(5 * 60_000);
    expect(lister).toHaveBeenCalledTimes(1);
    surEvenementPartieServeur({ sorte: 'fin', cle: 'minecraft-hikari', nom: 'Minecraft', prism_reste: false });
    await vi.advanceTimersByTimeAsync(60_000);
    await attendre();
    expect(lister).toHaveBeenCalledTimes(2);
    expect(texte()).not.toContain('Pendant ta partie');
  });

  it('pendant l’ouverture de Minecraft : « ⏳ Un instant… » sur sa carte (jamais « ▶ En cours »), « Une autre partie » ailleurs', async () => {
    lister.mockResolvedValue(ok([MC, PAL]));
    let rendre: () => void = () => {};
    jouerMcSv.mockReturnValue(new Promise<void>((r) => (rendre = r)));
    rejoindreFenetre.mockResolvedValue(true);
    render(ListeServeurs);
    await attendre();
    await fireEvent.click(blocDe('minecraft-hikari')!.querySelector('button')!);
    await attendre();
    expect(jouerMcSv).toHaveBeenCalled();
    expect(blocDe('minecraft-hikari')!.querySelector('button')!.textContent?.trim()).toBe('⏳ Un instant…');
    expect(texte()).not.toContain('▶ En cours');
    expect(blocDe('palworld')!.querySelector('button')!.textContent?.trim()).toBe('⏸ Une autre partie est en cours');
    rendre();
    await attendre();
  });

  it('éteint : rien à jouer ; hors ligne : aucun bloc, rien de lu', async () => {
    lister.mockResolvedValue(ok([{ ...MC, statut: 'arrete', droits: { voir: true, demander: true, valider: false, piloter: false } }]));
    render(ListeServeurs);
    await attendre();
    expect(blocDe('minecraft-hikari')).toBeNull();
    expect(bouton('▶ Jouer')).toBeNull();
    cleanup();
    etatMcSv.mockReset();
    lister.mockResolvedValue({ etat: 'hors_ligne', vue_le: 1, serveurs: [MC] });
    render(ListeServeurs);
    await attendre();
    expect(blocDe('minecraft-hikari')).toBeNull();
    expect(etatMcSv).not.toHaveBeenCalled();
  });
});

describe('SV6 : ⬇ Installer Minecraft Hikari depuis la carte', () => {
  const PROGRAMME = {
    programme: 'prismlauncher.exe',
    arguments: ['--launch', 'Hikari', '--server', 'mc1.hikari-no-sekai.fr:25565'],
    appid_existant: '{6F1B6C5E-8A2D-4C3F-9B7E-48A1C9D0E2F1}',
    version_installeur: '20261202-1840',
    id_jeu: -7,
    sha256: 'db323859e7c8b059a0123271de9b3fbc17bce922b6498a7b2616c9db2fa1ad4c',
    taille: 30334063,
    taille_installee: 1335290992,
    taille_typique: '≈ 1,9 Go',
  };
  const MC: Serveur = serveur({ programme: PROGRAMME });
  const PREP = {
    nom: 'Minecraft Hikari',
    taille: 30334063,
    taille_installee: 1335290992,
    taille_typique: '≈ 1,9 Go',
    dossier: 'D:\\Frogtend\\Jeux\\serveurs\\minecraft-hikari',
    sha256: 'db323859e7c8b059a0123271de9b3fbc17bce922b6498a7b2616c9db2fa1ad4c',
    libre: 500e9,
    deja_recus: 0,
    refus: null,
  };
  const bouton = (nom: string) => screen.queryByRole('button', { name: nom });
  const blocDe = (cle: string) => document.querySelector(`article[data-cle="${cle}"] section.jouer`);
  const MESSAGE_ACCORD = [
    'Frogtend téléchargera son installeur depuis Firehouse : 28,9 Mo.',
    'Au premier lancement, Minecraft télécharge encore ≈ 1,9 Go (Java, le jeu, le pack du serveur).',
    'Une fois installé, Minecraft prend environ 1,2 Go.',
    'Il ira dans D:\\Frogtend\\Jeux\\serveurs\\minecraft-hikari.',
    'Rien à faire pendant l’installation, et pas de mot de passe administrateur.',
    'La première fois que tu joueras, Windows pourra demander d’autoriser Java : choisis « Autoriser ».',
  ].join('\n');

  beforeEach(() => {
    etatMcSv.mockResolvedValue('absent');
    preparerMcSv.mockResolvedValue({ ...PREP });
  });

  it('absent prouvé : « ⬇ Installer » principal ; l’accord, l’installation (dossier et empreinte acceptés), le succès, « ▶ Jouer » avec le focus', async () => {
    lister.mockResolvedValue(ok([MC]));
    confirmerFenetre.mockResolvedValue(true);
    installerMcSv.mockImplementation(async () => {
      etatMcSv.mockResolvedValue('pret');
      return { issue: 'installe' };
    });
    render(ListeServeurs);
    await attendre();
    const b = bouton('⬇ Installer Minecraft Hikari')!;
    expect(b.classList.contains('primary')).toBe(true);
    b.focus();
    await fireEvent.click(b);
    await attendre();
    expect(preparerMcSv).toHaveBeenCalledWith('p1', 'minecraft-hikari');
    expect(confirmerFenetre).toHaveBeenCalledWith('⬇ Installer Minecraft Hikari ?', { message: MESSAGE_ACCORD, libelleValider: '⬇ Installer' });
    // Ce que la personne a accepté part avec le oui (le cœur refuse autre chose).
    expect(installerMcSv).toHaveBeenCalledWith('p1', 'minecraft-hikari', PREP.dossier, PREP.sha256, 7);
    expect(avecProgresFn.mock.calls[0][0]).toBe('⬇ Minecraft Hikari');
    expect(avecProgresFn.mock.calls[0][3]).toEqual({ etape: 'telechargement', total: 30334063, faits: 0 });
    expect(toast).toHaveBeenCalledWith('✅ Minecraft Hikari est installé.', 'ok');
    const jouer = bouton('▶ Jouer')!;
    expect(jouer).not.toBeNull();
    expect(document.activeElement).toBe(jouer);
    expect(texte()).not.toContain('db323859');
  });

  it('après le succès, « ⬇ Installer » ne réapparaît jamais pendant la relecture de l’état', async () => {
    lister.mockResolvedValue(ok([MC]));
    confirmerFenetre.mockResolvedValue(true);
    let rendre: (e: string) => void = () => {};
    installerMcSv.mockImplementation(async () => {
      // La relecture de l'état après l'installation reste en attente.
      etatMcSv.mockReturnValue(new Promise<string>((r) => (rendre = r)));
      return { issue: 'installe' };
    });
    render(ListeServeurs);
    await attendre();
    await fireEvent.click(bouton('⬇ Installer Minecraft Hikari')!);
    await attendre();
    expect(toast).toHaveBeenCalledWith('✅ Minecraft Hikari est installé.', 'ok');
    expect(bouton('⬇ Installer Minecraft Hikari')).toBeNull();
    expect(bouton('⏳ Installation de Minecraft Hikari…')).not.toBeNull();
    rendre('pret');
    await attendre();
    expect(bouton('⬇ Installer Minecraft Hikari')).toBeNull();
    expect(bouton('▶ Jouer')).not.toBeNull();
  });

  it('un « non » n’appelle rien ; pas assez de place : une fenêtre, rien ne se télécharge', async () => {
    lister.mockResolvedValue(ok([MC]));
    confirmerFenetre.mockResolvedValue(false);
    render(ListeServeurs);
    await attendre();
    await fireEvent.click(bouton('⬇ Installer Minecraft Hikari')!);
    await attendre();
    expect(installerMcSv).not.toHaveBeenCalled();
    expect(avecProgresFn).not.toHaveBeenCalled();
    preparerMcSv.mockResolvedValue({ ...PREP, refus: 'Pas assez de place sur le disque : il faut 1,1 Go libres, il en reste 200 Mo.' });
    await fireEvent.click(bouton('⬇ Installer Minecraft Hikari')!);
    await attendre();
    expect(informerFenetre).toHaveBeenCalledWith('⬇ Installer Minecraft Hikari', 'Pas assez de place sur le disque : il faut 1,1 Go libres, il en reste 200 Mo.');
    expect(confirmerFenetre).toHaveBeenCalledTimes(1);
    expect(installerMcSv).not.toHaveBeenCalled();
  });

  it('pendant une partie : le bouton de la partie, et un appui direct est dit sans rien préparer', async () => {
    partie.enJeu = -42;
    lister.mockResolvedValue(ok([MC]));
    render(ListeServeurs);
    await attendre();
    expect(bouton('⬇ Installer Minecraft Hikari')).toBeNull();
    expect(bouton('⏸ Une autre partie est en cours')).not.toBeNull();
    // Le module, appelé quand même (une autre vue) : il le dit, sans rien demander au cœur.
    const { installerMinecraft } = await import('./minecraft.svelte');
    expect(await installerMinecraft('p1', MC, false, () => true)).toBe('annule');
    expect(toast).toHaveBeenCalledWith('⏸ Une partie est en cours : installe Minecraft Hikari quand elle sera finie.', 'neutre');
    expect(preparerMcSv).not.toHaveBeenCalled();
  });

  it('pendant l’installation : un bouton inactif qui explique ; un 2e appui ne relance rien ; elle survit au changement d’onglet', async () => {
    lister.mockResolvedValue(ok([MC]));
    confirmerFenetre.mockResolvedValue(true);
    let finir: (v: { issue: string }) => void = () => {};
    installerMcSv.mockReturnValue(new Promise((r) => (finir = r)));
    render(ListeServeurs);
    await attendre();
    await fireEvent.click(bouton('⬇ Installer Minecraft Hikari')!);
    await attendre();
    const b = bouton('⏳ Installation de Minecraft Hikari…')!;
    expect(b.getAttribute('aria-disabled')).toBe('true');
    await fireEvent.click(b);
    expect(toast).toHaveBeenCalledWith('⏳ Minecraft Hikari s’installe : attends la fin.', 'neutre');
    expect(installerMcSv).toHaveBeenCalledTimes(1);
    expect(preparerMcSv).toHaveBeenCalledTimes(1);
    expect(avertissementSortieHikari()).toBe('« Minecraft Hikari » est en train de se télécharger : rien ne sera installé, ⬇ Installer reprendra où il en était.');
    const surProgres = avecProgresFn.mock.calls[0][4] as (p: { etape: string }) => void;
    surProgres({ etape: 'installation' });
    expect(avertissementSortieHikari()).toBe('« Minecraft Hikari » est en train de s’installer : laisse-le finir avant de fermer.');
    cleanup();
    render(ListeServeurs);
    await attendre();
    expect(bouton('⏳ Installation de Minecraft Hikari…')).not.toBeNull();
    expect(bouton('⬇ Installer Minecraft Hikari')).toBeNull();
    etatMcSv.mockResolvedValue('pret');
    finir({ issue: 'installe' });
    await attendre();
    expect(toast).toHaveBeenCalledWith('✅ Minecraft Hikari est installé.', 'ok');
    expect(avertissementSortieHikari()).toBeNull();
    expect(bouton('▶ Jouer')).not.toBeNull();
  });

  it('succès serveur éteint : le message reste jusqu’à sa fermeture ; le bloc disparaît sans rien dire de plus', async () => {
    lister.mockResolvedValue(ok([{ ...MC, statut: 'arrete' }]));
    confirmerFenetre.mockResolvedValue(true);
    installerMcSv.mockImplementation(async () => {
      etatMcSv.mockResolvedValue('pret');
      return { issue: 'installe' };
    });
    render(ListeServeurs);
    await attendre();
    expect(bouton('⬇ Installer Minecraft Hikari')!.classList.contains('primary')).toBe(false);
    await fireEvent.click(bouton('⬇ Installer Minecraft Hikari')!);
    await attendre();
    expect(toast).toHaveBeenCalledWith('✅ Minecraft Hikari est installé. « ▶ Jouer » apparaîtra quand le serveur sera allumé.', 'ok', { jusquaFermeture: true });
    expect(blocDe('minecraft-hikari')).toBeNull();
  });

  it('un nouvel installeur : la liste est relue AVANT de le dire, et le message reste', async () => {
    lister.mockResolvedValue(ok([MC]));
    confirmerFenetre.mockResolvedValue(true);
    installerMcSv.mockResolvedValue({ issue: 'nouvel_installeur' });
    render(ListeServeurs);
    await attendre();
    const lectures = lister.mock.calls.length;
    let lecturesAuMessage = -1;
    toast.mockImplementation((m: unknown) => {
      if (typeof m === 'string' && m.startsWith('Firehouse propose un nouvel installeur')) lecturesAuMessage = lister.mock.calls.length;
    });
    await fireEvent.click(bouton('⬇ Installer Minecraft Hikari')!);
    await attendre();
    expect(toast).toHaveBeenCalledWith('Firehouse propose un nouvel installeur de Minecraft Hikari : appuie de nouveau sur « ⬇ Installer Minecraft Hikari ».', 'neutre', { jusquaFermeture: true });
    expect(lecturesAuMessage).toBeGreaterThan(lectures);
  });

  it('les échecs APRÈS l’accord : dans une fenêtre (jamais un nouvel essai seul) ; un profil changé : rien, et rien n’est relu', async () => {
    lister.mockResolvedValue(ok([MC]));
    confirmerFenetre.mockResolvedValue(true);
    for (const [sorte, motif] of [
      ['serveur', 'Le fichier reçu est abîmé : il a été effacé, rien n’est installé. Réessaie plus tard.'],
      ['serveur', 'L’installeur de Minecraft Hikari s’est arrêté sans finir. Frogtend n’a rien effacé ; une installation incomplète peut être restée : elle sera réparée avec la future réinstallation.'],
      ['serveur', 'L’installeur de Minecraft Hikari n’a pas pu démarrer : rien n’a été installé. Réessaie ; si ça recommence, demande à un adulte.'],
      ['reseau', 'La connexion a été coupée : rien n’est installé. Réessaie quand Internet revient.'],
      ['refus', 'Cet installeur demande les droits administrateur : Frogtend ne l’installe pas.'],
    ]) {
      installerMcSv.mockReset();
      installerMcSv.mockRejectedValue({ sorte, motif });
      informerFenetre.mockReset();
      toast.mockReset();
      cleanup();
      render(ListeServeurs);
      await attendre();
      await fireEvent.click(bouton('⬇ Installer Minecraft Hikari')!);
      await attendre();
      expect(installerMcSv).toHaveBeenCalledTimes(1);
      expect(informerFenetre).toHaveBeenCalledWith('⬇ Installer Minecraft Hikari', `⚠ ${motif}`);
      expect(toast).not.toHaveBeenCalledWith(`⚠ ${motif}`, 'alerte');
    }
    // Un échec PENDANT la préparation (avant la fenêtre d'accord) : un toast.
    preparerMcSv.mockRejectedValueOnce({ sorte: 'reseau', motif: 'Firehouse ne répond pas.' });
    toast.mockReset();
    await fireEvent.click(bouton('⬇ Installer Minecraft Hikari')!);
    await attendre();
    expect(toast).toHaveBeenCalledWith('⚠ Firehouse ne répond pas.', 'alerte');
    // Le délai : pas d'échec annoncé.
    installerMcSv.mockReset();
    installerMcSv.mockResolvedValue({ issue: 'en_attente' });
    toast.mockReset();
    await fireEvent.click(bouton('⬇ Installer Minecraft Hikari')!);
    await attendre();
    expect(toast).toHaveBeenCalledWith('⏳ L’installation prend plus de temps que prévu : Frogtend vérifiera plus tard.', 'neutre');
    // Le profil a changé pendant l'installation : rien n'est dit, l'état n'est pas relu.
    installerMcSv.mockReset();
    installerMcSv.mockRejectedValue({ sorte: 'perimee', motif: 'x' });
    toast.mockReset();
    informerFenetre.mockReset();
    const lectures = etatMcSv.mock.calls.length;
    await fireEvent.click(bouton('⬇ Installer Minecraft Hikari')!);
    await attendre();
    expect(toast).not.toHaveBeenCalled();
    expect(informerFenetre).not.toHaveBeenCalled();
    expect(etatMcSv.mock.calls.length).toBe(lectures);
  });

  it('inconnu : une ligne, sans bouton ; installé avec un installeur plus récent : une ligne, sans bouton de plus', async () => {
    lister.mockResolvedValue(ok([MC]));
    etatMcSv.mockResolvedValue('inconnu');
    render(ListeServeurs);
    await attendre();
    expect(blocDe('minecraft-hikari')?.textContent).toContain('Frogtend ne peut pas vérifier si Minecraft Hikari est sur ce PC.');
    expect(blocDe('minecraft-hikari')?.querySelector('button')).toBeNull();
    expect(installationMcSv).not.toHaveBeenCalled();
    cleanup();
    etatMcSv.mockResolvedValue('pret');
    installationMcSv.mockResolvedValue({ en_cours: false, nouvelle_version: true });
    render(ListeServeurs);
    await attendre();
    const ligne = 'Une nouvelle version de Minecraft Hikari existe ; Frogtend saura bientôt la poser. Tu peux jouer avec la tienne.';
    expect(blocDe('minecraft-hikari')?.textContent).toContain(ligne);
    expect([...blocDe('minecraft-hikari')!.querySelectorAll('button')].map((x) => x.textContent?.trim())).toEqual(['▶ Jouer']);
    // Une relecture suivante (même profil) : la ligne reste pendant la relecture (jamais de clignotement).
    let rendre: (v: { en_cours: boolean; nouvelle_version: boolean }) => void = () => {};
    installationMcSv.mockReturnValue(new Promise((r) => (rendre = r)));
    window.dispatchEvent(new Event('focus'));
    await attendre();
    expect(blocDe('minecraft-hikari')?.textContent).toContain(ligne);
    rendre({ en_cours: false, nouvelle_version: true });
    await attendre();
    cleanup();
    etatMcSv.mockResolvedValue('installation');
    render(ListeServeurs);
    await attendre();
    expect(bouton('⏳ Installation de Minecraft Hikari…')?.getAttribute('aria-disabled')).toBe('true');
  });

  it('au canapé : la même fenêtre, avec la souris et ⊞/Guide pour l’autorisation de Java', async () => {
    lister.mockResolvedValue(ok([MC]));
    confirmerFenetre.mockResolvedValue(false);
    render(ListeServeurs, { canape: true });
    await attendre();
    await fireEvent.click(bouton('⬇ Installer Minecraft Hikari')!);
    await attendre();
    const message = (confirmerFenetre.mock.calls[0][1] as { message: string }).message;
    expect(message).toContain('choisis « Autoriser » (à la souris ; ⊞/Guide pour revenir à Frogtend).');
  });
});

describe('SV7 : 📦 Ranger Minecraft Hikari dans Frogtend (codé mais caché : testé avec hors_frogtend vrai)', () => {
  const PROGRAMME = {
    programme: 'prismlauncher.exe',
    arguments: ['--launch', 'Hikari', '--server', 'mc1.hikari-no-sekai.fr:25565'],
    appid_existant: '{6F1B6C5E-8A2D-4C3F-9B7E-48A1C9D0E2F1}',
    version_installeur: '20261202-1840',
    id_jeu: -7,
    sha256: 'db323859e7c8b059a0123271de9b3fbc17bce922b6498a7b2616c9db2fa1ad4c',
    taille: 30334063,
  };
  const MC: Serveur = serveur({ programme: PROGRAMME });
  const PREP = {
    nom: 'Minecraft Hikari',
    dossier: 'D:\\Mes Jeux\\serveurs\\minecraft-hikari',
    ancien: 'D:\\Ailleurs\\Hikari',
    sha256: PROGRAMME.sha256,
    besoin: 6 * 1024 ** 3,
    lecteur: 'D:',
    libre: 500e9,
    installeur: 30334063,
    minutes: 7,
    refus: null,
  };
  const MESSAGE = [
    'Frogtend va déplacer Minecraft Hikari dans D:\\Mes Jeux\\serveurs\\minecraft-hikari.',
    'Tu gardes ta connexion Microsoft, tes mondes, tes cartes, tes captures et tes réglages ; le reste de l’ancien dossier reste dans la copie de sécurité.',
    'Il faut 6 Go libres sur D: : une copie de sécurité est faite d’abord ; après ta prochaine partie, Frogtend te proposera de l’effacer.',
    'Frogtend téléchargera aussi l’installeur depuis Firehouse : 28,9 Mo.',
    'Ça prend environ 7 minutes : ne ferme pas Frogtend et ne joue pas pendant ce temps.',
    'Les raccourcis du Bureau et du menu Démarrer continueront de marcher.',
    '⚠ La première fois que tu joueras ensuite, Windows demandera d’autoriser Java : choisis « Autoriser ». Il peut demander le mot de passe d’un adulte (administrateur). Si personne ne l’a, laisse Minecraft où il est.',
  ].join('\n');
  const OPTIONS = [
    { valeur: 'ranger', libelle: '📦 Ranger dans Frogtend' },
    { valeur: 'laisser', libelle: 'Le laisser où il est', premier: true },
    { valeur: 'ne_plus', libelle: 'Le laisser où il est (ne plus me le proposer)' },
  ];
  const LIGNE = 'Minecraft Hikari est rangé hors de Frogtend. Tu peux jouer comme ça, ou le ranger avec tes autres jeux.';
  const bouton = (nom: string) => screen.queryByRole('button', { name: nom });
  const blocDe = (cle: string) => document.querySelector(`article[data-cle="${cle}"] section.jouer`);
  const bilan = (issue: string, x: Record<string, unknown> = {}) => ({ issue, abri: null, raison: null, ...x });

  beforeEach(() => {
    etatMcSv.mockResolvedValue('pret');
    installationMcSv.mockResolvedValue({ en_cours: false, nouvelle_version: false, hors_frogtend: true, rangement: null });
    preparerRgSv.mockResolvedValue({ ...PREP });
  });

  it('caché (le cœur ne dit pas hors_frogtend) : ni ligne ni bouton de rangement, « ▶ Jouer » intact', async () => {
    installationMcSv.mockResolvedValue({ en_cours: false, nouvelle_version: false });
    lister.mockResolvedValue(ok([MC]));
    render(ListeServeurs);
    await attendre();
    expect(bouton('▶ Jouer')).not.toBeNull();
    expect(bouton('📦 Ranger dans Frogtend')).toBeNull();
    expect(texte()).not.toContain('hors de Frogtend');
  });

  it('au bureau : la ligne, « ▶ Jouer » principal et « 📦 Ranger dans Frogtend » secondaire ; la fenêtre, le rangement, le succès', async () => {
    lister.mockResolvedValue(ok([MC]));
    choisirFenetre.mockResolvedValue('ranger');
    rangerSv.mockImplementation(async () => {
      installationMcSv.mockResolvedValue({ en_cours: false, nouvelle_version: false, hors_frogtend: false, rangement: { etat: 'fini', apres_retrait: true, abri_octets: 1e9, abri_effacable: false } });
      return bilan('range');
    });
    render(ListeServeurs);
    await attendre();
    expect(blocDe('minecraft-hikari')!.textContent).toContain(LIGNE);
    expect(bouton('▶ Jouer')!.classList.contains('primary')).toBe(true);
    const r = bouton('📦 Ranger dans Frogtend')!;
    expect(r.classList.contains('primary')).toBe(false);
    r.focus();
    await fireEvent.click(r);
    await attendre();
    expect(preparerRgSv).toHaveBeenCalledWith('p1', 'minecraft-hikari');
    expect(choisirFenetre).toHaveBeenCalledWith('📦 Ranger Minecraft Hikari dans Frogtend ?', OPTIONS, MESSAGE, { sansAnnuler: true });
    expect(rangerSv).toHaveBeenCalledWith('p1', 'minecraft-hikari', PREP.ancien, PREP.dossier, PREP.sha256, 7);
    expect(avecProgresFn.mock.calls[0][0]).toBe('📦 Minecraft Hikari');
    expect(toast).toHaveBeenCalledWith('✅ Minecraft Hikari est rangé dans Frogtend.', 'ok');
    expect(bouton('📦 Ranger dans Frogtend')).toBeNull();
    expect(document.activeElement?.textContent?.trim()).toBe('▶ Jouer');
    expect(installHikari.cle).toBeNull();
    // Le premier « ▶ Jouer » rappelle l'autorisation de Java (une fois).
    rejoindreFenetre.mockResolvedValue(false);
    await fireEvent.click(bouton('▶ Jouer')!);
    await attendre();
    expect(rejoindreFenetre.mock.calls[0][1].message).toContain('⚠ Windows va demander d’autoriser Java');
  });

  it('« Le laisser où il est » ne fait rien ; « ne plus me le proposer » est noté pour ce PC, puis réactivable', async () => {
    lister.mockResolvedValue(ok([MC]));
    choisirFenetre.mockResolvedValue('laisser');
    render(ListeServeurs);
    await attendre();
    await fireEvent.click(bouton('📦 Ranger dans Frogtend')!);
    await attendre();
    expect(rangerSv).not.toHaveBeenCalled();
    expect(reglerPcFn).not.toHaveBeenCalled();
    choisirFenetre.mockResolvedValue('ne_plus');
    await fireEvent.click(bouton('📦 Ranger dans Frogtend')!);
    await attendre();
    expect(reglerPcFn).toHaveBeenCalledWith('rangementsRefuses', [{ cle: 'minecraft-hikari', nom: 'Hikari no Sekai' }]);
    expect(rangerSv).not.toHaveBeenCalled();
    cleanup();
    render(ListeServeurs);
    await attendre();
    expect(bouton('📦 Ranger dans Frogtend')).toBeNull();
    expect(texte()).not.toContain('hors de Frogtend');
    expect(bouton('▶ Jouer')).not.toBeNull();
    // Le réglage (bureau) : l'interrupteur le propose de nouveau.
    cleanup();
    render(ReglageRangement);
    await attendre();
    expect(texte()).toContain('📦 Me proposer de ranger le jeu de « Hikari no Sekai » dans Frogtend');
    const s = screen.getByRole('switch');
    expect(s.getAttribute('aria-checked')).toBe('false');
    await fireEvent.click(s);
    await attendre();
    expect(reglerPcFn).toHaveBeenLastCalledWith('rangementsRefuses', []);
    expect(screen.getByRole('switch').getAttribute('aria-checked')).toBe('true');
  });

  it('au canapé : la ligne seule, jamais le bouton ; le réglage « ne plus proposer » se réactive à la manette', async () => {
    lister.mockResolvedValue(ok([MC]));
    render(ListeServeurs, { canape: true });
    await attendre();
    expect(blocDe('minecraft-hikari')!.textContent).toContain('Minecraft Hikari est rangé hors de Frogtend : pour le ranger, ouvre Frogtend sur l’ordinateur.');
    expect(bouton('📦 Ranger dans Frogtend')).toBeNull();
    expect(bouton('▶ Jouer')).not.toBeNull();
    expect(screen.queryByRole('switch')).toBeNull();
    cleanup();
    etat.pc = { rangementsRefuses: [{ cle: 'minecraft-hikari', nom: 'Hikari no Sekai' }] };
    render(ListeServeurs, { canape: true });
    await attendre();
    expect(texte()).not.toContain('hors de Frogtend');
    await fireEvent.click(screen.getByRole('switch'));
    await attendre();
    expect(reglerPcFn).toHaveBeenCalledWith('rangementsRefuses', []);
  });

  it('pendant le rangement : « ⏳ Rangement… » inactif ; fermer pendant la copie est sans danger, après le retrait jamais', async () => {
    lister.mockResolvedValue(ok([MC]));
    choisirFenetre.mockResolvedValue('ranger');
    let finir: (b: unknown) => void = () => {};
    let progres: (p: { etape: string }) => void = () => {};
    avecProgresFn.mockImplementation((_m: string, _a: boolean, travail: (suivi: number) => Promise<unknown>, _d: unknown, sur: (p: { etape: string }) => void) => {
      progres = sur;
      void travail(7);
      return new Promise((r) => (finir = r));
    });
    rangerSv.mockResolvedValue(bilan('range'));
    render(ListeServeurs);
    await attendre();
    await fireEvent.click(bouton('📦 Ranger dans Frogtend')!);
    await attendre();
    const b = bouton('⏳ Rangement de Minecraft Hikari…')!;
    expect(b.getAttribute('aria-disabled')).toBe('true');
    expect(bouton('▶ Jouer')).toBeNull();
    await fireEvent.click(b);
    expect(toast).toHaveBeenCalledWith('⏳ Minecraft Hikari est en train d’être rangé : attends la fin.', 'neutre');
    progres({ etape: 'copie' });
    expect(avertissementSortieHikari()).toBe('« Minecraft Hikari » est en train d’être copié : si tu fermes, ton jeu ne bouge pas ; au prochain démarrage, Frogtend te proposera de finir ou de tout remettre comme avant.');
    expect(blocageSortieHikari()).toBeNull();
    progres({ etape: 'retrait_ancien' });
    expect(blocageSortieHikari()).toBe('Minecraft Hikari est à moitié rangé : laisse-le finir.');
    expect(avertissementSortieHikari()).toBeNull();
    finir(bilan('range'));
    await attendre();
    expect(blocageSortieHikari()).toBeNull();
    expect(installHikari.operation).toBeNull();
  });

  it('interrompu : au bureau « ▶ Finir le rangement » et « ↩ Remettre comme avant » ; au canapé la ligne seule, pas de Jouer', async () => {
    etatMcSv.mockResolvedValue('installation');
    installationMcSv.mockResolvedValue({ en_cours: true, nouvelle_version: false, hors_frogtend: false, rangement: { etat: 'interrompu', apres_retrait: true, abri_octets: 1e9, abri_effacable: false } });
    lister.mockResolvedValue(ok([MC]));
    render(ListeServeurs);
    await attendre();
    expect(blocDe('minecraft-hikari')!.textContent).toContain('⚠ Le rangement de Minecraft Hikari a été interrompu. Tes affaires sont en sécurité.');
    expect(bouton('▶ Finir le rangement')).not.toBeNull();
    expect(bouton('↩ Remettre comme avant')).not.toBeNull();
    expect(bouton('▶ Jouer')).toBeNull();
    // Finir : le cœur reprend ; rangé.
    finirRgSv.mockImplementation(async () => {
      etatMcSv.mockResolvedValue('pret');
      installationMcSv.mockResolvedValue({ en_cours: false, nouvelle_version: false, hors_frogtend: false, rangement: { etat: 'fini', apres_retrait: true, abri_octets: 1e9, abri_effacable: false } });
      return bilan('range');
    });
    await fireEvent.click(bouton('▶ Finir le rangement')!);
    await attendre();
    expect(finirRgSv).toHaveBeenCalledWith('p1', 'minecraft-hikari', 7);
    expect(toast).toHaveBeenCalledWith('✅ Minecraft Hikari est rangé dans Frogtend.', 'ok');
    expect(bouton('▶ Jouer')).not.toBeNull();
    cleanup();
    etatMcSv.mockResolvedValue('installation');
    installationMcSv.mockResolvedValue({ en_cours: true, nouvelle_version: false, hors_frogtend: false, rangement: { etat: 'interrompu', apres_retrait: true, abri_octets: 1e9, abri_effacable: false } });
    render(ListeServeurs, { canape: true });
    await attendre();
    expect(blocDe('minecraft-hikari')!.textContent).toContain('a été interrompu');
    expect(blocDe('minecraft-hikari')!.querySelectorAll('button').length).toBe(0);
  });

  it('« ↩ Remettre comme avant » : revenu à sa place, ou raté — la copie reste, son dossier dit, « 📂 Ouvrir le dossier de la copie »', async () => {
    etatMcSv.mockResolvedValue('installation');
    installationMcSv.mockResolvedValue({ en_cours: true, nouvelle_version: false, rangement: { etat: 'interrompu', apres_retrait: true, abri_octets: 1, abri_effacable: false } });
    lister.mockResolvedValue(ok([MC]));
    remettreSv.mockResolvedValue(bilan('remis'));
    render(ListeServeurs);
    await attendre();
    await fireEvent.click(bouton('↩ Remettre comme avant')!);
    await attendre();
    expect(remettreSv).toHaveBeenCalledWith('p1', 'minecraft-hikari', 7);
    expect(informerFenetre).toHaveBeenCalledWith('↩ Minecraft Hikari', 'Minecraft Hikari est revenu à sa place : tu peux jouer comme avant. Rien n’a été perdu.');
    remettreSv.mockResolvedValue(bilan('remis_rate', { abri: 'D:\\Mes Jeux\\Installeurs Frogtend\\serveurs\\minecraft-hikari\\abri-1' }));
    choisirFenetre.mockResolvedValue('ouvrir');
    await fireEvent.click(bouton('↩ Remettre comme avant')!);
    await attendre();
    expect(choisirFenetre).toHaveBeenCalledWith(
      '⚠ Minecraft Hikari',
      [
        { valeur: 'ouvrir', libelle: '📂 Ouvrir le dossier de la copie' },
        { valeur: 'fermer', libelle: 'Fermer', premier: true },
      ],
      '⚠ Minecraft Hikari n’a pas pu être rangé. Tes mondes, tes cartes et ta connexion sont gardés dans D:\\Mes Jeux\\Installeurs Frogtend\\serveurs\\minecraft-hikari\\abri-1. Ne supprime pas ce dossier. Demande de l’aide à la personne qui s’occupe de Frogtend.',
      { sansAnnuler: true },
    );
    expect(ouvrirAbriSv).toHaveBeenCalledWith('p1', 'minecraft-hikari');
  });

  it('un rangement interrompu après le retrait, dit dans une fenêtre ; une erreur du cœur aussi (jamais de nouvel essai seul)', async () => {
    lister.mockResolvedValue(ok([MC]));
    choisirFenetre.mockResolvedValue('ranger');
    rangerSv.mockResolvedValue(bilan('interrompu', { raison: 'L’installation de Minecraft Hikari prend plus de temps que prévu.' }));
    render(ListeServeurs);
    await attendre();
    await fireEvent.click(bouton('📦 Ranger dans Frogtend')!);
    await attendre();
    expect(informerFenetre.mock.calls[0][0]).toBe('📦 Ranger Minecraft Hikari');
    expect(informerFenetre.mock.calls[0][1]).toContain('⚠ Le rangement de Minecraft Hikari a été interrompu. Tes affaires sont en sécurité.');
    rangerSv.mockRejectedValue({ sorte: 'refus', motif: 'Minecraft Hikari est ouvert : ferme-le, puis recommence. Rien n’a bougé.' });
    await fireEvent.click(bouton('📦 Ranger dans Frogtend')!);
    await attendre();
    expect(informerFenetre).toHaveBeenLastCalledWith('📦 Ranger Minecraft Hikari', '⚠ Minecraft Hikari est ouvert : ferme-le, puis recommence. Rien n’a bougé.');
    expect(rangerSv).toHaveBeenCalledTimes(2);
  });

  it('accord à redemander : la liste relue, puis dit ; refus de la fenêtre : rien ne part', async () => {
    lister.mockResolvedValue(ok([MC]));
    choisirFenetre.mockResolvedValue('ranger');
    rangerSv.mockResolvedValue(bilan('accord_a_redemander'));
    render(ListeServeurs);
    await attendre();
    const avant = lister.mock.calls.length;
    await fireEvent.click(bouton('📦 Ranger dans Frogtend')!);
    await attendre();
    expect(lister.mock.calls.length).toBeGreaterThan(avant);
    expect(toast).toHaveBeenCalledWith('Le dossier des jeux a changé depuis ton accord : appuie de nouveau sur « 📦 Ranger dans Frogtend » pour voir le nouveau.', 'neutre', { jusquaFermeture: true });
    preparerRgSv.mockResolvedValue({ ...PREP, refus: 'Pas assez de place sur D: : il faut 6 Go libres, il en reste 1 Go.' });
    rangerSv.mockClear();
    await fireEvent.click(bouton('📦 Ranger dans Frogtend')!);
    await attendre();
    expect(informerFenetre).toHaveBeenLastCalledWith('📦 Ranger Minecraft Hikari', 'Pas assez de place sur D: : il faut 6 Go libres, il en reste 1 Go.');
    expect(rangerSv).not.toHaveBeenCalled();
  });

  it('après une partie réussie : « 🗑 Effacer la copie de sécurité » au bureau, seulement sur un « oui »', async () => {
    installationMcSv.mockResolvedValue({ en_cours: false, nouvelle_version: false, hors_frogtend: false, rangement: { etat: 'fini', apres_retrait: true, abri_octets: 1288490188, abri_effacable: true } });
    lister.mockResolvedValue(ok([MC]));
    confirmerFenetre.mockResolvedValue(false);
    render(ListeServeurs);
    await attendre();
    const b = bouton('🗑 Effacer la copie de sécurité (1,2 Go)')!;
    await fireEvent.click(b);
    await attendre();
    expect(confirmerFenetre.mock.calls[0][0]).toBe('🗑 Effacer la copie de sécurité ?');
    expect(effacerAbriSv).not.toHaveBeenCalled();
    confirmerFenetre.mockResolvedValue(true);
    effacerAbriSv.mockResolvedValue(1288490188);
    await fireEvent.click(bouton('🗑 Effacer la copie de sécurité (1,2 Go)')!);
    await attendre();
    expect(effacerAbriSv).toHaveBeenCalledWith('p1', 'minecraft-hikari');
    cleanup();
    render(ListeServeurs, { canape: true });
    await attendre();
    expect(screen.queryByRole('button', { name: /Effacer la copie/ })).toBeNull();
  });

  it('interrompu AVANT le retrait : « ▶ Jouer » reste ouvert et principal, finir et remettre en secondaire', async () => {
    installationMcSv.mockResolvedValue({ en_cours: false, nouvelle_version: false, hors_frogtend: false, rangement: { etat: 'interrompu', apres_retrait: false, abri_octets: 1, abri_effacable: false } });
    lister.mockResolvedValue(ok([MC]));
    render(ListeServeurs);
    await attendre();
    expect(bouton('▶ Jouer')!.classList.contains('primary')).toBe(true);
    expect(bouton('▶ Finir le rangement')!.classList.contains('primary')).toBe(false);
    expect(bouton('↩ Remettre comme avant')).not.toBeNull();
  });

  it('démarrage après une interruption : l’état ne se relit pas → « ↻ Relire », jamais « ⏳ Installation… » pour toujours', async () => {
    etatMcSv.mockResolvedValue('installation');
    installationMcSv.mockRejectedValue({ sorte: 'disque', motif: 'illisible' });
    lister.mockResolvedValue(ok([MC]));
    render(ListeServeurs);
    await attendre();
    expect(bouton('⏳ Installation de Minecraft Hikari…')).toBeNull();
    expect(texte()).toContain('⚠ Frogtend n’a pas pu relire l’état de Minecraft Hikari.');
    etatMcSv.mockResolvedValue('pret');
    installationMcSv.mockResolvedValue({ en_cours: false, nouvelle_version: false });
    await fireEvent.click(bouton('↻ Relire')!);
    await attendre();
    expect(bouton('▶ Jouer')).not.toBeNull();
  });

  it('effacer quand des fichiers ne sont QUE dans la copie : on le dit, et on propose d’ouvrir la copie', async () => {
    installationMcSv.mockResolvedValue({ en_cours: false, nouvelle_version: false, rangement: { etat: 'fini', apres_retrait: true, abri_octets: 1288490188, abri_effacable: true, deplace: true, hors_garde: 2 } });
    lister.mockResolvedValue(ok([MC]));
    choisirFenetre.mockResolvedValue('ouvrir');
    render(ListeServeurs);
    await attendre();
    await fireEvent.click(bouton('🗑 Effacer la copie de sécurité (1,2 Go)')!);
    await attendre();
    const [titre, options, message, o] = choisirFenetre.mock.calls[0];
    expect(titre).toBe('🗑 Effacer la copie de sécurité ?');
    expect(message).toContain('2 fichiers ne sont que dans la copie (par exemple une autre instance de Prism).');
    expect(message).not.toContain('plus utile');
    expect(options.map((x) => x.libelle)).toEqual(['Garder la copie', '📂 Ouvrir le dossier de la copie', '🗑 Effacer']);
    expect(o).toEqual({ sansAnnuler: true });
    expect(ouvrirAbriSv).toHaveBeenCalledWith('p1', 'minecraft-hikari');
    expect(effacerAbriSv).not.toHaveBeenCalled();
  });

  it('le rappel de Java vient de la note (gardé après une relance) ; au canapé, jouer d’abord à l’ordinateur', async () => {
    installationMcSv.mockResolvedValue({ en_cours: false, nouvelle_version: false, rangement: { etat: 'fini', apres_retrait: true, abri_octets: 1, abri_effacable: false, deplace: true, hors_garde: 0 } });
    lister.mockResolvedValue(ok([MC]));
    rejoindreFenetre.mockResolvedValue(false);
    render(ListeServeurs, { canape: true });
    await attendre();
    await fireEvent.click(bouton('▶ Jouer')!);
    await attendre();
    expect(rejoindreFenetre.mock.calls[0][1].message).toContain('Fais ta première partie depuis l’ordinateur : Windows y demandera d’autoriser Java.');
    // Après une partie réussie, plus de rappel.
    cleanup();
    rejoindreFenetre.mockClear();
    installationMcSv.mockResolvedValue({ en_cours: false, nouvelle_version: false, rangement: { etat: 'fini', apres_retrait: true, abri_octets: 1, abri_effacable: true, deplace: true, hors_garde: 0 } });
    render(ListeServeurs);
    await attendre();
    await fireEvent.click(bouton('▶ Jouer')!);
    await attendre();
    expect(rejoindreFenetre.mock.calls[0][1].message).not.toContain('Java');
  });

  it('interrupteur fermé : une note d’avant le retrait n’offre que « ↩ Remettre comme avant », « ▶ Jouer » reste ouvert', async () => {
    interrupteurSv.mockResolvedValue(false);
    installationMcSv.mockResolvedValue({ en_cours: false, nouvelle_version: false, rangement: { etat: 'interrompu', apres_retrait: false, abri_octets: 1, abri_effacable: false } });
    lister.mockResolvedValue(ok([MC]));
    render(ListeServeurs);
    await attendre();
    expect(bouton('▶ Jouer')).not.toBeNull();
    expect(bouton('↩ Remettre comme avant')).not.toBeNull();
    expect(bouton('▶ Finir le rangement')).toBeNull();
  });

  it('m3 : Échap (ou B) dans la fenêtre d’accord = « Le laisser où il est », jamais « ne plus me le proposer »', async () => {
    lister.mockResolvedValue(ok([MC]));
    choisirFenetre.mockResolvedValue(null);
    render(ListeServeurs);
    await attendre();
    await fireEvent.click(bouton('📦 Ranger dans Frogtend')!);
    await attendre();
    expect(choisirFenetre).toHaveBeenCalledTimes(1);
    expect(rangerSv).not.toHaveBeenCalled();
    expect(reglerPcFn).not.toHaveBeenCalled();
    expect(bouton('📦 Ranger dans Frogtend')).not.toBeNull();
    expect(installHikari.cle).toBeNull();
  });

  it('interrupteur fermé : le réglage « ne plus proposer » n’est jamais montré', async () => {
    interrupteurSv.mockResolvedValue(false);
    etat.pc = { rangementsRefuses: [{ cle: 'minecraft-hikari', nom: 'Hikari no Sekai' }] };
    render(ReglageRangement);
    await attendre();
    expect(screen.queryByRole('switch')).toBeNull();
  });

  it('mineur de SV6 : « ⬇ Installer » avec un dossier changé depuis le oui → « accord à redemander », dit après relecture', async () => {
    etatMcSv.mockResolvedValue('absent');
    installationMcSv.mockResolvedValue({ en_cours: false, nouvelle_version: false });
    preparerMcSv.mockResolvedValue({ nom: 'Minecraft Hikari', taille: 1, taille_installee: null, taille_typique: null, dossier: 'D:\\J', sha256: 'x', libre: null, deja_recus: 0, refus: null });
    confirmerFenetre.mockResolvedValue(true);
    installerMcSv.mockResolvedValue({ issue: 'accord_a_redemander' });
    lister.mockResolvedValue(ok([MC]));
    render(ListeServeurs);
    await attendre();
    await fireEvent.click(bouton('⬇ Installer Minecraft Hikari')!);
    await attendre();
    expect(toast).toHaveBeenCalledWith('Le dossier des jeux a changé depuis ton accord : appuie de nouveau sur « ⬇ Installer Minecraft Hikari » pour voir le nouveau.', 'neutre', { jusquaFermeture: true });
  });
});
