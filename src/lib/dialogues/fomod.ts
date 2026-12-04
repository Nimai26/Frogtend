// M2c (04/12) : la fenêtre maison des CHOIX d'un installateur de mod (contrat 1.62, plan `a_choisir`). Fonctions pures :
// ce qui est coché d'office, ce qu'un appui coche ou décoche, ce que « Continuer » refuse (en le disant), les choix
// envoyés (TOUS, cumulés) et les étapes nouvelles d'un rappel. Jamais un nom de fichier technique ici : les libellés et
// descriptions viennent de Firehouse, en français.

/** Une option d'une étape. */
export interface ChoixFomodFenetre {
  id: string;
  libelle: string;
  description: string;
  conseille: boolean;
  /** Ce que Firehouse dit déjà choisi (un rappel), `null` sinon. */
  choisi: boolean | null;
}

/** Une étape : `une` (une seule, obligatoire), `au_plus_une` (une ou aucune), `au_moins_une` (une ou plus),
 * `plusieurs` (autant qu'on veut). Une sélection inconnue se traite comme `plusieurs`. */
export interface EtapeFomodFenetre {
  titre: string;
  selection: string;
  choix: ChoixFomodFenetre[];
}

/** L'étape se coche comme des boutons radio (une seule option à la fois). */
export function estRadio(e: Pick<EtapeFomodFenetre, 'selection'>): boolean {
  return e.selection === 'une' || e.selection === 'au_plus_une';
}

/** La clé d'une étape (son titre et son rang : deux étapes peuvent porter le même titre). */
export function cleEtape(e: EtapeFomodFenetre, i: number): string {
  return `${i}:${e.titre}`;
}

/** Ce qui est coché à l'ouverture (ou après un rappel) : ce qui l'était déjà dans la fenêtre (`avant`), sinon ce que
 * Firehouse dit choisi, sinon le conseillé (pour une étape radio : le premier conseillé seulement ; une étape `une`
 * sans conseillé : rien, « Continuer » le dira). */
export function cochesInitiales(etapes: EtapeFomodFenetre[], avant: Record<string, boolean> = {}): Record<string, boolean> {
  const r: Record<string, boolean> = {};
  for (const e of etapes) {
    const connus = e.choix.filter((c) => c.id in avant);
    if (connus.length) {
      for (const c of e.choix) r[c.id] = !!avant[c.id];
    } else if (e.choix.some((c) => c.choisi !== null && c.choisi !== undefined)) {
      for (const c of e.choix) r[c.id] = !!c.choisi;
    } else {
      let pris = false;
      for (const c of e.choix) {
        const oui: boolean = c.conseille && !(estRadio(e) && pris);
        r[c.id] = oui;
        pris ||= oui;
      }
    }
    // Une étape radio n'a jamais deux options cochées (une réponse incohérente : la première seulement).
    if (estRadio(e)) {
      let vu = false;
      for (const c of e.choix) {
        if (r[c.id] && vu) r[c.id] = false;
        vu ||= r[c.id];
      }
    }
  }
  return r;
}

/** Un appui sur une option : radio → elle seule (déjà cochée : elle reste) ; case → basculée. */
export function basculer(e: EtapeFomodFenetre, coches: Record<string, boolean>, id: string): Record<string, boolean> {
  const r = { ...coches };
  if (estRadio(e)) for (const c of e.choix) r[c.id] = c.id === id;
  else r[id] = !r[id];
  return r;
}

/** « Aucune » d'une étape `au_plus_une` : rien de coché dans cette étape. */
export function aucune(e: EtapeFomodFenetre, coches: Record<string, boolean>): Record<string, boolean> {
  const r = { ...coches };
  for (const c of e.choix) r[c.id] = false;
  return r;
}

/** Pourquoi « Continuer » est refusé (dit dans la fenêtre), sinon `null`. */
export function refusFomod(etapes: EtapeFomodFenetre[], coches: Record<string, boolean>): string | null {
  for (const e of etapes) {
    const n = e.choix.filter((c) => coches[c.id]).length;
    if (e.selection === 'une' && n !== 1) return `« ${e.titre} » : choisis une option pour continuer.`;
    if (e.selection === 'au_moins_une' && n === 0) return `« ${e.titre} » : coche au moins une option pour continuer.`;
    if (e.selection === 'au_plus_une' && n > 1) return `« ${e.titre} » : une seule option à la fois.`;
  }
  return null;
}

/** Les choix envoyés à Firehouse : TOUS ceux cochés, dans l'ordre des étapes, sans doublon. */
export function choixCoches(etapes: EtapeFomodFenetre[], coches: Record<string, boolean>): string[] {
  const r: string[] = [];
  for (const e of etapes) for (const c of e.choix) if (coches[c.id] && !r.includes(c.id)) r.push(c.id);
  return r;
}

/** Rien n'est coché du tout (alors rien ne sera installé : dit, jamais refusé). */
export function rienCoche(etapes: EtapeFomodFenetre[], coches: Record<string, boolean>): boolean {
  return choixCoches(etapes, coches).length === 0;
}

/** Après un rappel : la PREMIÈRE option de la première étape nouvelle (aucune de ses options n'était là avant), pour y
 * porter le focus ; `null` s'il n'y en a pas. */
export function premierNouveau(avant: EtapeFomodFenetre[], apres: EtapeFomodFenetre[]): string | null {
  const vus = new Set(avant.flatMap((e) => e.choix.map((c) => c.id)));
  const e = apres.find((x) => x.choix.length && x.choix.every((c) => !vus.has(c.id)));
  return e?.choix[0]?.id ?? null;
}

/** Les étapes reçues de Firehouse (`fomod.etapes`) → celles de la fenêtre. */
export function etapesDeFirehouse(
  l: { titre_fr: string; selection: string; choix: { id: string; libelle_fr: string; description_fr?: string | null; conseille: boolean; choisi?: boolean | null }[] }[],
): EtapeFomodFenetre[] {
  return l.map((e) => ({
    titre: e.titre_fr?.trim() || 'Options',
    selection: e.selection,
    choix: e.choix.map((c) => ({ id: c.id, libelle: c.libelle_fr?.trim() || c.id, description: c.description_fr?.trim() ?? '', conseille: !!c.conseille, choisi: c.choisi ?? null })),
  }));
}

/** Ce que rend un rappel à Firehouse (avec tous les choix) : fini (le plan est prêt, ou arrêté), des étapes à ajouter, ou
 * un refus (400 `choix_invalide`, ou une erreur) à dire dans la fenêtre, qui reste ouverte. */
export type ReponseRappel = { sorte: 'fini' } | { sorte: 'etapes'; etapes: EtapeFomodFenetre[] } | { sorte: 'refus'; detail: string };
