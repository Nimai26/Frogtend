<script lang="ts">
  // Triches et mods d'un jeu (lot 8). Décision de Seb (02/10) : Frogtend ne télécharge pas lui-même les bases de
  // triche ni les listes de mods ; Firehouse les fournit, jeu par jeu (contrat 13). Frogtend pose un fichier de codes
  // dans le dossier du profil de l'émulateur, sur demande ; les mods et tables Cheat Engine s'ouvrent dans le
  // navigateur, avec une copie du jeu PROPOSÉE avant de modder.
  import { proposerCopieAvantMod } from '$lib/mods/copieAvantMod';
  import { tableCeAffichee } from '$lib/mods/tableCe';
  import { page } from '$app/state';
  import { api, taille, type TrichesJeu } from '$lib/api';
  import { pourLeJeu } from '$lib/emulateurs/choix';
  import { proposerOutils } from '$lib/emulateurs/outils.svelte';
  import { installerParFirehouse } from '$lib/emulateurs/assistant.svelte';
  import { confirmer, toast } from '$lib/dialogues/fenetres.svelte';
  import { motifDuRefus } from '$lib/dialogues/messages';
  import { etat } from '$lib/etat.svelte';
  import { tele } from '$lib/ludotheque/telechargements.svelte';
  import { goto } from '$app/navigation';
  import { adressePageModsPc, retenirRetourMods } from '$lib/contenus/pageMods';
  import { jeuPcSansEmulateur, modsPcPossibles, partie } from '$lib/ludotheque/jeu.svelte';
  import { brancherCheatEngine, messageBranchement, redemanderSansSauvegarde } from '$lib/mods/cheatengine';

  const id = $derived(Number(page.url.searchParams.get('jeu')));
  const jeu = $derived(tele.jeux[id]);
  let t = $state<TrichesJeu | null>(null);
  let erreur = $state<string | null>(null);

  $effect(() => {
    const n = id;
    t = null;
    erreur = null;
    api.jeuTriches(n).then((r) => (t = r)).catch((e) => (erreur = motifDuRefus(e)));
  });

  /** L'émulateur de ce jeu sur ce PC (et son identifiant Frogtend, pour ne montrer que ses codes). */
  const emulateur = $derived(jeu ? pourLeJeu(etat.pc.emulateurs, etat.pc.emulateursJeux, jeu.plateforme, id) : null);
  let idEmulateur = $state<string | null>(null);
  $effect(() => {
    const prog = emulateur?.programme?.toLowerCase();
    idEmulateur = null;
    if (prog) api.emulateursInstalles().then((l) => (idEmulateur = l.find((e) => e.programme.toLowerCase() === prog)?.id ?? null)).catch(() => {});
  });
  /** Cheat Engine sur ce PC (fourni par Firehouse, id « cheatengine »). */
  let cheatEngine = $state<string | null>(null);
  async function chercherCheatEngine() {
    const l = await api.emulateursInstalles().catch(() => []);
    cheatEngine = l.find((e) => e.id === 'cheatengine')?.programme ?? null;
  }
  $effect(() => {
    chercherCheatEngine();
  });

  /** Un lancement de Cheat Engine en route (risque, « 🛟 Tes parties d'abord… ») : ses boutons sont grisés, un second
   * clic ne relance rien (revue 07/12, U1). */
  let occupe = $state(false);

  async function lancerCheatEngine(brancher = false) {
    if (occupe) return;
    occupe = true;
    try {
      if (!cheatEngine) {
        // La même fenêtre que celle du démarrage (Seb, 08/12) : les outils, leur taille, leur dossier, un oui. Si Firehouse
        // ne décrit pas le paquet (taille absente…), l'ancienne installation reste possible d'ici (dossier demandé).
        const decrit = await Promise.resolve()
          .then(() => api.outilPaquet('cheatengine'))
          .catch(() => null);
        if (decrit) {
          await proposerOutils();
          await chercherCheatEngine();
        } else {
          cheatEngine = (await installerParFirehouse('cheatengine', 'Cheat Engine', true))?.programme ?? null;
        }
        if (!cheatEngine) return;
      }
      if (brancher) {
        // Le risque, puis les parties du jeu à l'abri AVANT de brancher (sacrées), comme pour le trainer.
        await brancherCheatEngine(id, jeu?.plateforme === 'Windows', cheatEngine, false);
        sansSauvegarde = await api.cheatengineSansSauvegardeLu(id).catch(() => false);
        return;
      }
      const issue = await api.cheatengineLancer(cheatEngine, undefined, false, false);
      const m = messageBranchement(issue, false);
      toast(m.texte, m.type);
    } catch (e) {
      toast(`Impossible de lancer Cheat Engine : ${motifDuRefus(e)}`, 'erreur');
    } finally {
      occupe = false;
    }
  }

  /** 🛟 La réponse « brancher quand même sans sauvegarde » retenue pour ce jeu : elle se défait ici (U4). */
  let sansSauvegarde = $state(false);
  $effect(() => {
    const n = id;
    sansSauvegarde = false;
    api.cheatengineSansSauvegardeLu(n).then((r) => (sansSauvegarde = r)).catch(() => {});
  });
  async function redemander() {
    if (occupe) return;
    occupe = true;
    try {
      if (await redemanderSansSauvegarde(id)) sansSauvegarde = false;
    } finally {
      occupe = false;
    }
  }

  const codes = $derived((t?.codes ?? []).filter((c) => !idEmulateur || c.emulateur === idEmulateur));

  async function poser(c: TrichesJeu['codes'][number]) {
    if (!emulateur) return;
    const oui = await confirmer(`🎯 Ajouter « ${c.titre} » ?`, {
      message: [
        `${c.nb_codes ?? '?'} code(s), format ${c.format}${c.source ? `, source : ${c.source}` : ''}.`,
        c.confiance !== undefined && c.confiance < 1
          ? `⚠ Trouvé par ${c.correspondance === 'titre' ? 'le titre' : c.correspondance} (${Math.round(c.confiance * 100)} %) : les codes peuvent viser une autre région du jeu.${c.emulateur === 'retroarch' ? '' : ' Le fichier garde le nom de la base : charge-le toi-même dans le menu de l’émulateur.'}`
          : '',
        `Le fichier ira dans le dossier de TON profil pour ${emulateur.nom || 'l’émulateur'} ; un fichier différent déjà là est gardé à côté.`,
        c.emulateur === 'retroarch'
          ? 'Pendant la partie, ouvre le menu de Frogtend (bouton Xbox, ou Affichage + RB tenus) ▸ 🎯 Triches : ta partie est gardée à côté avant la première. Pas avec les succès en mode « hardcore ».'
          : 'Les codes s’activent ensuite dans le menu de l’émulateur.',
      ]
        .filter(Boolean)
        .join('\n'),
      libelleValider: '🎯 Ajouter',
    });
    if (!oui) return;
    try {
      const ou = await api.tricheInstaller(id, c.cle, emulateur.programme, emulateur.ligne);
      toast(`✅ Codes ajoutés : ${ou}`);
    } catch (e) {
      toast(`Impossible : ${motifDuRefus(e)}`, 'erreur');
    }
  }

  /** Avant d'aller chercher un mod : proposer une copie du jeu (pas obligatoire, avec un avertissement). */
  async function avantDeModder(pageMod: string | undefined) {
    if (!pageMod) return;
    if (!(await proposerCopieAvantMod(id))) return;
    await ouvrirPage(pageMod);
  }

  async function ouvrirPage(u: string | undefined) {
    if (!u || !/^https?:\/\//.test(u)) return;
    try {
      const { openUrl } = await import('@tauri-apps/plugin-opener');
      await openUrl(u);
    } catch (e) {
      toast(`Impossible d’ouvrir la page : ${motifDuRefus(e)}`, 'erreur');
    }
  }
</script>

<div class="triches">
  <header>
    <h1>🎯 Triches et mods{jeu ? ` — ${jeu.titre}` : ''}</h1>
    <p class="muted">Fournis par Firehouse, jeu par jeu. Rien n’est installé sans ton accord.</p>
  </header>

  {#if erreur}
    <p class="muted">⚠ {erreur}</p>
  {:else if !t}
    <p class="muted">Chargement…</p>
  {:else if !t.codes.length && !t.cheat_engine.length && !t.mods.length && !t.page_mods}
    <p class="muted">Firehouse ne connaît encore ni codes ni mods pour ce jeu.</p>
    {#if t.note}<p class="muted">ℹ {t.note}</p>{/if}
    <button class="btn petit" onclick={() => lancerCheatEngine()} disabled={occupe}>{cheatEngine ? '🧰 Lancer Cheat Engine' : '⬇ Installer Cheat Engine'}</button>
    {#if cheatEngine && partie.enJeu === id}
      <button class="btn petit primary" onclick={() => lancerCheatEngine(true)} disabled={occupe}>🧰 Brancher Cheat Engine sur le jeu</button>
    {/if}
    {#if sansSauvegarde}
      <button class="btn petit" data-action="cheatengine-sans-sauvegarde" onclick={redemander} disabled={occupe}>🛟 Me redemander pour les sauvegardes</button>
    {/if}
  {:else}
    {#if t.note}<p class="muted">ℹ {t.note}</p>{/if}
    <section class="cx-block">
      <h2>Codes de triche{emulateur ? ` (${emulateur.nom || 'émulateur'})` : ''}</h2>
      {#if !emulateur}
        <p class="muted">Ce jeu ne passe pas par un émulateur : pas de codes ici (voir Cheat Engine).</p>
      {:else if !codes.length}
        <p class="muted">Aucun code pour cet émulateur.</p>
      {:else}
        <ul>
          {#each codes as c (c.cle)}
            <li>
              <span><strong>{c.titre}</strong> <span class="muted">{c.nb_codes ?? '?'} code(s) · {c.source ?? ''}</span></span>
              <button class="btn petit" onclick={() => poser(c)}>🎯 Ajouter</button>
            </li>
          {/each}
        </ul>
      {/if}
    </section>

    <section class="cx-block">
      <h2>Cheat Engine</h2>
      <p class="muted">Pour les jeux PC : modifier des valeurs en mémoire. Fourni par Firehouse, sans logiciels en plus ; chaque profil garde ses réglages.</p>
      {#if t.en_ligne && jeuPcSansEmulateur(id)}
        {@const enLigne = ({ true: 'oui', limited: 'en partie', false: 'non' } as Record<string, string>)[t.en_ligne.online ?? ''] ?? 'inconnu'}
        <p>
          {#if t.en_ligne.anticheat}
            <span class="tag warn">🛡 Anti-triche : {t.en_ligne.anticheat} — Cheat Engine n’est pas permis sur ce jeu</span>
          {:else}
            <span class="tag">🛡 Anti-triche : inconnu</span>
          {/if}
          <span class="tag {enLigne === 'oui' || enLigne === 'en partie' ? 'warn' : ''}">🌐 Jeu en ligne : {enLigne}</span>
          {#if t.en_ligne.source === 'pcgamingwiki'}<span class="muted">(source : PCGamingWiki)</span>{/if}
        </p>
      {/if}
      <button class="btn petit" onclick={() => lancerCheatEngine()} disabled={occupe}>{cheatEngine ? '🧰 Lancer Cheat Engine' : '⬇ Installer Cheat Engine'}</button>
      {#if cheatEngine && partie.enJeu === id}
        <button class="btn petit primary" onclick={() => lancerCheatEngine(true)} disabled={occupe}>🧰 Brancher Cheat Engine sur le jeu</button>
      {/if}
      {#if sansSauvegarde}
        <button class="btn petit" data-action="cheatengine-sans-sauvegarde" onclick={redemander} disabled={occupe}>🛟 Me redemander pour les sauvegardes</button>
      {/if}
    </section>

    {#if t.cheat_engine.length}
      <section class="cx-block">
        <h2>Tables Cheat Engine</h2>
        <ul>
          {#each t.cheat_engine.map(tableCeAffichee) as ce, i (i)}
            <li>
              <span><strong>{ce.titre}</strong> <span class="muted">{[ce.version, ce.origine].filter(Boolean).join(' · ')}</span></span>
              <button class="btn petit" onclick={() => ouvrirPage(ce.page ?? undefined)} disabled={!ce.page}>🌐 Voir</button>
            </li>
          {/each}
        </ul>
      </section>
    {/if}

    {#if t.mods.length || t.page_mods}
      <section class="cx-block">
        <h2>Mods</h2>
        {#if t.page_mods}
          <p><button class="btn petit" onclick={() => avantDeModder(t?.page_mods ?? undefined)}>🌐 Page des mods et correctifs (PCGamingWiki…)</button></p>
        {/if}
        <!-- Un seul écran pour voir, installer et retirer les mods (contrat 1.19) : la page des mods du jeu (M2a), pour un
             jeu PC lancé sans émulateur, hors boutique ou d'une boutique que le cœur accepte. -->
        <p>
          {t.mods.length} mod(s) connu(s) pour ce jeu.
          {#if modsPcPossibles(id)}
            <!-- Au retour, le focus revient sur « 🧩 Gérer les mods » de la fiche (comme depuis la fiche). -->
            <button class="btn" onclick={() => (retenirRetourMods(id), goto(adressePageModsPc(id, jeu?.titre ?? '', false)))}>🧩 Voir, installer ou retirer les mods</button>
          {:else if jeuPcSansEmulateur(id)}
            <span class="muted">Frogtend ne sait pas encore poser de mods dans les jeux de cette boutique.</span>
          {:else if tele.jeux[id]?.installation}
            <span class="muted">Les mods de jeux PC ne s’installent pas dans un jeu lancé par un émulateur.</span>
          {:else}
            <span class="muted">Installe d’abord le jeu pour y ajouter des mods.</span>
          {/if}
        </p>
      </section>
    {/if}
  {/if}
  <button class="btn retour" onclick={() => history.back()}>← Retour</button>
</div>

<style>
  .triches {
    display: grid;
    gap: calc(14 * var(--u));
    padding: calc(20 * var(--u));
    max-width: calc(900 * var(--u));
    margin: 0 auto;
    width: 100%;
    box-sizing: border-box;
    align-content: start;
    overflow: auto;
    height: 100%;
  }
  h1,
  h2 {
    margin: 0;
  }
  header p {
    margin: calc(4 * var(--u)) 0 0;
  }
  ul {
    list-style: none;
    margin: calc(8 * var(--u)) 0 0;
    padding: 0;
    display: grid;
    gap: calc(8 * var(--u));
  }
  li {
    display: flex;
    gap: calc(10 * var(--u));
    align-items: center;
    justify-content: space-between;
  }
  .retour {
    justify-self: start;
  }
</style>
