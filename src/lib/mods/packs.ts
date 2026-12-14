// 📦 M4a (04/12) : les PACKS de mods d'un jeu PC (contrat 1.64), partie pure — les lignes de l'onglet « 📦 Packs », ce
// que dit l'accord UNIQUE d'un pack (chiffré : prêts, à préparer, à choisir une fois, déjà là, sautés avec leur motif,
// outils, avertissements réunis, gestes à la main, version, totaux), l'ordre de pose (un prérequis qui est aussi un
// élément du pack passe avant celui qui le demande : l'élément du pack fait foi), le second accord (seulement un conflit
// NOUVEAU après la préparation), et le bilan de fin. Seb (04/12) : « je dis je veux ce pack et hop, c'est prêt » — et ne
// dire oui que quand ça coûte. Rien ici n'est propre à un jeu.
import { taille, type ElementPlanPackPc, type PackModsPc, type PlanPackPc } from '$lib/api';
import type { ChoixListe } from '$lib/contenus/sourceMods';
import { avertissementsOutils, citer, dureeDite, LIGNE_GARDE_FLUFFY, ligneAntiTriche, lignesOutils, nomPrerequis, REPLI_ELEMENT_PACK, REPLI_INCONNU, texteGestes } from './modsNexus';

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
  const ajoutes = plan.prerequis_ajoutes.filter((x) => x.fichier);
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
  return plan.elements.some((e) => aInstaller(e) && e.sorte === 'mod') || plan.prerequis_ajoutes.some((x) => !!x.fichier);
}

/** Dit dans l'accord quand un outil déjà posé a une nouvelle version (une seule décision : la case de l'accord). */
export const LIGNE_MAJ_OUTILS = '🧰 Par défaut, Frogtend garde les outils déjà posés. Coche « Mettre aussi à jour les outils déjà posés » pour prendre leur nouvelle version.';

/** L'accord d'un pack dans un jeu à anti-triche, quand le pack fournit un trainer. */
export const LIGNE_TRAINER_REFUSE = 'Le trainer de ce pack ne sera pas installé : ce jeu a un anti-triche.';

/** Le texte de l'accord UNIQUE d'un pack, AVANT tout téléchargement. `garde` : ce que Frogtend garde de côté (selon la
 * boutique du jeu). Au canapé, les gestes à la main se font à la souris, sur l'écran du PC. `antiTriche` : la phrase
 * d'un jeu à anti-triche (Seb, 08/12), en UNE ligne — l'avertissement « anti_triche » des outils n'est alors pas redit. */
export function texteAccordPack(plan: PlanPackPc, garde: string, canape = false, antiTriche: string | null = null): string {
  const ligneAnti = ligneAntiTriche(antiTriche);
  const l: string[] = [];
  const els = plan.elements;
  const prets = els.filter((e) => aInstaller(e) && e.etat === 'pret' && e.sorte === 'mod');
  const aObtenir = els.filter((e) => aInstaller(e) && e.etat === 'a_obtenir');
  const choisir = els.filter(aChoisir);
  const deja = els.filter((e) => e.deja_pose);
  const sautes = elementsSautes(plan);
  if (prets.length) l.push(`✅ Prêt${prets.length > 1 ? 's' : ''} à installer : ${prets.map((e) => `${citer(nomDe(e))}${taillePlus(e.taille_octets)}`).join(', ')}.`);
  if (aObtenir.length) l.push(`⬇ Préparé${aObtenir.length > 1 ? 's' : ''} d’abord par Firehouse : ${aObtenir.map((e) => `${citer(nomDe(e))}${taillePlus(e.taille_octets)}`).join(', ')}.`);
  if (choisir.length) {
    const garde_ = plan.pack.a_moi ? 'il sera gardé dans le pack' : 'il servira pour cette installation (📋 copie le pack dans tes packs pour le garder)';
    l.push(`🧩 À choisir une fois : ${choisir.map((e) => `${citer(nomDe(e))}${taillePlus(e.taille_octets)}`).join(', ')}. Ce mod propose des options : fais le choix une fois, ${garde_}.`);
  }
  if (deja.length) l.push(`✔ Déjà là (pas réinstallé${deja.length > 1 ? 's' : ''}) : ${liste(deja.map(nomDe))}.`);
  // Une compatibilité douteuse (pas certaine : la certaine est « incompatible », sautée) : dite ici, une fois.
  for (const e of compatDouteuses(plan)) {
    const r = e.compatibilite?.raison?.trim();
    l.push(`⚠ Firehouse pense que ${citer(nomDe(e))} ne marche sans doute pas avec ta version du jeu${r ? ` (${r})` : ''} : il est installé quand même (Frogtend peut le retirer).`);
  }
  const ajoutes = plan.prerequis_ajoutes.filter((x) => x.fichier);
  if (ajoutes.length) l.push(`➕ Ajouté${ajoutes.length > 1 ? 's' : ''} d’office (des mods du pack en ont besoin) : ${ajoutes.map((x) => `${citer(nomPrerequis(x.nom))}${taillePlus(x.fichier?.taille)}`).join(', ')}.`);
  for (const x of plan.prerequis_ajoutes.filter((y) => !y.fichier)) {
    const qui = x.pour.map((i) => els.find((e) => e.index === i)).filter((e): e is ElementPlanPackPc => !!e).map(nomDe);
    l.push(`⛔ ${liste(qui)} demande${qui.length > 1 ? 'nt' : ''} ${citer(nomPrerequis(x.nom, REPLI_INCONNU))}, qui ne s’installe pas d’un clic : ${qui.length > 1 ? 'ils seront sautés' : 'il sera sauté'}.`);
  }
  if (sautes.length) l.push(`⏭ Sauté${sautes.length > 1 ? 's' : ''} (le reste s’installe quand même) :\n${sautes.map((s) => `• ${citer(s.nom)} : ${s.motif}`).join('\n')}`);
  // Les outils : une ligne par outil, les paquets d'effets d'un preset regroupés.
  l.push(...lignesOutils(plan.outils));
  // Une nouvelle version d'un outil déjà posé : gardé tel quel, sauf si la personne coche la case de l'accord.
  if (plan.outils.some((o) => o.etat === 'mise_a_jour')) l.push(LIGNE_MAJ_OUTILS);
  // Les avertissements des outils à poser et ceux du pack, chaque idée une fois.
  const av = avertissementsOutils(plan.outils.filter((o) => o.etat === 'a_poser'), plan.avertissements, new Set(ligneAnti ? ['anti_triche'] : []));
  if (av.length) l.push(av.join('\n'));
  l.push(...texteGestes(plan.a_la_main, canape));
  const v = ligneVersion(plan);
  if (v) l.push(v);
  l.push(ligneTotaux(plan));
  if (plan.avertissement_pose?.trim()) l.push(`⚠ ${plan.avertissement_pose.trim()}`);
  if (ligneAnti) {
    l.push(ligneAnti);
    // Seb, 08/12 : les mods sont permis dans un jeu à anti-triche, pas les trainers — celui du pack sera refusé à la
    // pose (dit ici, avant le oui). La taille annoncée reste celle de Firehouse (sa composition n'est pas détaillée).
    if (plan.outils.some((o) => o.trainer && o.etat !== 'deja_pose')) l.push(LIGNE_TRAINER_REFUSE);
  }
  // Contrat 1.66 (Firehouse 4.60.3) : les éléments qui ont besoin d'un chargeur non servi sont REFUSÉS un par un,
  // avec leur motif ; « ce pack a besoin de SKSE64 » était faux pour les éléments posables (essai de Seb, 07/12).
  if (plan.a_confirmer) l.push('🤖 La façon de poser les mods de ce jeu a été préparée par l’IA, pas encore relue par un admin.');
  // MS1 (k, Seb 13/12) : le texte des parties du JEU n'est dit que si le pack pose au moins un mod (des outils seuls ne
  // touchent pas aux parties). Un PRESET ReShade dans un pack n'est pas reconnaissable (le plan d'un pack ne le dit pas) :
  // jamais deviné, la ligne reste — en attendant le besoin 88 de Firehouse.
  if (plan.sauvegardes?.trim() && packPoseDesMods(plan)) l.push(`💾 Tes parties : ${plan.sauvegardes.trim()}`);
  l.push(plan.gestionnaire === 'fluffy' ? LIGNE_GARDE_FLUFFY : garde);
  l.push('Rien n’est encore téléchargé sur ton PC.');
  return l.join('\n\n');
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
}

/** Le bilan de fin, en français simple : posés, déjà là, sautés avec leur raison, gestes à faire à la main. */
export function texteBilanPack(b: BilanPack, canape = false, gestionnaire = 'frogtend'): string {
  const l: string[] = [];
  l.push(b.poses.length ? `✅ Installé${b.poses.length > 1 ? 's' : ''} : ${liste(b.poses)}.` : '✅ Rien de nouveau n’a été installé.');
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
