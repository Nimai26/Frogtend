// 🛡 Le bandeau d'un jeu à anti-triche en tête de la page Mods (Seb, 08/12) : la phrase fabriquée par le cœur
// (`mods_risque`), lue à l'ouverture sans retenir la liste, jamais celle d'un autre jeu ou d'un autre profil.
import { api, type RisqueTriche } from '$lib/api';

export class BandeauAntiTriche {
  /** `undefined` : le cœur n'a pas (encore) répondu, ou en erreur ; `null` : il a répondu « aucun ». */
  coeur = $state<string | null | undefined>(undefined);
  #lecture = 0;

  /** Relit pour le jeu `jeu` (`ok` faux : les mods n'y sont pas possibles, rien n'est lu). Une réponse arrivée après
   * une lecture plus récente (autre jeu, autre profil) est ignorée. */
  lire(jeu: number, ok: boolean, risque: (id: number) => Promise<RisqueTriche> = (id) => api.modsRisque(id)) {
    const n = ++this.#lecture;
    this.coeur = undefined;
    if (!ok || !Number.isFinite(jeu) || jeu <= 0) return;
    Promise.resolve()
      .then(() => risque(jeu))
      .then((r) => {
        if (n === this.#lecture) this.coeur = r.anti_triche_texte?.trim() || null;
      })
      .catch(() => {});
  }

  /** La phrase à montrer : celle du cœur ; la phrase du savoir (`repli`) SEULEMENT quand le cœur n'a pas répondu (pas
   * encore lu, ou en erreur) ; le cœur qui a répondu « aucun » : rien. */
  texte(repli: string | null): string | null {
    return this.coeur === undefined ? repli : this.coeur;
  }
}
