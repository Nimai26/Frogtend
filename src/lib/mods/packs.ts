// 📦 M4a (04/12) : les PACKS de mods d'un jeu PC (contrat 1.64), partie pure — les lignes de l'onglet « 📦 Packs », ce
// que dit l'accord UNIQUE d'un pack (chiffré : prêts, à préparer, à choisir une fois, déjà là, sautés avec leur motif,
// outils, avertissements réunis, gestes à la main, version, totaux), l'ordre de pose (un prérequis qui est aussi un
// élément du pack passe avant celui qui le demande : l'élément du pack fait foi), le second accord (seulement un conflit
// NOUVEAU après la préparation), et le bilan de fin. Seb (04/12) : « je dis je veux ce pack et hop, c'est prêt » — et ne
// dire oui que quand ça coûte. Rien ici n'est propre à un jeu.
import { adresseVignetteMod, taille, type ElementPlanPackPc, type PackModsPc, type PacksModsPc, type PlanPackPc, type PresetAuChoixPc } from '$lib/api';
import { nomBoutique } from '$lib/boutiques/jeu-boutique';
import type { ChoixListe } from '$lib/contenus/sourceMods';
import type { OptionChoix } from '$lib/dialogues/fenetres.svelte';
import {
  avertissementEnAlerte,
  citer,
  dureeDite,
  estPaquetEffets,
  ideeAvertissement,
  LIGNE_GARDE_FLUFFY,
  LIGNE_PRESET,
  ligneAntiTriche,
  ligneLanceur,
  lignesOutils,
  nomOutilAffiche,
  nomPrerequis,
  phraseAvertissement,
  REPLI_ELEMENT_PACK,
  REPLI_INCONNU,
  tailleDite,
  texteGestes,
  type AccordCourt,
  type ElementAccord,
  type GardeDite,
} from './modsNexus';

/** Les onglets de la liste des packs (LB / RB au canapé). */
export const ONGLETS_PACKS: ChoixListe[] = [
  { cle: 'tout', libelle: 'Tous' },
  { cle: 'firehouse', libelle: '⭐ Conseillés' },
  { cle: 'miens', libelle: '📦 Mes packs' },
  { cle: 'famille', libelle: '👪 Famille' },
];

/** D'où vient un pack, pour la personne : ⭐ Firehouse, à moi, ou à quelqu'un de la famille. */
export type OriginePack = 'firehouse' | 'miens' | 'famille';

/** Une ligne de la liste des packs. `cle` : sûre dans un sélecteur et un identifiant HTML. */
export interface PackLigne {
  cle: string;
  nom: string;
  description: string;
  pack: PackModsPc;
  origine: OriginePack;
}

export function originePack(p: PackModsPc): OriginePack {
  if (p.auteur.sorte === 'firehouse') return 'firehouse';
  return p.a_moi ? 'miens' : 'famille';
}

/** Qui a fait ce pack, dit simplement (« ⭐ Conseillé par Firehouse », « 📦 À toi », « 👪 Par Sebastien »). */
export function auteurDit(p: PackModsPc): string {
  if (p.auteur.sorte === 'firehouse') return '⭐ Conseillé par Firehouse';
  if (p.a_moi) return p.partage === 'famille' ? '📦 À toi, partagé avec la famille' : '📦 À toi (privé)';
  const n = p.auteur.nom_affiche?.trim() || p.auteur.username?.trim();
  return n ? `👪 Par ${n}` : '👪 Partagé par la famille';
}

/** « 5 éléments · composé pour 2.50 ». */
export function detailPack(p: PackModsPc): string {
  const n = p.nb_elements;
  const l = [`${n} élément${n > 1 ? 's' : ''}`];
  const v = p.version_jeu?.affichee ?? p.version_jeu?.exe;
  if (v) l.push(`composé pour la version ${v}`);
  return l.join(' · ');
}

/** Un texte réduit à ses lettres et chiffres, en minuscules (« ⭐ Conseillé par Firehouse » → « conseillé par firehouse »). */
const reduit = (t: string) => t.toLocaleLowerCase('fr-FR').replace(/[^\p{L}\p{N}]+/gu, ' ').trim();

/** MS1 (n, Seb 13/12) : la ligne d'un pack, dite UNE fois par carte et une fois dans le détail : qui l'a fait, combien
 * d'éléments, pour quelle version. Qui l'a fait n'est pas redit quand le nom du pack le dit déjà (le pack de Firehouse
 * s'appelle « ⭐ Conseillé par Firehouse ») : « 17 éléments · composé pour la version 1.6 ». */
export function lignePack(p: PackModsPc): string {
  const auteur = auteurDit(p);
  const dejaDit = reduit(auteur) !== '' && reduit(p.nom).includes(reduit(auteur));
  return dejaDit ? detailPack(p) : `${auteur} · ${detailPack(p)}`;
}

/** Les lignes : ⭐ Firehouse d'abord, puis les miens, puis ceux de la famille (l'ordre de Firehouse dans chaque groupe).
 * MS1 (n) : pas de description repliée (la sous-ligne `lignePack` la dit déjà : jamais deux fois sur la carte). */
export function lignesPacks(packs: PackModsPc[]): PackLigne[] {
  const rang: Record<OriginePack, number> = { firehouse: 0, miens: 1, famille: 2 };
  return packs
    .map((p, i) => ({ p, i, o: originePack(p) }))
    .sort((a, b) => rang[a.o] - rang[b.o] || a.i - b.i)
    .map(({ p, o }) => ({ cle: `pack-${p.id.replace(/[^A-Za-z0-9_-]/g, '_')}`, nom: p.nom, description: '', pack: p, origine: o }));
}

export function dansOngletPack(l: PackLigne, onglet: string): boolean {
  return onglet === 'tout' || l.origine === onglet;
}

/** La recherche dans les packs : le nom, qui l'a fait (toujours, même quand la carte ne le redit pas) et le détail. */
export function indexRecherchePacks(l: PackLigne[]): { libelle: string; cle: string }[] {
  return l.map((x) => ({ libelle: `${x.nom} ${auteurDit(x.pack)} ${detailPack(x.pack)}`, cle: x.cle }));
}

/** Pourquoi la liste des packs est vide (jamais un écran muet). */
export function pourquoiVidePacks(onglet: string, recherche: string, total: number): string {
  if (recherche.trim() && total) return 'Aucun pack ne répond à cette recherche.';
  if (onglet === 'firehouse') return 'Firehouse ne conseille pas encore de pack pour ce jeu (il en fait un quand il a des mods recommandés).';
  if (onglet === 'miens') return 'Tu n’as pas encore de pack : dans « 🧩 Installés », « 💾 Garder ma sélection comme pack » en fait un de tes mods posés.';
  if (onglet === 'famille') return 'Personne de la famille n’a encore partagé de pack pour ce jeu.';
  return 'Aucun pack pour ce jeu pour l’instant. Dans « 🧩 Installés », « 💾 Garder ma sélection comme pack » en fait un de tes mods posés.';
}

/** Le nom proposé pour « Garder ma sélection » : « Mes mods <jeu> <jj/mm/aaaa> », coupé à 80 caractères. */
export function nomProposeSelection(titre: string, d: Date = new Date()): string {
  const date = d.toLocaleDateString('fr-FR', { day: '2-digit', month: '2-digit', year: 'numeric' });
  const base = `Mes mods ${titre.trim()}`.replace(/\s+/g, ' ').trim();
  const fin = ` ${date}`;
  return base.length + fin.length <= 80 ? `${base}${fin}` : `${base.slice(0, 80 - fin.length).trim()}${fin}`;
}

// ---- L'accord unique ----

const taillePlus = (n: number | null | undefined) => (typeof n === 'number' && n > 0 ? ` (${taille(n)})` : '');
// MS1 : un mod sans nom n'est jamais dit par son numéro (« mod 42731 ») ni comme un nom entre guillemets : sa tournure
// de repli passe par `citer` (la taille, quand elle est dite, distingue deux éléments sans nom).
const nomDe = (e: Pick<ElementPlanPackPc, 'nom' | 'sorte' | 'mod_id' | 'cle'>) => e.nom?.trim() || (e.sorte === 'mod' ? REPLI_ELEMENT_PACK : e.cle || 'élément');
const liste = (l: string[]) => l.map(citer).join(', ');

/** L'élément est-il posé par l'installation (pas déjà là, pas sauté) ? */
export function aInstaller(e: ElementPlanPackPc): boolean {
  return !e.deja_pose && (e.etat === 'pret' || e.etat === 'a_obtenir' || e.etat === 'a_choisir');
}

/** Les éléments sautés, avec leur motif (refusés, incompatibles, d'une sorte inconnue). */
export function elementsSautes(plan: Pick<PlanPackPc, 'elements'>): { nom: string; motif: string }[] {
  return plan.elements
    .filter((e) => !e.deja_pose && (e.etat === 'refuse' || e.etat === 'incompatible'))
    .map((e) => ({
      nom: nomDe(e),
      motif: e.motif?.trim() || (e.etat === 'incompatible' ? 'il ne marche pas avec ta version du jeu' : 'Firehouse ne le pose pas'),
    }));
}

/** Les éléments à installer dont la compatibilité est douteuse (`false`, pas certaine) : dits dans l'accord unique. */
export function compatDouteuses(plan: Pick<PlanPackPc, 'elements'>): ElementPlanPackPc[] {
  return plan.elements.filter((e) => aInstaller(e) && e.compatibilite?.compatible === false && e.compatibilite.certitude !== 'haute');
}

/** Un élément à choisir une fois : ses choix ne sont pas (ou plus) enregistrés dans le pack. */
function aChoisir(e: ElementPlanPackPc): boolean {
  return aInstaller(e) && e.etat === 'a_choisir';
}

/** « 🔁 Composé pour 2.50, tu as 2.51 » quand les deux versions sont connues et diffèrent. */
export function ligneVersion(plan: Pick<PlanPackPc, 'version_pack' | 'version_ici'>): string | null {
  const [a, b] = [plan.version_pack?.trim(), plan.version_ici?.trim()];
  if (!a || !b || a === b) return null;
  return `🔁 Ce pack a été composé pour la version ${a} du jeu ; tu as la ${b}. Firehouse a revérifié chaque mod pour ta version.`;
}

/** Les totaux : à télécharger (le pack, et les mods ajoutés d'office), la place, la durée. */
export function ligneTotaux(plan: Pick<PlanPackPc, 'taille_totale_octets' | 'place_disque_octets' | 'duree_min' | 'duree_max' | 'prerequis_ajoutes'> & Pick<Partial<PlanPackPc>, 'duree_s'>): string {
  // MS3c : un prérequis facultatif (case décochée d'abord) ne compte pas : sa taille est dite sur sa case.
  const ajoutes = plan.prerequis_ajoutes.filter((x) => x.fichier && !x.facultatif);
  const inconnue = plan.taille_totale_octets === null || ajoutes.some((x) => typeof x.fichier?.taille !== 'number');
  const total = (plan.taille_totale_octets ?? 0) + ajoutes.reduce((s, x) => s + (x.fichier?.taille ?? 0), 0);
  const l = [`En tout : ${total > 0 ? `${inconnue ? 'au moins ' : ''}${taille(total)}` : 'taille inconnue'} préparé par Firehouse puis téléchargé`];
  if (typeof plan.place_disque_octets === 'number' && plan.place_disque_octets > 0) l.push(`${taille(plan.place_disque_octets)} sur le disque`);
  // MS3a (contrat 1.70 § 4) : la durée du pack entier en secondes d'abord ; sinon les minutes (1.63).
  const [min, max] = [plan.duree_min ?? 0, plan.duree_max ?? 0];
  if (plan.duree_s) l.push(dureeDite(plan.duree_s));
  else if (max > 0) l.push(min > 0 && min < max ? `environ ${min} à ${max} min` : `environ ${max} min`);
  return `${l.join(', ')}.`;
}

/** MS1 (k) : le pack pose-t-il au moins un MOD (un élément mod à installer, ou un prérequis ajouté d'office) ? Sinon, il
 * ne pose que des outils : le texte des parties du jeu n'a pas à être dit. */
export function packPoseDesMods(plan: Pick<PlanPackPc, 'elements' | 'prerequis_ajoutes'>): boolean {
  return plan.elements.some((e) => aInstaller(e) && e.sorte === 'mod') || plan.prerequis_ajoutes.some((x) => !!x.fichier && !x.facultatif);
}

/** Dit dans l'accord quand un outil déjà posé a une nouvelle version (une seule décision : la case de l'accord). */
export const LIGNE_MAJ_OUTILS = '🧰 Par défaut, Frogtend garde les outils déjà posés. Coche « Mettre aussi à jour les outils déjà posés » pour prendre leur nouvelle version.';

/** L'accord d'un pack dans un jeu à anti-triche, quand le pack fournit un trainer. */
export const LIGNE_TRAINER_REFUSE = 'Le trainer de ce pack ne sera pas installé : ce jeu a un anti-triche.';

/** La case de l'accord quand des outils déjà posés ont une nouvelle version (décochée : ils sont gardés). */
export const CASE_MAJ_OUTILS = 'Mettre aussi à jour les outils déjà posés';
/** MS3c : la valeur de cette case dans la fenêtre « accord » (jamais un numéro de mod : ils sont positifs). */
export const VALEUR_MAJ_OUTILS = -1;

/** MS3c : « ta copie Epic Games » (une boutique inconnue : « ta copie »). */
export function copieDite(boutique: string | null | undefined): string {
  const n = nomBoutique(boutique);
  return boutique && n !== 'sa boutique' ? `ta copie ${n}` : 'ta copie';
}

/** MS3c : le pack de base (pas encore, ou pas du tout, adapté à la copie), dit en une phrase — jamais le motif brut. */
export const PACK_DE_BASE = 'Pack de base : ce qui ne marche pas sur ta copie sera sauté, avec la raison.';

/** MS3c : le nom d'un remplacé, d'un retiré (jamais un numéro). */
const nomOuRepli = (n: string | null | undefined) => n?.trim() || REPLI_ELEMENT_PACK;
const pluriel = (n: number, un: string, plusieurs: string) => (n > 1 ? plusieurs : un);

/** MS3c : la phrase de l'adaptation à la copie — remplaçants et retirés, en UNE ligne (`null` : rien à dire). Un retiré
 * qui est aussi un élément sauté du plan n'est compté qu'une fois (dans les sautés). */
export function ligneAdapte(plan: Pick<PlanPackPc, 'elements' | 'adapte'>): string | null {
  const a = plan.adapte;
  if (!a) return null;
  if (a.etat !== 'pret') return `🔁 ${PACK_DE_BASE}`;
  const sautes = new Set(plan.elements.filter((e) => !e.deja_pose && !aInstaller(e) && e.mod_id !== null).map((e) => e.mod_id as number));
  const remplacants = plan.elements.filter((e) => e.remplace && (aInstaller(e) || e.deja_pose)).length;
  const retires = (a.retires ?? []).filter((r) => r.mod_id === null || !sautes.has(r.mod_id)).length;
  if (!remplacants && !retires) return null;
  const l: string[] = [];
  if (remplacants) l.push(`${remplacants} ${pluriel(remplacants, 'mod remplacé par un équivalent', 'mods remplacés par des équivalents')}`);
  if (retires) l.push(`${retires} ${pluriel(retires, 'laissé de côté', 'laissés de côté')}`);
  return `🔁 Adapté à ${copieDite(a.boutique)} : ${l.join(', ')}.`;
}

/** MS3c : l'accord COURT d'un pack, AVANT tout téléchargement (même forme que celui d'un mod seul, MS3a). `lignes` : ce
 * qui sera installé (nombre de mods, outils, preset), la taille et la durée ; l'adaptation à la copie ; les sautés ;
 * les parties (seulement si le pack pose un mod). `alertes` : jamais repliées (anti-triche, trainer refusé,
 * compatibilité douteuse, gestes à la main, avertissement de pose, précautions). `elements` : les prérequis facultatifs
 * (cases DÉCOCHÉES), ceux qui ne s'installent pas d'un clic ou pas vérifiés (sans case), et la mise à jour des outils
 * déjà posés (une case décochée). `detail` : tout le reste (noms, tailles, outils, motifs), derrière « 📋 Voir le
 * détail ». Au canapé, les gestes à la main se font à la souris, sur l'écran du PC. */
export function accordCourtPack(plan: PlanPackPc, garde: GardeDite, canape = false, antiTriche: string | null = null, lanceur: string | null = null): AccordCourt {
  const els = plan.elements;
  const ligneAnti = ligneAntiTriche(antiTriche);
  const preset = els.find((e) => e.preset_choisi && aInstaller(e)) ?? null;
  const requis = plan.prerequis_ajoutes.filter((x) => x.fichier && !x.facultatif);
  const facultatifs = plan.prerequis_ajoutes.filter((x) => x.facultatif);
  const sautes = elementsSautes(plan);

  // 1. Ce qui sera installé, la taille, la durée.
  const mods = new Set([...els.filter((e) => aInstaller(e) && e.sorte === 'mod' && !e.preset_choisi && e.mod_id !== null).map((e) => e.mod_id as number), ...requis.map((x) => x.mod_id)]);
  const sansNumero = els.filter((e) => aInstaller(e) && e.sorte === 'mod' && !e.preset_choisi && e.mod_id === null).length;
  const n = mods.size + sansNumero;
  // Revue UI (novices) : avec un style d'image choisi, ReShade et ses effets sont dits « un style d'image » (le détail
  // les nomme).
  const outils = [
    ...new Set(plan.outils.filter((o) => o.etat === 'a_poser' && !estPaquetEffets(o.cle) && !(preset && o.cle.startsWith('reshade'))).map((o) => nomOutilAffiche(o.cle, o.nom))),
  ];
  let quoi = [...(n ? [`${n} mod${n > 1 ? 's' : ''}`] : []), ...outils].join(' + ');
  if (preset) {
    const p = `un style d’image (${citer(nomDe(preset))})`;
    quoi = quoi ? `${quoi} + ${p}` : p;
  }
  const inconnue = plan.taille_totale_octets === null || requis.some((x) => typeof x.fichier?.taille !== 'number');
  const total = (plan.taille_totale_octets ?? 0) + requis.reduce((s, x) => s + (x.fichier?.taille ?? 0), 0);
  const tailleTexte = total > 0 ? `${inconnue ? 'au moins ' : ''}${taille(total)} à télécharger` : 'taille inconnue';
  const [min, max] = [plan.duree_min ?? 0, plan.duree_max ?? 0];
  const duree = plan.duree_s ? dureeDite(plan.duree_s) : max > 0 ? (min > 0 && min < max ? `environ ${min} à ${max} min` : `environ ${max} min`) : null;
  const lignes = [`⬇ ${quoi || 'Le pack'} : ${tailleTexte}${duree ? ` · ⏱ ${duree}` : ''}.`];
  // 2. L'adaptation à la copie. 3. Les sautés (leur raison dans le détail).
  const adapte = ligneAdapte(plan);
  if (adapte) lignes.push(adapte);
  if (sautes.length) lignes.push(`⏭ ${sautes.length} ${pluriel(sautes.length, 'élément sauté', 'éléments sautés')} sur ce PC (la raison est dans le détail) ; le reste s’installe.`);
  // 4. Les parties : seulement si le pack pose au moins un mod (MS1 k) ; le texte des parties du jeu, puis l'abri.
  if (packPoseDesMods(plan)) {
    const jeu = plan.sauvegardes?.trim() ? `Tes parties : ${plan.sauvegardes.trim()}` : '';
    const abri = jeu ? garde.parties.replace(/^Tes parties sont/, 'Elles sont') : garde.parties;
    const l = [jeu, abri].filter(Boolean).join(' ');
    if (l) lignes.push(`💾 ${l}`);
  }
  // 5. Lot LO (Seb, 15/12) : le lanceur de la boutique du jeu est ouvert — une ligne, jamais une alerte.
  const lLanceur = ligneLanceur(lanceur);
  if (lLanceur) lignes.push(lLanceur);

  // Les alertes, jamais repliées.
  const alertes: string[] = [];
  if (ligneAnti) {
    alertes.push(ligneAnti);
    // Seb, 08/12 : les mods sont permis dans un jeu à anti-triche, pas les trainers — celui du pack sera refusé à la pose.
    if (plan.outils.some((o) => o.trainer && o.etat !== 'deja_pose')) alertes.push(LIGNE_TRAINER_REFUSE);
  }
  for (const e of compatDouteuses(plan)) {
    const r = e.compatibilite?.raison?.trim();
    alertes.push(`⚠ Firehouse pense que ${citer(nomDe(e))} ne marche sans doute pas avec ta version du jeu${r ? ` (${r})` : ''} : il est installé quand même (Frogtend peut le retirer).`);
  }
  alertes.push(...texteGestes(plan.a_la_main, canape));
  if (plan.avertissement_pose?.trim()) alertes.push(`⚠ ${plan.avertissement_pose.trim()}`);
  // Les avertissements des outils à poser et du pack, chaque idée une fois : en alerte ceux qui se redemandent, les
  // autres dans le détail (comme pour un mod seul).
  const vus = new Set(ligneAnti ? ['anti_triche'] : []);
  const autresAv: string[] = [];
  for (const a of [...plan.outils.filter((o) => o.etat === 'a_poser').flatMap((o) => o.avertissements), ...plan.avertissements]) {
    const idee = ideeAvertissement(a);
    if (vus.has(idee)) continue;
    vus.add(idee);
    (avertissementEnAlerte(a) ? alertes : autresAv).push(`⚠ ${phraseAvertissement(a)}`);
  }

  // Les éléments : facultatifs (cases décochées), ce qui ne s'installe pas d'un clic, les « pas vérifiés ».
  const qui = (pour: number[]) => pour.map((i) => els.find((e) => e.index === i)).filter((e): e is ElementPlanPackPc => !!e).map(nomDe);
  const elements: ElementAccord[] = [];
  for (const x of facultatifs.filter((y) => y.fichier)) {
    elements.push({ valeur: x.mod_id, libelle: `${citer(nomPrerequis(x.nom))} (+ ${tailleDite(x.fichier?.taille)})`, detail: 'Facultatif : coche-le pour l’ajouter.', coche: false });
  }
  for (const x of plan.prerequis_ajoutes.filter((y) => !y.fichier)) {
    const q = qui(x.pour);
    elements.push(
      x.facultatif
        ? { valeur: null, libelle: `⛔ ${citer(nomPrerequis(x.nom, REPLI_INCONNU))} ne s’installe pas d’un clic (facultatif : le pack s’en passe).`, coche: null }
        : { valeur: null, libelle: `⛔ ${liste(q)} demande${q.length > 1 ? 'nt' : ''} ${citer(nomPrerequis(x.nom, REPLI_INCONNU))}, qui ne s’installe pas d’un clic : ${q.length > 1 ? 'ils seront sautés' : 'il sera sauté'}.`, coche: null },
    );
  }
  // Les prérequis attendus non posables (contrat 1.70, par élément) : réunis, une fois par mod, sans case.
  const dits = new Set<string>(plan.prerequis_ajoutes.map((x) => `m${x.mod_id}`));
  for (const e of els.filter(aInstaller)) {
    for (const x of e.prerequis_attendus ?? []) {
      if (x.etat === 'posable' || x.deja_pose) continue;
      const cle = x.mod_id !== null ? `m${x.mod_id}` : `n${x.nom ?? ''}`;
      if (dits.has(cle)) continue;
      dits.add(cle);
      const nom = citer(nomPrerequis(x.nom));
      const fac = x.besoin === 'facultatif';
      if (x.etat === 'refuse') elements.push({ valeur: null, libelle: `⛔ ${nom} : ne peut pas être posé${fac ? ' (facultatif : le pack s’en passe)' : ''}.`, detail: x.motif ?? undefined, coche: null });
      else elements.push({ valeur: null, libelle: `❔ ${nom} : pas vérifié par Firehouse${fac ? ' (facultatif)' : ''}.`, detail: x.motif ?? (fac ? undefined : 'S’il en a besoin, Frogtend te le demandera avant de le poser.'), coche: null });
    }
  }
  if (plan.outils.some((o) => o.etat === 'mise_a_jour')) elements.push({ valeur: VALEUR_MAJ_OUTILS, libelle: CASE_MAJ_OUTILS, detail: 'Sinon, ceux déjà posés sont gardés tels quels.', coche: false });

  // Le détail, replié : tout ce que disait l'accord unique d'avant.
  const detail: string[] = [];
  const prets = els.filter((e) => aInstaller(e) && e.etat === 'pret' && e.sorte === 'mod');
  const aObtenir = els.filter((e) => aInstaller(e) && e.etat === 'a_obtenir');
  const choisir = els.filter(aChoisir);
  const deja = els.filter((e) => e.deja_pose);
  if (prets.length) detail.push(`✅ Prêt${prets.length > 1 ? 's' : ''} à installer : ${prets.map((e) => `${citer(nomDe(e))}${taillePlus(e.taille_octets)}`).join(', ')}.`);
  if (aObtenir.length) detail.push(`⬇ Préparé${aObtenir.length > 1 ? 's' : ''} d’abord par Firehouse : ${aObtenir.map((e) => `${citer(nomDe(e))}${taillePlus(e.taille_octets)}`).join(', ')}.`);
  if (choisir.length) {
    const garde_ = plan.pack.a_moi ? 'il sera gardé dans le pack' : 'il servira pour cette installation (📋 copie le pack dans tes packs pour le garder)';
    detail.push(`🧩 À choisir une fois : ${choisir.map((e) => `${citer(nomDe(e))}${taillePlus(e.taille_octets)}`).join(', ')}. Ce mod propose des options : fais le choix une fois, ${garde_}.`);
  }
  if (deja.length) detail.push(`✔ Déjà là (pas réinstallé${deja.length > 1 ? 's' : ''}) : ${liste(deja.map(nomDe))}.`);
  // MS3c : les remplaçants, les retirés (avec leur raison), et pourquoi le pack de base.
  for (const e of els.filter((x) => x.remplace)) {
    const pourquoi = e.raison?.trim() || e.remplace?.motif?.trim();
    detail.push(`🔁 ${citer(nomDe(e))} remplace ${citer(nomOuRepli(e.remplace?.nom))}${pourquoi ? ` : ${pourquoi}` : '.'}`);
  }
  const a = plan.adapte;
  if (a?.etat === 'pret' && a.retires?.length) {
    detail.push(`⏭ Laissé${a.retires.length > 1 ? 's' : ''} de côté pour ${copieDite(a.boutique)} :\n${a.retires.map((r) => `• ${citer(nomOuRepli(r.nom))}${r.motif?.trim() ? ` : ${r.motif.trim()}` : ''}`).join('\n')}`);
  }
  if (a && a.etat !== 'pret' && a.motif?.trim()) detail.push(`🔁 Pourquoi le pack de base : ${a.motif.trim()}`);
  if (requis.length) detail.push(`➕ Ajouté${requis.length > 1 ? 's' : ''} d’office (des mods du pack en ont besoin) : ${requis.map((x) => `${citer(nomPrerequis(x.nom))}${taillePlus(x.fichier?.taille)}`).join(', ')}.`);
  if (sautes.length) detail.push(`⏭ Sauté${sautes.length > 1 ? 's' : ''} (le reste s’installe quand même) :\n${sautes.map((s) => `• ${citer(s.nom)} : ${s.motif}`).join('\n')}`);
  // Les outils : une ligne par outil, les paquets d'effets d'un preset regroupés.
  detail.push(...lignesOutils(plan.outils));
  if (plan.outils.some((o) => o.etat === 'mise_a_jour')) detail.push(LIGNE_MAJ_OUTILS);
  if (preset) detail.push(LIGNE_PRESET);
  detail.push(...autresAv);
  const v = ligneVersion(plan);
  if (v) detail.push(v);
  detail.push(ligneTotaux(plan));
  if (plan.a_confirmer) detail.push('🤖 La façon de poser les mods de ce jeu a été préparée par l’IA, pas encore relue par un admin.');
  detail.push(plan.gestionnaire === 'fluffy' ? LIGNE_GARDE_FLUFFY : garde.fichiers);
  detail.push('Rien n’est encore téléchargé sur ton PC.');
  return { lignes, alertes, elements, detail };
}

/** Le texte entier de l'accord d'un pack (court, alertes, éléments et détail), d'un bloc. `garde` : ce que Frogtend
 * garde de côté (selon la boutique du jeu). `antiTriche` : la phrase d'un jeu à anti-triche (Seb, 08/12), en UNE ligne
 * — l'avertissement « anti_triche » des outils n'est alors pas redit. */
export function texteAccordPack(plan: PlanPackPc, garde: string, canape = false, antiTriche: string | null = null): string {
  const a = accordCourtPack(plan, { fichiers: garde, parties: '' }, canape, antiTriche);
  return [...a.lignes, ...a.alertes, ...a.elements.map((e) => [e.libelle, e.detail].filter(Boolean).join(' ')), ...a.detail].join('\n\n');
}

// ---- MS3c : le pack conseillé, adapté à la copie ----

/** Le titre de la carte du pack conseillé. */
export const TITRE_CONSEILLE = '⭐ Pack conseillé pour ta copie';
/** Le pack conseillé se prépare chez Firehouse pour cette copie (bouton grisé, relu tout seul). */
export const CONSEILLE_EN_PREPARATION = '⏳ Firehouse prépare le pack pour ta copie…';
/** Pourquoi le bouton est grisé pendant la préparation (une relecture est prévue). */
export const MOTIF_PREPARATION = 'Le pack sera installable dès que Firehouse l’aura adapté à ta copie (quelques secondes à une minute) : cette page se met à jour toute seule.';

/** Le pack conseillé de la liste : `conseille`, sinon le premier ⭐ de Firehouse (`null` : aucun). */
export function packConseille(packs: PackModsPc[]): PackModsPc | null {
  return packs.find((p) => p.id === 'conseille') ?? packs.find((p) => p.auteur.sorte === 'firehouse') ?? null;
}

/** Ce que dit la carte du pack conseillé. `etat` : `pret` (adapté), `en_preparation` (bouton grisé), `base` (pas
 * adaptable, ou préparation trop longue : le pack de base), `sans` (Firehouse n'adapte pas : la carte d'avant). */
export interface CarteConseille {
  pack: PackModsPc;
  etat: 'pret' | 'en_preparation' | 'base' | 'sans';
  /** La phrase d'état (en tête de la carte, aussi dans la version compacte). */
  phrase: string;
  /** Les lignes de plus (carte entière seulement). */
  lignes: string[];
}

/** MS3c : la carte du pack conseillé (jamais le motif brut d'une indisponibilité en tête). */
export function carteConseille(p: PackModsPc, l: Pick<PacksModsPc, 'preparation_trop_longue'>): CarteConseille {
  const a = p.adapte ?? null;
  const lignes = [lignePack(p)];
  if (!a) return { pack: p, etat: 'sans', phrase: '', lignes };
  if (a.etat === 'en_preparation' && !l.preparation_trop_longue) return { pack: p, etat: 'en_preparation', phrase: CONSEILLE_EN_PREPARATION, lignes };
  if (a.etat !== 'pret') return { pack: p, etat: 'base', phrase: PACK_DE_BASE, lignes };
  const r = a.retires?.length ?? 0;
  if (r) lignes.push(`⏭ ${r} ${pluriel(r, 'mod laissé de côté : il ne marche pas', 'mods laissés de côté : ils ne marchent pas')} sur cette copie (la raison est dite avant d’installer).`);
  const presets = p.presets_au_choix?.length ?? 0;
  if (presets) lignes.push(`🎨 ${presets > 1 ? `${presets} styles d’image au choix` : 'Un style d’image proposé'} (ou aucun).`);
  return { pack: p, etat: 'pret', phrase: `✅ Prêt pour ${copieDite(a.boutique)}.`, lignes };
}

/** MS3c : « Garder l'image d'origine » (aucun preset), dans la fenêtre du choix (jamais un numéro de mod : ils sont positifs). */
export const SANS_PRESET = 0;

/** MS3c : les presets proposés, en options de la fenêtre `choisir` (nom, raison, vignette), puis « Pas de preset » ; le
 * premier preset a le focus. Liste vide ou absente : aucune option (aucune question). */
export function optionsPresets(presets: PresetAuChoixPc[] | null | undefined, domaine: string): OptionChoix<number>[] {
  if (!presets?.length) return [];
  return [
    ...presets.map((x, i) => ({
      valeur: x.mod_id,
      libelle: x.nom?.trim() || `Style n° ${i + 1}`,
      detail: x.raison?.trim() || undefined,
      image: x.image_empreinte ? adresseVignetteMod(domaine, x.mod_id, x.image_empreinte, 320) : undefined,
      imageAlt: `Aperçu du style ${citer(x.nom?.trim() || `n° ${i + 1}`)}`,
      premier: i === 0,
    })),
    { valeur: SANS_PRESET, libelle: 'Garder l’image d’origine', detail: 'Les couleurs d’origine du jeu (tu pourras choisir un style plus tard).' },
  ];
}

/** Ce qu'on dit d'un pack qui n'a rien à installer ici (tout déjà là, ou tout sauté). */
export function texteRienAInstaller(plan: PlanPackPc): string {
  const sautes = elementsSautes(plan);
  const deja = plan.elements.filter((e) => e.deja_pose);
  const l = ['Rien à installer pour ce pack sur ce PC.'];
  if (deja.length) l.push(`✔ Déjà là : ${liste(deja.map(nomDe))}.`);
  if (sautes.length) l.push(`⏭ Sauté${sautes.length > 1 ? 's' : ''} :\n${sautes.map((s) => `• ${citer(s.nom)} : ${s.motif}`).join('\n')}`);
  return l.join('\n\n');
}

/** L'ordre de pose : celui du pack, mais un prérequis qui est AUSSI un élément du pack passe avant l'élément qui le
 * demande (l'élément du pack fait foi : son fichier, ses choix). Seulement les éléments à installer ; chaque mod une fois. */
export function ordreDePose(plan: Pick<PlanPackPc, 'elements'>): ElementPlanPackPc[] {
  const aPoser = plan.elements.filter(aInstaller);
  const parMod = new Map(aPoser.filter((e) => e.sorte === 'mod' && e.mod_id !== null).map((e) => [e.mod_id as number, e]));
  const r: ElementPlanPackPc[] = [];
  const vus = new Set<number>();
  const visiter = (e: ElementPlanPackPc, enCours: Set<number>) => {
    if (vus.has(e.index) || enCours.has(e.index)) return;
    enCours.add(e.index);
    for (const m of e.prerequis) {
      const x = parMod.get(m);
      if (x && x.index !== e.index) visiter(x, enCours);
    }
    enCours.delete(e.index);
    if (e.sorte === 'mod' && r.some((y) => y.sorte === 'mod' && y.mod_id === e.mod_id)) {
      vus.add(e.index);
      return;
    }
    vus.add(e.index);
    r.push(e);
  };
  for (const e of aPoser) visiter(e, new Set());
  return r;
}

/** Après la préparation chez Firehouse, le plan du pack relu : les éléments qui devaient s'installer et qui ne le
 * peuvent plus (un conflit vu une fois l'archive gardée). Seule raison, avec un outil en plus, d'un second accord. */
export function conflitsNouveaux(avant: Pick<PlanPackPc, 'elements'>, apres: Pick<PlanPackPc, 'elements'>): { index: number; nom: string; motif: string }[] {
  return apres.elements
    .filter((e) => (e.etat === 'refuse' || e.etat === 'incompatible') && avant.elements.some((x) => x.index === e.index && aInstaller(x)))
    .map((e) => ({ index: e.index, nom: nomDe(e), motif: e.motif?.trim() || 'Firehouse ne le pose plus' }));
}

/** Le second accord : un conflit nouveau, vu une fois les archives préparées. */
export function texteConflitsNouveaux(c: { nom: string; motif: string }[]): string {
  return [
    `Firehouse a préparé les mods et voit maintenant ${c.length > 1 ? 'des conflits' : 'un conflit'} :`,
    c.map((x) => `• ${citer(x.nom)} : ${x.motif}`).join('\n'),
    `${c.length > 1 ? 'Ces mods seront sautés' : 'Ce mod sera sauté'} ; le reste du pack s’installe. Rien n’est encore téléchargé sur ton PC.`,
  ].join('\n\n');
}

// ---- Le bilan ----

/** Ce qui s'est passé pendant l'installation d'un pack. */
export interface BilanPack {
  poses: string[];
  deja: string[];
  sautes: { nom: string; motif: string }[];
  aActiver: { nom: string; gestes: string[] }[];
  /** MS3c : la personne a arrêté l'installation (entre deux mods) : le reste du pack n'est pas installé. */
  arrete?: boolean;
}

/** MS3c : l'installation arrêtée par la personne, une fois des mods posés (dit en tête du bilan). */
export const TEXTE_ARRET_APRES_POSE = '⏹ Tu as arrêté l’installation : le reste du pack n’est pas installé. Ce qui est déjà posé reste dans le jeu.';
/** Comment retirer ce qui a été posé avant un arrêt. */
export const TEXTE_RETIRER = 'Pour les retirer : « 🧩 Installés ▸ Retirer ».';
/** MS3c : l'installation arrêtée avant toute pose. */
export const TEXTE_ARRET_AVANT_POSE = '⏹ Installation arrêtée : rien n’a été posé dans le jeu.';

/** Le bilan de fin, en français simple : posés, déjà là, sautés avec leur raison, gestes à faire à la main. */
export function texteBilanPack(b: BilanPack, canape = false, gestionnaire = 'frogtend'): string {
  const l: string[] = [];
  // Revue UI : arrêté avant toute pose, on le dit tel quel (jamais « le reste n'est pas installé ») ; après des poses,
  // comment les retirer.
  if (b.arrete && !b.poses.length) l.push(TEXTE_ARRET_AVANT_POSE);
  else if (b.arrete) l.push(`${TEXTE_ARRET_APRES_POSE} ${TEXTE_RETIRER}`);
  if (b.poses.length) l.push(`✅ Installé${b.poses.length > 1 ? 's' : ''} : ${liste(b.poses)}.`);
  else if (!b.arrete) l.push('✅ Rien de nouveau n’a été installé.');
  if (b.deja.length) l.push(`✔ Déjà là : ${liste(b.deja)}.`);
  if (b.sautes.length) l.push(`⏭ Sauté${b.sautes.length > 1 ? 's' : ''} :\n${b.sautes.map((s) => `• ${citer(s.nom)} : ${s.motif}`).join('\n')}`);
  if (b.aActiver.length) {
    l.push(`✋ À faire toi-même${canape ? ', à la souris, sur l’écran du PC' : ''} :\n${b.aActiver.map((x) => `• ${citer(x.nom)} : ${x.gestes.join(' ; ')}`).join('\n')}`);
    l.push('Ces mods sont « posés, à activer » tant que ce n’est pas fait.');
  }
  // Sous Fluffy, Frogtend ne remplace rien dans le jeu (il dépose les mods chez Fluffy) : rien n'est « gardé de côté ».
  if (b.poses.length && gestionnaire !== 'fluffy') l.push('Frogtend a gardé de côté tout ce qu’il a remplacé : chaque mod se retire depuis « 🧩 Installés ».');
  if (b.poses.length && gestionnaire === 'fluffy') l.push('Ces mods sont déposés chez Fluffy Mod Manager : ils se retirent depuis « 🧩 Installés ».');
  return l.join('\n\n');
}

/** Ce qu'on dit après « Garder ma sélection comme pack » : le pack gardé, et les mods posés avant que Frogtend ne note
 * leurs choix d'installation (ces choix seront demandés une fois, à la première installation du pack). */
export function texteSelectionGardee(nom: string, elements: number, choixInconnus: number): string {
  const l = [`📦 « ${nom} » gardé dans tes packs : ${elements} élément${elements > 1 ? 's' : ''}, privé (tu peux le partager avec la famille dans « 📦 Packs »).`];
  if (choixInconnus > 0)
    l.push(
      `${choixInconnus > 1 ? `${choixInconnus} mods ont été posés` : 'Un mod a été posé'} avant que Frogtend ne retienne les choix d’installation : s’il en a, ils seront demandés une fois, à la première installation du pack.`,
    );
  return l.join(' ');
}
