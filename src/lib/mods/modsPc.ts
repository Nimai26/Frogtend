// 🧩 M2a (03/12) : les mods d'un jeu PC sur leur page (la même que les mods Switch, `ListeMods`), pour N'IMPORTE QUEL
// jeu PC (✅ Seb 03/12 : « Frogtend gère les mods de tous les jeux PC ») — rien ici n'est propre à un jeu. Trois
// origines, une seule liste : les mods POSÉS par Frogtend (lus sur le disque, à retirer), ceux que Firehouse PROPOSE
// (contrat 1.19 : d'un clic, ou par leur page), et les anciens mods de Vortex rangés par le lot M1 (« 🧩 Dans le jeu »
// = remis, « 📦 Rangés » = à part dans le dossier du jeu). Fonctions pures ; jamais un chemin ni un mot technique.
import { taille, type ArchiveAncienne, type EtatVortex, type FicheModPc, type ModInstalle, type ModVortex, type ReconnaissanceAnciens } from '$lib/api';
import { comptesAnciens, detailArchive, indexRanges, lienArchive, nomArchive, type LienArchive } from './anciens';
import { fichierInstallable, pageNexus, raisonSansClic, type ModJeu } from './mods';
import { detailOutil, LIBELLE_TROUVER_DES_MODS, motifOutilUtilise, nomOutilAffiche } from './modsNexus';
import { detailMod, modsEnPlace, nb, neDemarrePlus, trier } from './vortex';

/** Les boutiques dont le cœur accepte de poser des mods dans les jeux (`jeu_pour_un_mod` et `garde_mods` de
 * `commandes.rs` : Steam, lot B3 ; GOG, lot M1 ; Epic, 06/12). Une autre boutique (Amazon, Xbox…) ne s'ouvre ici que le
 * jour où le cœur l'accepte — jamais avant. */
export const BOUTIQUES_MODS: readonly string[] = ['steam', 'gog', 'epic'];

/** Un jeu de cette boutique (`null` : hors boutique) peut-il recevoir des mods de Frogtend ? */
export function boutiqueAccepteLesMods(source: string | null | undefined): boolean {
  return !source || BOUTIQUES_MODS.includes(source);
}

/** `archive` (M2b) : une ancienne archive de mod laissée par Vortex, reconnue (ou non) sur Nexus. `outil` (M3a) : un
 * outil de mods posé par Frogtend (REFramework…), d'après le contrat 1.63. */
export type SortePc = 'pose' | 'propose' | 'remis' | 'range' | 'archive' | 'outil';

/** Une ligne de la page des mods d'un jeu PC. `cle` : une empreinte courte de ce qui désigne le mod (sûre dans un
 * sélecteur et un identifiant HTML, stable d'une lecture à l'autre ; jamais montrée). */
export interface ModPcVu {
  cle: string;
  nom: string;
  description: string;
  sorte: SortePc;
  pose?: ModInstalle;
  propose?: ModJeu;
  vortex?: ModVortex;
  archive?: ArchiveAncienne;
  /** Une archive : l'ancien mod de Vortex (rangé ou remis) qui lui correspond (même nom, sinon même numéro Nexus). */
  lie?: LienArchive | null;
  /** M3a : un outil posé — le nombre de mods posés qui l'exigent (son retrait est refusé tant qu'il y en a). M3c : les
   * outils posés qui le requièrent y sont comptés aussi (`parOutils` : combien parmi eux). */
  utilisePar?: number;
  /** M3c : les noms (tels qu'on les dit) des outils posés qui le requièrent. */
  requisPar?: string[];
  /** Un mod de Nexus posé par Frogtend : sa fiche française (notée à la pose, sinon lue chez Firehouse), montrée comme
   * dans « Tous les mods ». Absente : pas (encore) de fiche — la description anglaise de Firehouse, s'il y en a une. */
  fiche?: FicheCourte | null;
}

/** Ce qu'on montre d'une fiche française : ses deux textes. */
export type FicheCourte = Pick<FicheModPc, 'description' | 'ce_que_ca_change'>;

/** Les fiches françaises lues chez Firehouse pour les mods posés sans fiche notée, par [`cleFiche`] (`null` : Firehouse
 * n'a pas de fiche pour ce mod). */
export type FichesLues = ReadonlyMap<string, FicheCourte | null>;

/** Le plafond de chaque texte d'une fiche (en caractères) : le même que celui du cœur (`PLAFOND_FICHE_COURTE`). */
export const PLAFOND_FICHE = 1500;

/** Un texte de fiche rendu sûr : la même règle que `texte_de_fiche` du cœur — balises retirées (un `<` suivi d'une
 * lettre, de `/` ou de `!`, jusqu'au `>` ; « FPS < 30 » reste), caractères de contrôle remplacés, espaces resserrés
 * DANS chaque ligne (une seule ligne vide de suite), coupé à `plafond` caractères (« … ») ; vide → `null`. */
export function texteDeFiche(t: string | null | undefined, plafond = PLAFOND_FICHE): string | null {
  if (!t) return null;
  let sans = '';
  let dansBalise = false;
  const cs = [...t];
  for (let i = 0; i < cs.length; i++) {
    const c = cs[i];
    if (dansBalise) {
      if (c === '>') {
        dansBalise = false;
        sans += ' ';
      }
      continue;
    }
    if (c === '<' && /^[A-Za-z/!]$/.test(cs[i + 1] ?? '')) dansBalise = true;
    else if (c === '\n') sans += '\n';
    else if (/[\u0000-\u001f\u007f-\u009f]/.test(c)) sans += ' ';
    else sans += c;
  }
  const lignes: string[] = [];
  for (const l of sans.split('\n')) {
    const net = l.split(/\s+/).filter(Boolean).join(' ');
    if (net || (lignes.length && lignes[lignes.length - 1])) lignes.push(net);
  }
  while (lignes.length && !lignes[lignes.length - 1]) lignes.pop();
  const net = lignes.join('\n');
  if (!net) return null;
  const n = [...net];
  return n.length <= plafond ? net : `${n.slice(0, Math.max(0, plafond - 1)).join('').trimEnd()}…`;
}

/** Une fiche reçue de Firehouse, réduite à ce qu'on montre (le même traitement que la fiche notée à la pose) ; `null` :
 * rien à montrer (fiche pas encore écrite). */
export function ficheCourte(f: FicheModPc | null | undefined): FicheCourte | null {
  if (!f || (f.etat && f.etat !== 'pret')) return null;
  const c = { description: texteDeFiche(f.description), ce_que_ca_change: texteDeFiche(f.ce_que_ca_change) };
  return c.description || c.ce_que_ca_change ? c : null;
}

/** La fiche notée au manifeste, si elle peut être montrée d'office à n'importe quel profil (public `tous`) ; sinon
 * `null` (elle est alors relue chez Firehouse pour le profil ouvert). */
export function ficheNotee(m: ModInstalle): FicheCourte | null {
  return m.fiche_fr && m.fiche_fr.public === 'tous' ? m.fiche_fr : null;
}

/** La clé d'une fiche de mod de Nexus : son jeu de Nexus et son numéro. */
export function cleFiche(domaine: string, modId: number): string {
  return `${domaine}/${modId}`;
}

/** Le mod de Nexus d'un mod posé (son jeu de Nexus, son numéro), `null` s'il ne vient pas de Nexus. Un mod posé par un
 * lien de Nexus (« Mod Manager Download ») ne les note que dans son dépôt, `nexus/<jeu>/<numéro>`. */
export function modNexusDuPose(m: ModInstalle): { domaine: string; modId: number } | null {
  if (m.outil) return null;
  if (m.domaine && typeof m.mod_id === 'number') return { domaine: m.domaine, modId: m.mod_id };
  const d = /^nexus\/([a-z0-9]{1,60})\/(\d{1,12})$/.exec(m.depot ?? '');
  return d ? { domaine: d[1], modId: Number(d[2]) } : null;
}

/** Les mods de Nexus posés sans fiche française notée pour tous (posés avant la 0.253.0, ou fiche réservée) : à lire
 * chez Firehouse pour le profil ouvert, une fois chacun. */
export function fichesAManquer(poses: ModInstalle[]): { domaine: string; modId: number }[] {
  const vus = new Set<string>();
  const l: { domaine: string; modId: number }[] = [];
  for (const m of poses) {
    if (ficheNotee(m)) continue;
    const n = modNexusDuPose(m);
    if (!n || vus.has(cleFiche(n.domaine, n.modId))) continue;
    vus.add(cleFiche(n.domaine, n.modId));
    l.push(n);
  }
  return l;
}

/** La fiche française d'un mod posé : celle notée à la pose, sinon celle lue chez Firehouse (`null` : aucune). */
export function ficheDuPose(m: ModInstalle, fiches: FichesLues | null): ModPcVu['fiche'] {
  const notee = ficheNotee(m);
  if (notee) return notee;
  const n = modNexusDuPose(m);
  return (n && fiches?.get(cleFiche(n.domaine, n.modId))) || null;
}

/** M3b : un outil installé pour tout le PC (Fluffy Mod Manager), pas dans le dossier du jeu. */
export function outilDuPc(m: ModInstalle): boolean {
  return m.outil?.portee === 'pc';
}

/** M3a : les mods posés par Frogtend, sans les OUTILS (comptés à part). */
export function modsSeulement(poses: ModInstalle[]): ModInstalle[] {
  return poses.filter((m) => !m.outil);
}

/** M3a : le nombre de mods posés (manifestes de mods, pas d'outils) qui exigent l'outil `cle` — la même règle que le
 * cœur, qui refuse le retrait d'un outil exigé. */
export function modsQuiExigent(poses: ModInstalle[], cle: string): number {
  return poses.filter((m) => !m.outil && (m.outils_requis ?? []).includes(cle)).length;
}

/** M3c (contrat 1.63 lot 3b) : le nombre d'AUTRES outils posés qui requièrent l'outil `cle` (un paquet d'effets requiert
 * les effets standards) — la même règle que le cœur, qui refuse alors son retrait. */
export function outilsQuiExigent(poses: ModInstalle[], cle: string): number {
  return poses.filter((m) => m.outil && m.outil.cle !== cle && (m.outil.requiert ?? []).includes(cle)).length;
}

/** M3c : les noms (tels qu'on les dit) des autres outils posés qui requièrent l'outil `cle`, un par outil. */
export function nomsDesRequerants(poses: ModInstalle[], cle: string): string[] {
  return poses.filter((m) => m.outil && m.outil.cle !== cle && (m.outil.requiert ?? []).includes(cle)).map((m) => nomOutilAffiche(m.outil!.cle, m.mod_nom));
}

/** M3a : un outil posé que plus aucun mod n'exige (proposé au retrait après celui du dernier mod, jamais retiré seul).
 * M3c : ni aucun autre outil posé (il sera proposé une fois ceux-là retirés). */
export function outilsLibres(poses: ModInstalle[], cles: string[]): ModInstalle[] {
  return poses.filter((m) => m.outil && m.etat === 'installe' && cles.includes(m.outil.cle) && modsQuiExigent(poses, m.outil.cle) === 0 && outilsQuiExigent(poses, m.outil.cle) === 0);
}

/** Une empreinte courte et stable (FNV-1a sur 32 bits, deux fois) : la clé d'origine d'un mod peut contenir des
 * espaces, des guillemets ou des accents. */
export function empreinte(t: string): string {
  let a = 0x811c9dc5;
  let b = 0x01000193 ^ t.length;
  for (let i = 0; i < t.length; i++) {
    const c = t.charCodeAt(i);
    a = Math.imul(a ^ c, 0x01000193) >>> 0;
    b = Math.imul(b ^ c, 0x5bd1e995) >>> 0;
  }
  return a.toString(16).padStart(8, '0') + b.toString(16).padStart(8, '0');
}

/** La liste de la page, dans l'ordre de l'écran : posés par Frogtend, remis dans le jeu, proposés par Firehouse (sauf
 * ceux déjà posés), rangés à part. La clé d'une ligne ne dépend PAS de son état : un mod proposé puis posé (son nom),
 * un ancien mod de Vortex remis puis rangé (sa source) garde la même — sa ligne reste affichée, gardée, et le focus y
 * revient. Un mod proposé deux fois sous le même nom : une seule ligne ; deux autres lignes qui se croiseraient
 * prennent une clé à part (jamais une ligne perdue). Les anciennes archives (M2b) viennent en dernier. */
export function modsPcVus(poses: ModInstalle[], proposes: ModJeu[] | null, vortex: EtatVortex | null, anciens: ReconnaissanceAnciens | null = null, fiches: FichesLues | null = null): ModPcVu[] {
  const vues = new Set<string>();
  /** La clé voulue, ou l'autre si elle est déjà prise (`null` : la ligne est en double, laissée de côté). */
  const cle = (voulue: string, autre: string | null) => {
    const c = !vues.has(voulue) ? voulue : autre !== null && !vues.has(autre) ? autre : null;
    if (c) vues.add(c);
    return c;
  };
  // Les anciens mods de Vortex indexés UNE fois (287 archives × 284 mods chez Seb : jamais une lecture par paire).
  const index = anciens?.archives.length ? indexRanges([...(vortex?.retires ?? []), ...(vortex?.remis ?? [])]) : null;
  const decrits = new Map((proposes ?? []).map((m) => [m.nom, m.description?.trim() ?? '']));
  const l: (ModPcVu | null)[] = [
    ...poses.map((m) => {
      // M3a : un outil posé a sa clé à part (jamais confondu avec un mod du même nom).
      if (m.outil) {
        const c = cle(`ou-${empreinte(m.outil.cle)}`, `ou-${empreinte(`cle:${m.cle}`)}`);
        // M3b : un outil installé pour tout le PC (Fluffy) : les mods qui lui sont confiés dans TOUS les jeux (dit par le
        // cœur), pas seulement ceux de ce jeu.
        // M3c : les outils posés qui le requièrent comptent aussi (son retrait est refusé tant qu'il y en a), nommés ; un
        // paquet d'effets est dit en français.
        const requisPar = outilDuPc(m) ? [] : nomsDesRequerants(poses, m.outil.cle);
        const utilisePar = outilDuPc(m) ? (m.utilise_par_pc ?? 0) : modsQuiExigent(poses, m.outil.cle) + requisPar.length;
        return c ? { cle: c, nom: nomOutilAffiche(m.outil.cle, m.mod_nom), description: '', sorte: 'outil' as const, pose: m, utilisePar, requisPar } : null;
      }
      const c = cle(`fr-${empreinte(m.mod_nom)}`, `fr-${empreinte(`cle:${m.cle}`)}`);
      // La fiche française du mod (comme dans « Tous les mods ») ; sans fiche seulement, la description anglaise du mod
      // proposé (jamais l'anglais quand une fiche existe).
      const fiche = ficheDuPose(m, fiches);
      const description = fiche ? fiche.description?.trim() || fiche.ce_que_ca_change?.trim() || '' : (decrits.get(m.mod_nom) ?? '');
      return c ? { cle: c, nom: m.mod_nom, description, sorte: 'pose' as const, pose: m, fiche } : null;
    }),
    ...trier(vortex?.remis ?? []).map((m) => {
      const c = cle(`vx-${empreinte(m.source)}`, `vx-${empreinte(`remis:${m.source}`)}`);
      return c ? { cle: c, nom: m.nom, description: '', sorte: 'remis' as const, vortex: m } : null;
    }),
    ...(proposes ?? [])
      .filter((m) => !poses.some((p) => p.mod_nom === m.nom))
      .map((m) => {
        const c = cle(`fr-${empreinte(m.nom)}`, null);
        return c ? { cle: c, nom: m.nom, description: m.description?.trim() ?? '', sorte: 'propose' as const, propose: m } : null;
      }),
    ...trier(vortex?.retires ?? []).map((m) => {
      const c = cle(`vx-${empreinte(m.source)}`, `vx-${empreinte(`range:${m.source}`)}`);
      return c ? { cle: c, nom: m.nom, description: '', sorte: 'range' as const, vortex: m } : null;
    }),
    ...(anciens?.archives ?? []).map((a) => {
      const c = cle(`ar-${empreinte(a.nom)}`, null);
      const lie = index ? lienArchive(a, index) : null;
      return c ? { cle: c, nom: nomArchive(a), description: '', sorte: 'archive' as const, archive: a, lie } : null;
    }),
  ];
  return l.filter((m): m is ModPcVu => m !== null);
}

/** Un mod posé par Frogtend dont il faut s'occuper (installation interrompue, ou jeu mis à jour par sa boutique). */
export function poseARegarder(m: ModInstalle): boolean {
  return m.etat !== 'installe' || !!m.steam_mis_a_jour;
}

/** MS2 (13/12) : la barre d'onglets du haut de la page des mods d'un jeu PC (relevé r, Seb : le sélecteur d'avant « ne se
 * remarque pas »). Les clés internes restent celles du sélecteur d'avant (`data-mode`). */
export const ONGLETS_PAGE_PC = [
  { cle: 'mes', libelle: '🧩 Installés' },
  { cle: 'tous', libelle: LIBELLE_TROUVER_DES_MODS },
  { cle: 'packs', libelle: '📦 Packs' },
];

/** Les onglets de « 🧩 Installés » (MS2, décision de Seb 13/12 : seulement ce qui est dans le jeu — les mods proposés par
 * Firehouse sont dans « 📚 Trouver des mods ») ; les anciens mods rangés et les anciens téléchargements n'y ont des
 * lignes que lorsque la section « 🕰 Anciens mods » est dépliée. */
export const ONGLETS_PC = [
  { cle: 'tout', libelle: 'Tout' },
  { cle: 'poses', libelle: '✅ Posés par Frogtend' },
  { cle: 'outils', libelle: '🧰 Outils' },
  { cle: 'dans_le_jeu', libelle: '🧩 Anciens mods remis' },
  { cle: 'ranges', libelle: '📦 Anciens mods rangés' },
  { cle: 'archives', libelle: '🗂 Anciens téléchargements' },
];

const SORTE_DE_L_ONGLET: Record<string, SortePc> = { poses: 'pose', outils: 'outil', dans_le_jeu: 'remis', ranges: 'range', archives: 'archive' };

export function dansOngletPc(m: ModPcVu, o: string): boolean {
  return o === 'tout' || SORTE_DE_L_ONGLET[o] === m.sorte;
}

export const FILTRES_PC = [
  { cle: 'a_regarder', libelle: '⚠ À regarder' },
  { cle: 'non_reconnus', libelle: '❔ Non reconnus sur Nexus' },
];

export function repondAuFiltrePc(m: ModPcVu, f: string): boolean {
  if (f === 'a_regarder') return !!m.pose && poseARegarder(m.pose);
  if (f === 'non_reconnus') return !!m.archive && m.archive.etat !== 'reconnu';
  return false;
}

/** MS2 : une ligne du passé (un ancien mod de Vortex rangé à part, une ancienne archive) : dans la section repliée
 * « 🕰 Anciens mods », jamais effacée. */
export function estDuPasse(m: ModPcVu): boolean {
  return m.sorte === 'range' || m.sorte === 'archive';
}

/** MS2 : les lignes de « 🧩 Installés » — ce qui est DANS le jeu (posés, outils, anciens mods remis), puis, seulement
 * section dépliée, le passé (rangés, anciennes archives). Jamais un mod proposé (il est dans « Trouver des mods »).
 * `gardees` : les lignes sur lesquelles la personne vient d'agir restent, même devenues « du passé » section repliée
 * (un mod remis puis rangé ne disparaît jamais sous le doigt). */
export function lignesInstalles(l: ModPcVu[], passeDeplie: boolean, gardees: readonly string[] = []): ModPcVu[] {
  return l.filter((m) => m.sorte !== 'propose' && (passeDeplie || !estDuPasse(m) || gardees.includes(m.cle)));
}

/** MS2 : les mods proposés par Firehouse (contrat 1.19) pas encore posés, montrés dans « 📚 Trouver des mods » : d'un
 * clic, ou refusés (le motif dit) — ZR1-c : plus ceux qui n'ont qu'une page. Les liens « Sur Nexus Mods » (« Mod Manager Download ») n'y sont PAS
 * montrés (relevé q, Seb 13/12 : la vieille façon, le contraire du simple) — filtrés ici, à l'affichage seulement : la
 * liste reçue (`proposes`, `null` hors ligne) et la voie d'installation restent telles quelles. */
export function lignesATrouver(l: ModPcVu[]): ModPcVu[] {
  return l.filter((m) => m.sorte === 'propose' && montreATrouver(m));
}

/** ZR1-c (Seb, 14/12 et 18/12 : « tout s'installe depuis Frogtend ») : une ligne proposée ne se montre que si Frogtend la
 * pose d'un clic, ou si Firehouse dit en français pourquoi elle est refusée. Plus jamais un « réglage à faire » en
 * anglais avec « 🔗 Voir la page » (Bypass REDlauncher, -nomovies…) : ces réglages reviendront traduits et faits par
 * Frogtend (besoin 91). Le lien PCGamingWiki du pied de page reste, pour qui veut lire. */
function montreATrouver(m: ModPcVu): boolean {
  const c = commandePc(m);
  return c === 'installer' || (c === null && !!m.propose?.refus);
}

/** MS2 : ce que la page doit savoir pour choisir son onglet d'ouverture. */
export interface EtatOuverture {
  /** Frogtend sait poser des mods dans ce jeu. */
  possibles: boolean;
  /** Le bloc du lot M1 est en tête (Vortex encore là, retrait interrompu, refus) : une urgence. */
  urgence: boolean;
  /** Les mods posés n'ont pas pu être lus (le motif du cœur), sinon `null`. */
  erreurPoses: string | null;
  /** Les mods proposés par Firehouse (`null` : Firehouse n'a pas répondu). */
  proposes: unknown[] | null;
  /** Les mods ET outils posés par Frogtend (une installation interrompue compte). */
  poses: number;
  /** Les anciens mods de Vortex remis dans le jeu. */
  remis: number;
}

/** MS2 (décision de Seb, 13/12) : l'onglet d'ouverture de la page des mods d'un jeu PC. « 📚 Trouver des mods » (⭐
 * Recommandés) quand rien n'est dans le jeu ; « 🧩 Installés » sinon, et d'office quand il y a quelque chose à dire ou
 * à faire là : jeu où Frogtend ne pose pas de mods, urgence de Vortex, mods posés illisibles, Firehouse injoignable. */
export function ouvertureModsPc(e: EtatOuverture): 'mes' | 'tous' {
  if (!e.possibles || e.urgence || e.erreurPoses || e.proposes === null) return 'mes';
  return e.poses === 0 && e.remis === 0 ? 'tous' : 'mes';
}

/** MS2 : le résumé de « 🧩 Installés » : ce qui est DANS le jeu (le passé est dit sur la section repliée). « 2 mods
 * posés par Frogtend · 1 ancien mod remis dans le jeu ». */
export function resumeDansLeJeu(poses: number, vortex: EtatVortex | null): string {
  const p = poses ? `${nb(poses)} ${poses > 1 ? 'mods posés' : 'mod posé'} par Frogtend` : 'Aucun mod posé par Frogtend';
  const d = vortex?.remis?.length ?? 0;
  return d ? `${p} · ${nb(d)} ${d > 1 ? 'anciens mods remis' : 'ancien mod remis'} dans le jeu` : p;
}

/** MS2 : le libellé du bouton de la section repliée du passé, avec ses nombres : « 🕰 Anciens mods (Vortex, anciens
 * téléchargements) : 283 rangés · 245 anciens téléchargements ». */
export function libellePasse(vortex: EtatVortex | null, anciens: ReconnaissanceAnciens | null): string {
  const r = vortex?.retires.length ?? 0;
  const a = comptesAnciens(anciens).total;
  const morceaux: string[] = [];
  if (r) morceaux.push(`${nb(r)} ${r > 1 ? 'rangés' : 'rangé'}`);
  if (a) morceaux.push(`${nb(a)} ${a > 1 ? 'anciens téléchargements' : 'ancien téléchargement'}`);
  // Rien de rangé, aucune archive lue : une invitation qu'un novice comprend (revue interface).
  if (!morceaux.length) return '🗂 Retrouver des mods téléchargés autrefois';
  return `🕰 Anciens mods (Vortex, anciens téléchargements) : ${morceaux.join(' · ')}`;
}

/** Le texte où l'on cherche : le nom et ce que le mod fait. */
export function indexRecherchePc(l: ModPcVu[]): { libelle: string; cle: string }[] {
  return l.map((m) => ({ libelle: `${m.nom} ${m.description}`, cle: m.cle }));
}

/** Pourquoi la liste affichée est vide (jamais un écran muet). `injoignable` : Firehouse n'a pas répondu (rien ne
 * peut être ajouté). */
export function pourquoiVidePc(o: string, f: string | null, recherche: string, total: number, injoignable = false, peutTrouver = true): string {
  // MS2 : « Installés » vide renvoie vers « 📚 Trouver des mods » (seulement quand cet onglet existe : jeu modifiable).
  if (!total)
    return injoignable
      ? '📴 Firehouse ne répond pas : tu peux retirer un mod, pas en ajouter (aucun n’est posé dans ce jeu).'
      : peutTrouver
        ? 'Aucun mod dans ce jeu pour l’instant : « 📚 Trouver des mods » en propose.'
        : 'Aucun mod dans ce jeu pour l’instant.';
  const ou = o === 'tout' ? '' : ` dans « ${ONGLETS_PC.find((x) => x.cle === o)?.libelle ?? o} »`;
  if (recherche.trim()) return `Aucun mod ne correspond à « ${recherche.trim()} »${ou}${f ? ' avec ce filtre' : ''} : essaie un autre mot.`;
  if (f) return `Aucun mod « ${FILTRES_PC.find((x) => x.cle === f)?.libelle ?? f} »${ou} : enlève le filtre pour tout voir.`;
  return `Aucun mod${ou}.`;
}

export type CommandePc = 'retirer' | 'reparer' | 'installer' | 'nexus' | 'page' | 'ranger' | 'remettre' | null;

/** UNE commande par ligne. */
export function commandePc(m: ModPcVu): CommandePc {
  if (m.pose) return m.pose.etat === 'installe' ? 'retirer' : 'reparer';
  if (m.sorte === 'remis') return 'ranger';
  if (m.sorte === 'range') return 'remettre';
  if (m.propose) {
    if (fichierInstallable(m.propose)) return 'installer';
    if (m.propose.refus) return null;
    if (pageNexus(m.propose.url) ?? pageNexus(m.propose.page)) return 'nexus';
    return m.propose.page || m.propose.url || m.propose.consignes_url ? 'page' : null;
  }
  return null;
}

/** Le texte du bouton de la ligne (le nom du mod est dit par `aria-label`). */
export function libelleCommandePc(m: ModPcVu): string {
  const c = commandePc(m);
  if (c === 'retirer') return '🗑 Retirer';
  if (c === 'reparer') return '↩ Remettre le jeu comme avant';
  if (c === 'installer') return `⬇ Installer (${taille(fichierInstallable(m.propose!)!.taille)})`;
  if (c === 'nexus') return '🌐 Sur Nexus Mods';
  if (c === 'page') return '🔗 Voir la page';
  if (c === 'ranger') return '🧹 Ranger';
  if (c === 'remettre') return '↩ Remettre';
  return '';
}

/** Ce que dit la ligne sous le nom (l'état, en mots simples). */
export function detailPc(m: ModPcVu): string {
  if (m.pose) {
    if (m.pose.etat !== 'installe') return '⚠ Installation interrompue : le bouton remet le jeu comme avant.';
    // M3a : un outil (« utilisé par N mods », et pourquoi il ne se retire pas encore) ; un mod qui attend un geste.
    if (m.sorte === 'outil') {
      const n = m.utilisePar ?? 0;
      // M3b : un outil pour tout le PC : les mods qui lui sont confiés, tous jeux confondus.
      if (outilDuPc(m.pose)) {
        return n > 0
          ? `🧰 Outil pour tout le PC · ${n} mod${n > 1 ? 's lui sont confiés' : ' lui est confié'} (tous jeux) : il ne se retire qu’après ${n > 1 ? 'eux' : 'lui'}.`
          : '🧰 Outil pour tout le PC · plus aucun mod ne lui est confié';
      }
      // M3c : les mods d'un côté, les outils qui le requièrent (nommés) de l'autre.
      const outils = m.requisPar ?? [];
      const mods = n - outils.length;
      if (mods <= 0 && outils.length) return `🧰 Outil · ${motifOutilUtilise(0, outils)}`;
      return mods > 0 ? `${detailOutil(mods)} — ${motifOutilUtilise(mods, outils)}` : detailOutil(mods);
    }
    // M3b : un mod confié à Fluffy (son archive déposée chez lui) : à activer dans Fluffy.
    if (m.pose.archive_deposee) {
      // L'indice de `installed.ini` (jamais une preuve) ; et toujours le rappel avant une mise à jour du jeu (D4c).
      const rappel = ' · Avant une mise à jour du jeu : désactive ses mods dans Fluffy';
      if (m.pose.indice_actif) return `✅ Confié à Fluffy, activé dans Fluffy (indice)${rappel}`;
      const g = m.pose.a_activer?.length ? m.pose.a_activer.join(' ; ') : 'active-le dans Fluffy Mod Manager';
      return `✋ Confié à Fluffy, à activer : ${g}${rappel}`;
    }
    if (m.pose.a_activer?.length) return `✋ Posé, à activer : ${m.pose.a_activer.join(' ; ')}`;
    if (m.pose.steam_mis_a_jour) return '⚠ Le jeu a été mis à jour par sa boutique depuis : le mod a pu être défait. Retire-le, puis réinstalle-le.';
    return '✅ Posé par Frogtend';
  }
  if (m.sorte === 'remis') return `🧩 Ancien mod de Vortex, remis dans le jeu (${detailMod(m.vortex!)})`;
  if (m.sorte === 'range') return `📦 Ancien mod de Vortex, rangé à part dans le dossier du jeu (${detailMod(m.vortex!)})`;
  if (m.sorte === 'archive') return detailArchive(m.archive!, m.lie ?? null);
  if (m.propose) {
    const f = fichierInstallable(m.propose);
    if (f) return `S’installe d’un clic (${taille(f.taille)})`;
    if (commandePc(m) === 'nexus') return 'Sur Nexus Mods : s’installe après « Mod Manager Download » sur sa page.';
    return raisonSansClic(m.propose);
  }
  return '';
}

/** Le résumé (la bande de droite, la page) : « 2 mods posés par Frogtend · 283 anciens mods rangés · 245 anciens
 * téléchargements, 230 reconnus sur Nexus ». */
export function resumeModsPc(poses: number, vortex: EtatVortex | null, anciens: ReconnaissanceAnciens | null = null): string {
  const p = poses ? `${nb(poses)} ${poses > 1 ? 'mods posés' : 'mod posé'} par Frogtend` : 'Aucun mod posé par Frogtend';
  const r = vortex?.retires.length ?? 0;
  const d = vortex?.remis?.length ?? 0;
  const morceaux = [p];
  if (d) morceaux.push(`${nb(d)} ${d > 1 ? 'anciens mods remis' : 'ancien mod remis'} dans le jeu`);
  if (r) morceaux.push(`${nb(r)} ${r > 1 ? 'anciens mods rangés' : 'ancien mod rangé'}`);
  const a = comptesAnciens(anciens);
  if (a.total) morceaux.push(`${nb(a.total)} ${a.total > 1 ? 'anciens téléchargements' : 'ancien téléchargement'}, ${nb(a.reconnu)} reconnu${a.reconnu > 1 ? 's' : ''} sur Nexus`);
  return morceaux.join(' · ');
}

/** Ce qui ne peut pas attendre la page (dit dans le résumé) : Vortex encore là, ou un retrait interrompu. */
export function urgenceVortex(e: EtatVortex | null | undefined): string | null {
  if (!e) return null;
  if (e.retrait?.en_cours) return '⚠ Le retrait des mods de Vortex a été interrompu.';
  if (e.present && e.mods.length) {
    // L'alerte de l'ancien en-tête du bloc (lot M1) : elle reste visible sur la fiche.
    const demarre = modsEnPlace(e) && neDemarrePlus(e.diagnostic) ? ' · ⚠ le jeu ne démarre plus' : '';
    return `⚠ ${nb(e.mods.length)} ${e.mods.length > 1 ? 'mods posés par Vortex sont' : 'mod posé par Vortex est'} encore dans le jeu${demarre}.`;
  }
  if (e.present) return '⚠ Des mods posés par Vortex sont encore dans le jeu.';
  if (e.refus) return `⚠ ${e.refus}`;
  return null;
}

/** La page des mods montre en tête le bloc du lot M1 (retrait de Vortex, reprise, diagnostic, refus) : Vortex encore
 * là, un retrait interrompu, ou un refus à dire. */
export function blocVortexEnTete(e: EtatVortex | null | undefined): boolean {
  return !!e && (e.present || !!e.retrait?.en_cours || !!e.refus);
}

/** Pourquoi « Remettre » et « Ranger » sont grisés pendant un retrait interrompu. */
export const MOTIF_RETRAIT_INTERROMPU = '⏳ Le retrait des mods de Vortex a été interrompu : reprends-le, ou remets tout comme avant (en haut de la page), avant de remettre ou de ranger un mod.';

/** Un lien de Nexus (M2a) : la boutique du jeu visé, `null` hors boutique (un cœur plus ancien ne disait que `steam`).
 * Tout jeu de boutique : à la racine seulement (la boutique lance le jeu), risque d'un jeu en ligne demandé avant. */
export function boutiqueDuLien(i: { steam: boolean; boutique?: string | null }): string | null {
  return i.boutique ?? (i.steam ? 'steam' : null);
}

/** MS3a (w) : ce que Frogtend garde de côté des FICHIERS du jeu (toujours dit), selon la boutique (`null` : hors
 * boutique). */
export function ligneGardeFichiers(boutique: string | null): string {
  if (boutique === 'steam') return 'Les fichiers du jeu que le mod remplace sont gardés de côté dans les données de Frogtend. Après une mise à jour de Steam, le mod peut être à refaire.';
  if (boutique) return 'Les fichiers du jeu que le mod remplace sont gardés de côté dans les données de Frogtend. Après une mise à jour du jeu par sa boutique, le mod peut être à refaire.';
  return 'Tout fichier du jeu remplacé est gardé de côté.';
}

/** MS3a (w, besoin 88) : ce qui est DIT des parties, selon ce que le mod y touche — `true` : le motif servi par Firehouse,
 * puis l'abri dit au CONDITIONNEL (il n'est fait que si Frogtend connaît leurs emplacements) ; `false` : rien (un preset
 * ReShade, des textures) ; `null` : on ne sait pas, la phrase prudente d'avant. L'abri, lui, est TOUJOURS tenté avant la
 * pose (sauvegardes sacrées) : seul ce qui est dit change. */
export function ligneParties(boutique: string | null, parties: boolean | null = null, motif: string | null = null): string {
  if (parties === false) return '';
  const abri =
    boutique === 'steam'
      ? 'Les parties que Steam garde pour son nuage sont mises à l’abri.'
      : boutique
        ? 'Tes parties sont mises à l’abri quand Frogtend sait où elles sont.'
        : 'Tes parties sont mises à l’abri quand Frogtend sait où elles sont (jeu installé par Frogtend).';
  if (parties === true) return `${motif?.trim() || 'Ce mod entre dans tes parties.'} ${abri}`;
  return abri;
}

/** Ce que Frogtend garde de côté et met à l'abri, dit avant le oui, selon la boutique du jeu (`null` : hors boutique) :
 * la garde des fichiers, puis les parties (MS3a : seuls les mods SEULS passent `parties` ; un pack, les liens et les mods
 * du jeu gardent la phrase prudente). */
export function ligneGardeDeCote(boutique: string | null, parties: boolean | null = null, motif: string | null = null): string {
  return [ligneGardeFichiers(boutique), ligneParties(boutique, parties, motif)].filter(Boolean).join(' ');
}
