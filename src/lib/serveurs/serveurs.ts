// 🕹 Les serveurs de jeux de la maison (contrat 1.56, lot Serveurs SV1 « Voir ») : les textes montrés et la cadence du
// relevé, en fonctions pures (testées). Ce que chacun voit (noms des joueurs, demandeur) est décidé par Firehouse : la
// DONNÉE décide, jamais le grade local.

/** Un serveur tel que le cœur le rend (`serveurs::Serveur`). */
export interface Serveur {
  cle: string;
  nom: string;
  jeu: string;
  description: string;
  /** Le chemin d'une image servie par l'API, sinon `null` (un bandeau au nom du jeu). */
  image: string | null;
  statut: 'en_ligne' | 'demarre' | 'arrete' | 'injoignable' | 'inconnu' | string;
  /** Secondes UTC. */
  depuis: number | null;
  version: string | null;
  motd: string | null;
  /** Dans l'ordre servi : `[[libellé, valeur], …]`. */
  caracteristiques: [string, string][];
  /** Absent hors ligne (jamais gardé sur le disque). */
  mot_de_passe: string | null;
  /** Un mot de passe est-il servi ? (gardé hors ligne, sans le secret) */
  a_mot_de_passe: boolean;
  /** Toujours l'adresse extérieure (elle marche aussi à la maison). */
  adresse: string | null;
  joueurs: { nombre: number | null; max: number | null; noms: string[] | null };
  demande: { id: number | null; cree_le: number | null; mienne: boolean; demandeur: string | null } | null;
  droits: { voir: boolean; demander: boolean; valider: boolean; piloter: boolean };
}

/** Une lecture (`serveurs::Lecture`). */
export interface LectureServeurs {
  etat: 'ok' | 'hors_ligne' | 'injoignable';
  /** Secondes UTC de la liste montrée. */
  vue_le: number | null;
  serveurs: Serveur[];
}

/** Le statut en mots simples, et le ton de son étiquette (`.tag ok/warn/err`, ou neutre). Un statut inconnu : neutre,
 * jamais vert. `vuLe` (secondes UTC) : l'état est ANCIEN (hors ligne, relecture ratée) → ton neutre et « (vu à HH:MM) ». */
export function statutAffiche(statut: string, vuLe: number | null = null): { texte: string; ton: '' | 'ok' | 'warn' | 'err' } {
  const s = statutDuJour(statut);
  return vuLe === null ? s : { texte: `${s.texte} (vu à ${heureMinute(vuLe)})`, ton: '' };
}

function statutDuJour(statut: string): { texte: string; ton: '' | 'ok' | 'warn' | 'err' } {
  switch (statut) {
    case 'en_ligne':
      return { texte: 'Allumé', ton: 'ok' };
    case 'demarre':
      return { texte: 'Il démarre…', ton: 'warn' };
    case 'arrete':
      return { texte: 'Éteint', ton: '' };
    case 'injoignable':
      return { texte: 'Ne répond pas', ton: 'err' };
    default:
      return { texte: 'État inconnu', ton: '' };
  }
}

/**
 * Le jeu à afficher : Firehouse sert une CLÉ en minuscules (« minecraft », « palworld ») ; on la montre avec sa
 * majuscule (en attendant un nom lisible servi, demandé à Firehouse le 29/11). Vide si rien.
 */
export function jeuAffiche(jeu: string): string {
  const j = jeu.trim();
  return j ? j.charAt(0).toLocaleUpperCase('fr') + j.slice(1) : '';
}

/** « depuis 2 h » (secondes UTC ; `maintenant` en millisecondes). Rien si la date manque. */
export function depuisTexte(depuis: number | null, maintenant: number): string {
  if (depuis === null || !Number.isFinite(depuis)) return '';
  const s = Math.max(0, Math.floor(maintenant / 1000 - depuis));
  if (s < 60) return 'depuis moins d’une minute';
  const min = Math.floor(s / 60);
  if (min < 60) return `depuis ${min} min`;
  const h = Math.floor(min / 60);
  if (h < 24) return `depuis ${h} h`;
  const j = Math.floor(h / 24);
  return `depuis ${j} jour${j > 1 ? 's' : ''}`;
}

/** « 👥 3 joueurs sur 20 » ; rien si le nombre n'est pas servi. */
export function joueursTexte(j: Serveur['joueurs']): string {
  if (j.nombre === null || j.nombre === undefined) return '';
  const n = `${j.nombre} joueur${j.nombre > 1 ? 's' : ''}`;
  return j.max !== null && j.max !== undefined ? `👥 ${n} sur ${j.max}` : `👥 ${n}`;
}

/** Les noms des joueurs, SEULEMENT s'ils sont servis (et non vides). */
export function nomsTexte(j: Serveur['joueurs']): string {
  return j.noms && j.noms.length ? `En jeu : ${j.noms.join(', ')}` : '';
}

/** Une demande de démarrage en attente (lecture seule en SV1) ; « par X » seulement si le demandeur est servi. */
export function demandeTexte(d: Serveur['demande']): string {
  if (!d) return '';
  if (d.mienne) return '⏳ Tu as demandé le démarrage';
  return d.demandeur ? `⏳ Démarrage demandé par ${d.demandeur}` : '⏳ Démarrage demandé';
}

/** L'adresse de l'image d'un serveur, servie par le cœur (protocole `serveur`), ou `null` sans image servie par l'API. */
export function adresseImageServeur(s: Pick<Serveur, 'cle' | 'image'>, largeur: number): string | null {
  return s.image ? `http://serveur.localhost/${encodeURIComponent(s.cle)}?largeur=${Math.round(largeur)}` : null;
}

const heureMinute = (secondes: number) =>
  new Date(secondes * 1000).toLocaleTimeString('fr-FR', { hour: '2-digit', minute: '2-digit' });

/** La ligne d'état au-dessus des cartes : rien quand tout va bien. `erreurRelecture` : la dernière relecture a échoué
 * (les données d'avant restent montrées). */
export function etatAffiche(l: LectureServeurs | null, erreurRelecture: boolean, maintenant: number): string {
  if (!l) return '';
  if (l.etat === 'injoignable') return 'Pas de connexion : l’état des serveurs n’est pas disponible pour l’instant.';
  if (l.etat === 'hors_ligne') return `📴 Firehouse ne répond pas : état vu à ${l.vue_le !== null ? heureMinute(l.vue_le) : '?'}.`;
  if (erreurRelecture && l.vue_le !== null) {
    const min = Math.max(1, Math.round((maintenant / 1000 - l.vue_le) / 60));
    return `⚠ État d’il y a ${min} min.`;
  }
  return '';
}

/** Les délais du relevé (conseil de Firehouse, complément du 29/11). */
export const RELEVE = { normal: 60_000, demarrage: 20_000, rapideMax: 5 * 60_000, plafond: 5 * 60_000 } as const;

/** Le délai avant le prochain relevé : 60 s ; 20 s tant qu'un serveur démarre, pendant 5 min au plus (`rapideDepuis` :
 * le début du relevé rapide, en ms, rendu pour le tour suivant) ; après des échecs réseau, le délai double à chaque
 * fois (plafond 5 min). */
export function prochainReleve(o: { demarrage: boolean; echecs: number; rapideDepuis: number | null; maintenant: number }): {
  delai: number;
  rapideDepuis: number | null;
} {
  if (o.echecs > 0) {
    return { delai: Math.min(RELEVE.normal * 2 ** Math.min(o.echecs, 10), RELEVE.plafond), rapideDepuis: o.rapideDepuis };
  }
  if (!o.demarrage) return { delai: RELEVE.normal, rapideDepuis: null };
  const debut = o.rapideDepuis ?? o.maintenant;
  const rapide = o.maintenant - debut < RELEVE.rapideMax;
  return { delai: rapide ? RELEVE.demarrage : RELEVE.normal, rapideDepuis: debut };
}

/** Le repli de la copie : un champ caché, sélectionné, et la commande « copier » du navigateur. Vrai si c'est fait. */
export function copierParUnChamp(texte: string): boolean {
  if (typeof document === 'undefined' || typeof document.execCommand !== 'function') return false;
  const champ = document.createElement('textarea');
  champ.value = texte;
  champ.setAttribute('readonly', '');
  champ.setAttribute('aria-hidden', 'true');
  champ.style.position = 'fixed';
  champ.style.opacity = '0';
  champ.style.pointerEvents = 'none';
  const avant = document.activeElement as HTMLElement | null;
  document.body.appendChild(champ);
  try {
    champ.select();
    return document.execCommand('copy');
  } catch {
    return false;
  } finally {
    champ.remove();
    avant?.focus?.({ preventScroll: true });
  }
}

/** Copie un texte dans le presse-papiers (jamais journalisé) : celui du navigateur, sinon le repli ; rend vrai si c'est
 * fait. */
export async function copier(
  texte: string,
  presse: Pick<Clipboard, 'writeText'> | null | undefined = globalThis.navigator?.clipboard,
  repli: (texte: string) => boolean = copierParUnChamp,
): Promise<boolean> {
  if (presse) {
    try {
      await presse.writeText(texte);
      return true;
    } catch {
      // Refusé (permission de la page) : le repli.
    }
  }
  return repli(texte);
}

/** Taodbox : Échap (ou B) dans la vue des serveurs ramène à la grille — sauf si une fenêtre maison est ouverte (elle se
 * ferme d'abord). */
export function echapQuitteLesServeurs(touche: string, vueServeurs: boolean, fenetreOuverte: boolean): boolean {
  return touche === 'Escape' && vueServeurs && !fenetreOuverte;
}
