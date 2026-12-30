// 0.281.0 (Seb 26/12) : le bloc Epic de 🛒 Boutiques (src/routes/boutiques/+page.svelte), lu dans le source : un seul
// état et sa phrase (une seule région annoncée), le bouton « 🔑 Confirmer mon compte Epic » à la place de « Se connecter »
// dans l'état « à confirmer » (sans « Changer de compte »), aria-disabled au lieu de disabled, la phrase juste de la case.
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, it } from 'vitest';

const PAGE = readFileSync(resolve(process.cwd(), 'src/routes/boutiques/+page.svelte'), 'utf8').replace(/\r\n/g, '\n');
// 0.287.0 : la carte d'Epic (une carte par boutique), jusqu'à la fin de sa section.
const debut = PAGE.indexOf('<h2 id="boutique-epic">🎁 Epic Games</h2>');
const BLOC = PAGE.slice(debut, PAGE.indexOf('</section>', debut));
const lignes = BLOC.split('\n').map((l) => l.trim());

describe('le bloc Epic de 🛒 Boutiques', () => {
  it('0.287.0 : une carte par boutique, dans l’ordre Epic, PS Plus, Amazon, Steam, GOG', () => {
    expect(debut).toBeGreaterThan(0);
    const places = ['boutique-epic', 'boutique-psplus', '<BlocAmazonLuna />', 'boutique-steam', 'boutique-gog', '🎮 Mes jeux installés'].map((r) => PAGE.indexOf(r));
    expect(places.every((p, i) => p > 0 && (i === 0 || p > places[i - 1])), JSON.stringify(places)).toBe(true);
    expect(PAGE).not.toContain('class="tete psplus"');
    // La date de la liste et les pannes : sous l'en-tête de la page, pas dans la carte d'Epic.
    expect(BLOC).not.toContain('listeDu');
    expect(PAGE.indexOf('{#if listeDu}')).toBeLessThan(PAGE.indexOf('</header>'));
    // GOG : le jeu offert, « Récupérer » et sa case avant la liste des comptes.
    const gog = PAGE.slice(PAGE.indexOf('boutique-gog'));
    expect(gog.indexOf('🎁 Jeu offert du moment')).toBeLessThan(gog.indexOf('aria-label="Mes comptes GOG"'));
    expect(gog.indexOf('offreGog as o')).toBeLessThan(gog.indexOf('aria-label="Mes comptes GOG"'));
    expect(PAGE).not.toMatch(/\sdisabled=/);
  });

  it('un état calculé par etatEpicDuProfil, et ses trois branches dans l’ordre', () => {
    expect(PAGE).toContain('const etatEpic = $derived(etatEpicDuProfil());');
    expect(PAGE).toContain('const alerteEpic = $derived(etatEpic.phrase);');
    const connecte = BLOC.indexOf("{#if etatEpic.etat === 'connecte'}");
    const confirmer = BLOC.indexOf("{:else if etatEpic.etat === 'a_confirmer'}");
    const sinon = BLOC.indexOf('{:else}', confirmer);
    const fin = BLOC.indexOf('{/if}', sinon);
    expect(connecte >= 0 && connecte < confirmer && confirmer < sinon && sinon < fin).toBe(true);
    const brancheConfirmer = BLOC.slice(confirmer, sinon);
    expect(brancheConfirmer).toContain(
      '<button class="btn primary" bind:this={boutonConfirmerEpic} aria-disabled={epicOccupe} onclick={siEpicInoccupe(confirmerCompteEpic)}>🔑 Confirmer mon compte Epic</button>',
    );
    expect(brancheConfirmer).toContain('<span class="tag warn">🔑 Epic demande une confirmation</span>');
    // « Changer de compte » n'est que dans la branche « connecté » ; « Se connecter » que dans la dernière.
    expect(BLOC.slice(connecte, confirmer)).toContain('>Changer de compte</button>');
    expect(brancheConfirmer).not.toContain('>Changer de compte</button>');
    expect(brancheConfirmer).not.toContain('Se connecter à Epic');
    expect(brancheConfirmer).not.toContain('meReconnecter');
    expect(BLOC.slice(sinon, fin)).toContain('🔑 Se connecter à Epic');
    // I1 : les trois boutons de connexion attendent pendant une obtention, une vérification ou « Me reconnecter ».
    expect(BLOC).toContain('<button class="btn petit" bind:this={boutonChangerEpic} aria-disabled={epicOccupe} onclick={siEpicInoccupe(connexionEpic)}>Changer de compte</button>');
    expect(BLOC).toContain('<button class="btn" bind:this={boutonConnecterEpic} aria-disabled={epicOccupe} onclick={siEpicInoccupe(connexionEpic)}>🔑 Se connecter à Epic</button>');
    // 0.282.0 : et pendant la confirmation automatique.
    expect(PAGE).toContain('const epicOccupe = $derived(epicAttend || obtentionEnCours || verificationEpic || confirmationEpic);');
    expect(PAGE).toContain('const confirmationEpic = $derived(confirmationEpicEnCoursDuProfil());');
    expect(PAGE).toContain('if (!epicOccupe) void f();');
    expect(BLOC).not.toContain('siEpicLibre(connexionEpic)');
  });

  it('une seule ligne annoncée (role=status), toujours présente, et plus de seconde ligne de suspension pour Epic', () => {
    expect(BLOC.match(/role="status"/g)?.length).toBe(1);
    expect(BLOC).toContain('<span role="status">{ligneEpic}</span>');
    // m2 : jamais créée dans un {#if} (seul son contenu change).
    const avant = BLOC.slice(0, BLOC.indexOf('<span role="status">'));
    expect(avant.lastIndexOf('{#if') < avant.lastIndexOf('{/if}')).toBe(true);
    expect(PAGE).toContain("const ligneEpic = $derived(attenteEpic ?? alerteEpic ?? '');");
    expect(PAGE).toContain('const attenteEpic = $derived(confirmationEpic ? PHRASE_CONFIRMATION_EPIC_EN_COURS : phraseAttenteEpic(verificationEpic, titreEnAttente));');
    expect(BLOC).not.toContain("phraseSuspendu('epic')");
    // « Me reconnecter » hors de la région annoncée.
    const statut = lignes.find((l) => l.includes('role="status"'))!;
    expect(statut).not.toContain('Me reconnecter');
  });

  it('aria-disabled, jamais disabled, sur « Tout obtenir » et « Obtenir » ; un gardien empêche le clic', () => {
    expect(BLOC).not.toMatch(/\sdisabled=/);
    expect(BLOC).toContain('onclick={siEpicLibre(siObtentionLibre(siPasDeConfirmation(() => obtenirTout(false))))} aria-disabled={epicAttend || obtentionEnCours || confirmationEpic}>🎁 Tout obtenir</button>');
    expect(BLOC).toContain('data-obtenir onclick={(e) => siObtentionLibre(siPasDeConfirmation(() => obtenirPuisFocus(j, e.currentTarget)))()} aria-disabled={obtentionEnCours || confirmationEpic}>');
    // m5 : le focus perdu avec « Obtenir » (devenu « ✅ Dans ta bibliothèque ») va au suivant, sinon sur « Tout obtenir ».
    expect(PAGE).toContain('(apres[Math.max(i, 0)] ?? boutonToutEpic)?.focus();');
    // 0.282.0 : « Me reconnecter » attend aussi la confirmation automatique.
    expect(BLOC).toContain('aria-disabled={epicAttend || confirmationEpic} onclick={siPasDeConfirmation(meReconnecter)}>');
    expect(PAGE).toContain('if (!confirmationEpic) void f();');
    expect(PAGE).toContain('if (gratuits.enCours === null && !gratuits.toutEpic) void f();');
    expect(PAGE).toContain('const obtentionEnCours = $derived(gratuits.enCours !== null || gratuits.toutEpic);');
    // L'attente de la vérification se voit sur le bouton du jeu qui attend.
    expect(BLOC).toContain("{gratuits.enCours === j.slug ? (verificationEpic ? '⏳ Vérification du compte…' : 'En cours…') : '🎁 Obtenir'}");
  });

  it('le focus suit le bouton qui remplace celui qui disparaît ; rien sur onfocus ; pas de modale native ; aucune couleur en dur', () => {
    expect(PAGE).toContain('$effect.pre(() => {');
    expect(PAGE).toContain('if (!actif.isConnected) [boutonChangerEpic, boutonConfirmerEpic, boutonConnecterEpic].find((b) => b?.isConnected)?.focus();');
    // m3 : après « Me reconnecter », « Confirmer » compte aussi.
    expect(PAGE).toContain('void tick().then(() => [boutonChangerEpic, boutonConfirmerEpic, boutonConnecterEpic].find((b) => b?.isConnected)?.focus());');
    expect(PAGE).not.toMatch(/\bonfocus(in)?=/i);
    expect(PAGE).not.toMatch(/\b(alert|window\.confirm|prompt)\(/);
    expect(BLOC).not.toMatch(/#[0-9a-f]{3,8}\b|rgb\(|hsl\(/i);
  });

  it('la case « tout seul » dit vrai : 0.282.0, elle couvre aussi la confirmation du compte ; la phrase fausse a disparu', () => {
    expect(BLOC).toContain(
      'Les obtenir tout seul (une fois par jour, quand Frogtend est ouvert ; jamais pendant une partie ni dans Taodbox). Si Epic demande de confirmer ton compte, Frogtend le fait aussi tout seul, sans mot de passe ; s’il n’y arrive pas, il te le dit. Si ta connexion expire, aucune page ne s’affiche toute seule.',
    );
    expect(BLOC).not.toContain('Frogtend te le dit ici');
    expect(BLOC).not.toContain('Cette case couvre aussi la confirmation');
    expect(BLOC).not.toContain('Si Epic demande une vérification, sa page s’ouvre');
    expect(BLOC.toLowerCase()).not.toContain('session');
  });

  it('à l’ouverture de la page : la vérification, puis « Se souvenir de moi » si le compte est vu déconnecté (jamais le relevé)', () => {
    // La lecture passe la garde « occupé » du cœur (programme = vrai).
    expect(PAGE).toContain('void verifierEpic().then(() => lireConfirmableEpic(true));');
    expect(PAGE).not.toContain('Releve');
    expect(PAGE).not.toContain('gratuitsConfirmerEpic');
  });

  it('0.282.0 : la réussite de la confirmation automatique, une ligne discrète (sans région annoncée), connecté et sans alerte', () => {
    expect(PAGE).toContain("const reussiteEpic = $derived(etatEpic.etat === 'connecte' && !alerteEpic ? reussiteConfirmationEpicDuProfil() : null);");
    const l = lignes.find((x) => x.includes('{reussiteEpic}'))!;
    expect(l).toBe('{#if reussiteEpic}<p class="muted">{reussiteEpic}</p>{/if}');
    expect(BLOC.indexOf('{#if reussiteEpic}')).toBeGreaterThan(BLOC.indexOf('<div class="ligne-epic"'));
  });
});
