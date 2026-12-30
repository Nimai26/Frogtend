// 0.287.0 (Seb 29/12 « même version stp ») : les boutiques au canapé (/taodbox/boutiques), une carte par boutique ;
// jamais de connexion au canapé ; une page de boutique demandée depuis Taodbox n'est jamais montrée (le cœur la ferme)
// et le message dit de finir au bureau.
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api', () => ({ api: {} }));
vi.mock('$lib/etat.svelte', () => ({ etat: { profilOuvert: null, profil: { gratuits: {} } }, reglerProfil: async () => {} }));
vi.mock('$lib/dialogues/fenetres.svelte', () => ({ toast: () => {}, confirmer: async () => false, fermerToast: () => {} }));
const { MESSAGE_FINIR_AU_BUREAU, messageConnexionAuBureau, texteEchecClic } = await import('./gratuits.svelte');

const lire = (f: string) => readFileSync(resolve(process.cwd(), f), 'utf8').replace(/\r\n/g, '\n');
const CANAPE = lire('src/routes/taodbox/boutiques/+page.svelte');
const BARRE = lire('src/routes/taodbox/+page.svelte');

describe('🛒 Boutiques au canapé', () => {
  it('une carte par boutique, dans l’ordre du bureau (Epic, PS Plus, Amazon Prime, GOG)', () => {
    const places = ['canape-epic', 'canape-psplus', 'canape-prime', 'canape-gog'].map((id) => CANAPE.indexOf(`id="${id}"`));
    expect(places.every((p, i) => p > 0 && (i === 0 || p > places[i - 1])), JSON.stringify(places)).toBe(true);
  });

  it('aucune connexion au canapé : ni bouton de connexion, ni « Changer de compte »', () => {
    for (const interdit of ['connexionEpic', 'connexionPlaystation', 'connexionGog', 'connexionLuna', 'confirmerCompteEpic', 'Changer de compte']) {
      expect(CANAPE, interdit).not.toMatch(new RegExp(`\b${interdit}\b`));
    }
    expect(CANAPE).toContain('depuis le bureau');
  });

  it('aria-disabled, jamais disabled ; chaque action a son gardien', () => {
    expect(CANAPE).not.toMatch(/\sdisabled=/);
    expect(CANAPE).toContain('onclick={() => !epicOccupe && obtenirTout(false)}');
    expect(CANAPE).toContain('onclick={(e) => !epicOccupe && obtenirPuisSelection(j, e.currentTarget)}');
    expect(CANAPE).toContain("onclick={() => gratuits.boutique === null && !gogOccupe() && recuperer('gog', false)}");
  });

  it('les cases « tout seul » d’Epic et de GOG se règlent à la manette (réglages au canapé)', () => {
    expect(CANAPE).toContain("reglerToutSeul('epic', e.currentTarget.checked)");
    expect(CANAPE).toContain("reglerToutSeul('gog', e.currentTarget.checked)");
  });

  it('la barre de Taodbox ouvre la page ; les offres Prime y sont une carte ; B revient', () => {
    expect(BARRE).toContain("void goto('/taodbox/boutiques');");
    expect(BARRE).toContain('data-luna onclick={ouvrirOffresLuna}>🛒 Boutiques</button>');
    expect(CANAPE).toContain("void goto('/taodbox/luna');");
    expect(CANAPE).toContain("if (e.key !== 'Escape' || fenetreOuverte()) return;");
    expect(CANAPE).toContain("retenirRetourLuna('taodbox');");
  });

  it('un refus « taodbox » du cœur se dit en clair : finir au bureau', () => {
    expect(texteEchecClic('passage-reporte:taodbox')).toEqual({ texte: MESSAGE_FINIR_AU_BUREAU, ton: 'alerte' });
    expect(MESSAGE_FINIR_AU_BUREAU).toContain('bureau');
    // Relecture 0.287.0 : jamais « rien n'a été pris » (un jeu a pu être ajouté avant), ni « connexion » (un délai dépassé).
    expect(MESSAGE_FINIR_AU_BUREAU).not.toMatch(/rien n.a été pris|connexion/);
    expect(messageConnexionAuBureau('PlayStation')).toBe('🔑 Connecte-toi à PlayStation depuis le bureau (page 🛒 Boutiques), puis réessaie.');
    expect(texteEchecClic('passage-reporte:partie').ton).toBe('erreur');
    expect(texteEchecClic('réseau coupé')).toEqual({ texte: 'Impossible : réseau coupé', ton: 'erreur' });
  });

  it('m5 : « Obtenir » réussi (devenu « ✅ Dans ta bibliothèque ») : la sélection va au suivant ou sur « Tout obtenir », par selectionner()', () => {
    expect(CANAPE).toMatch(/data-obtenir[^>]*onclick=\{\(e\) => !epicOccupe && obtenirPuisSelection\(j, e\.currentTarget\)\}/);
    expect(CANAPE).toContain('bind:this={boutonToutEpic}');
    expect(CANAPE).toContain('<div class="grille" bind:this={grilleEpic}>');
    expect(CANAPE).toContain('selectionner(apres[Math.max(i, 0)] ?? boutonToutEpic);');
    expect(CANAPE).not.toMatch(/onfocus/);
  });
});
