// 🧩 Les mods d'un jeu Switch (✅ Seb 26/11) : le nombre de mods vu en dernier, pour le détail de « 🎯 Triches et mods »
// dans « Gérer le jeu » — toujours PAR PROFIL (jamais les mods d'un autre profil). TM1 (16/12) : l'adresse de la page et
// le retour du focus sont ceux de la page « 🎯 Triches et mods » (`$lib/mods/pageTriches`).
import { api } from '$lib/api';
import { etat } from '$lib/etat.svelte';

const nombres = new Map<string, number>();
const cleDe = (profil: string | null, jeu: number) => `${profil ?? ''}:${jeu}`;
const profilOuvert = () => etat.profilOuvert?.id ?? null;

/** Noté à chaque lecture de la liste (par la bande ou la page), pour le profil qui l'a lue. */
export function noterNombreDeMods(profil: string | null, jeu: number, n: number) {
  nombres.set(cleDe(profil, jeu), n);
}

/** Le nombre vu en dernier par CE profil, tout de suite (`undefined` : pas encore lu). */
export function nombreDeModsVu(jeu: number): number | undefined {
  return nombres.get(cleDe(profilOuvert(), jeu));
}

/** Le nombre de mods d'un jeu : celui vu en dernier par CE profil, sinon la liste lue (et notée pour la fois suivante).
 * `null` : pas connu (Firehouse injoignable, profil changé pendant la lecture) ; 0 : aucun mod. */
export async function nombreDeModsSwitch(jeu: number): Promise<number | null> {
  const profil = profilOuvert();
  const vu = nombres.get(cleDe(profil, jeu));
  if (vu !== undefined) return vu;
  const l = await Promise.resolve()
    .then(() => api.modsSwitchLister(jeu))
    .catch(() => null);
  // Le profil a changé pendant la lecture : rien n'est gardé ni dit.
  if (!l || profilOuvert() !== profil || l.etat === 'injoignable') return null;
  const n = l.etat === 'rien' ? 0 : l.mods.length;
  noterNombreDeMods(profil, jeu, n);
  return n;
}
