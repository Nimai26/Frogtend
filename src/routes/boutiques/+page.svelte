<script lang="ts">
  // « Mes boutiques » (lot 9) : les jeux possédés sur les comptes de la personne (Steam d'abord). Ils restent dans son
  // Frogtend et ne remontent jamais dans Firehouse. Jouer et installer passent par la boutique elle-même.
  import { onMount, tick, untrack } from 'svelte';
  import { adresseImageBoutique, adresseImageParUrl, adresseJaquetteOffre, duree, type JeuBoutique, type OffreGratuite } from '$lib/api';
  import { galaxy, importerGalaxy, lireGalaxy, nomPlateforme, ouvrirDansGalaxy } from '$lib/boutiques/galaxy.svelte';
  import {
    confirmationEpicEnCoursDuProfil,
    confirmerCompteEpic,
    connexionEpic,
    etatEpicDuProfil,
    lireConfirmableEpic,
    phraseAttenteEpic,
    PHRASE_CONFIRMATION_EPIC_EN_COURS,
    PHRASE_EPIC_NON_RETENUE,
    reussiteConfirmationEpicDuProfil,
    verificationEpicEnCoursDuProfil,
    reconnecterEpic,
    reconnexionEpicEnCours,
    verifierEpic,
    connexionPlaystation,
    gratuits,
    lireGratuits,
    jeuxDuMoisPsPlus,
    offresEpicAVenir,
    offresGog,
    phraseDateOffre,
    phraseListeDu,
    phraseListeEpic,
    psplusDansBibliotheque,
    gogDansBibliotheque,
    resteAObtenir,
    sourcesEnPanne,
    obtenir,
    obtenirTout,
    recolterPsPlus,
    phraseSuspendu,
    reglerToutSeul,
    recuperer,
  } from '$lib/boutiques/gratuits.svelte';
  // 0.286.0 (contrat 1.81) : la liste de Firehouse, gardée pour le profil (Epic à venir, PS Plus, GOG).
  const offresVues = $derived(gratuits.offres?.offres ?? []);
  const aVenirEpic = $derived(offresEpicAVenir(offresVues));
  const moisPsPlus = $derived(jeuxDuMoisPsPlus(offresVues));
  const offreGog = $derived(offresGog(offresVues));
  const listeDu = $derived(phraseListeDu(gratuits.offres));
  const pannes = $derived(sourcesEnPanne(gratuits.offres));
  const sansJeuEpic = $derived(phraseListeEpic(gratuits.liste.length, gratuits.offres, gratuits.erreurListe));
  import BlocAmazonLuna from '$lib/boutiques/BlocAmazonLuna.svelte';
  import { etat, reglerProfil } from '$lib/etat.svelte';
  import { connecteASteam, connexionSteam, connexionSteamExpiree, importerSteam, importSteamEnCours, libelleCompteSecours, lireSteam, mettreAJourSteam, oublierSteam, ouvrirDansSteam, steam } from '$lib/boutiques/steam.svelte';
  import { boutiquesPc, lireEtatsPc, relireMaintenant } from '$lib/boutiques/boutiques-pc.svelte';
  import { ligneEtat } from '$lib/boutiques/jeu-boutique';
  import {
    ajouterCompteGog,
    connecteAGog,
    connexionGog,
    connexionGogExpiree,
    gog,
    gogOccupe,
    importGogEnCours,
    comptesGogAffiches,
    etatLectureCompteGog,
    ligneCompteGog,
    nombreDeJeux,
    lireGog,
    listeGogPartielle,
    MESSAGE_GALAXY_AUTRE_COMPTE,
    MESSAGE_GOG_PARTIEL,
    mettreAJourGog,
    oublierCompteGog,
  } from '$lib/boutiques/gog.svelte';
  import type { CompteGogEtat } from '$lib/api';

  // Lot C4b : les comptes GOG du profil (celui du navigateur d'abord) ; après un oubli, le focus va à « ➕ Ajouter un
  // compte GOG » (la ligne disparaît).
  // (Seulement ceux du profil ouvert : jamais l'état lu pour un autre profil.)
  const comptesGog = $derived(comptesGogAffiches());
  let boutonAjouterGog = $state<HTMLButtonElement | null>(null);
  async function oublierGog(c: CompteGogEtat, i: number) {
    if (!(await oublierCompteGog(c, i))) return;
    await tick();
    boutonAjouterGog?.focus();
  }

  // Lot LU2b-1 : l'alerte Epic (connexion non retenue, ou expirée) du profil ouvert. Après « Me reconnecter », quand
  // l'alerte disparaît, le focus va au bouton d'Epic encore là (« Changer de compte », sinon « Se connecter à Epic »),
  // comme pour GOG : jamais un focus perdu au clavier ou à la manette.
  // 0.281.0 (Seb 26/12) : UN état (connecté, à confirmer, déconnecté, inconnu) et SA phrase, une seule ligne d'alerte.
  const etatEpic = $derived(etatEpicDuProfil());
  const alerteEpic = $derived(etatEpic.phrase);
  const alerteNonRetenue = $derived(alerteEpic === PHRASE_EPIC_NON_RETENUE);
  let boutonChangerEpic = $state<HTMLButtonElement | null>(null);
  let boutonConnecterEpic = $state<HTMLButtonElement | null>(null);
  let boutonConfirmerEpic = $state<HTMLButtonElement | null>(null);
  let boutonToutEpic = $state<HTMLButtonElement | null>(null);
  let grilleEpic = $state<HTMLElement | null>(null);
  /** m5 (relecture de 0.281.0) : « 🎁 Obtenir » réussi devient « ✅ Dans ta bibliothèque » (une étiquette) : le focus,
   * tombé sur le corps de la page, va sur le « Obtenir » suivant (à la même place), sinon sur « 🎁 Tout obtenir ».
   * Rien ne bouge si le focus est ailleurs (la personne l'a déplacé) ou si le bouton est encore là (échec, attente). */
  async function obtenirPuisFocus(j: (typeof gratuits.liste)[number], bouton: HTMLElement) {
    const avant = [...(grilleEpic?.querySelectorAll<HTMLElement>('[data-obtenir]') ?? [])];
    const i = avant.indexOf(bouton);
    await obtenir(j, false);
    await tick();
    if (bouton.isConnected) return;
    const a = document.activeElement;
    if (a && a !== document.body && a.isConnected) return;
    const apres = [...(grilleEpic?.querySelectorAll<HTMLElement>('[data-obtenir]') ?? [])];
    (apres[Math.max(i, 0)] ?? boutonToutEpic)?.focus();
  }
  // Pas un `$state` : l'effet ne dépend que du booléen `alerteNonRetenue`.
  let focusApresAlerte = false;
  async function meReconnecter() {
    if (reconnexionEpicEnCours()) return;
    focusApresAlerte = true;
    try {
      await reconnecterEpic();
      await tick();
    } finally {
      // L'alerte n'a pas disparu pendant la reconnexion (annulée, refusée, autre profil) : plus de focus à déplacer plus
      // tard, à l'improviste.
      focusApresAlerte = false;
    }
  }
  // Lot LU2b-1 : pendant « Me reconnecter », les boutons d'Epic attendent (aria-disabled : le focus reste au clavier
  // et à la manette).
  const epicAttend = $derived(reconnexionEpicEnCours());
  function siEpicLibre(f: () => unknown) {
    return () => {
      if (!epicAttend) void f();
    };
  }
  // 0.281.0 : un « Obtenir » ou « Tout obtenir » en route : « Tout obtenir » et « Obtenir » attendent (aria-disabled,
  // jamais `disabled` qui ferait perdre le focus au clavier et à la manette).
  const obtentionEnCours = $derived(gratuits.enCours !== null || gratuits.toutEpic);
  function siObtentionLibre(f: () => unknown) {
    return () => {
      if (gratuits.enCours === null && !gratuits.toutEpic) void f();
    };
  }
  // 0.281.0 (I1) : la vérification cachée (30 s au plus) se voit ; pendant elle, une obtention ou « Me reconnecter »,
  // les boutons de connexion d'Epic attendent (« Confirmer », « Se connecter », « Changer de compte » fermeraient la page
  // d'Epic en route).
  const verificationEpic = $derived(verificationEpicEnCoursDuProfil());
  // 0.282.0 : la confirmation automatique du compte (une minute au plus) se voit ; pendant elle, les boutons d'Epic
  // attendent aussi (ils fermeraient sa page cachée).
  const confirmationEpic = $derived(confirmationEpicEnCoursDuProfil());
  const epicOccupe = $derived(epicAttend || obtentionEnCours || verificationEpic || confirmationEpic);
  function siPasDeConfirmation(f: () => unknown) {
    return () => {
      if (!confirmationEpic) void f();
    };
  }
  function siEpicInoccupe(f: () => unknown) {
    return () => {
      if (!epicOccupe) void f();
    };
  }
  // La ligne annoncée : la confirmation automatique ou l'attente de la vérification d'abord (avec le jeu qui attend),
  // sinon l'état d'Epic.
  const titreEnAttente = $derived(gratuits.liste.find((j) => j.slug === gratuits.enCours)?.titre ?? null);
  const attenteEpic = $derived(confirmationEpic ? PHRASE_CONFIRMATION_EPIC_EN_COURS : phraseAttenteEpic(verificationEpic, titreEnAttente));
  // 0.282.0 : la réussite de la confirmation automatique : une ligne discrète (aucun message, pas de région annoncée).
  const reussiteEpic = $derived(etatEpic.etat === 'connecte' && !alerteEpic ? reussiteConfirmationEpicDuProfil() : null);
  const ligneEpic = $derived(attenteEpic ?? alerteEpic ?? '');
  // 0.281.0 : le bouton d'Epic qui avait le focus disparaît (changement d'état) : le focus va au bouton qui le
  // remplace, à la même place de l'en-tête. Lu AVANT la mise à jour de la page (`$effect.pre`), rien sur `onfocus`.
  $effect.pre(() => {
    void etatEpic.etat;
    const actif = untrack(() => [boutonChangerEpic, boutonConfirmerEpic, boutonConnecterEpic].find((b) => b !== null && b === document.activeElement));
    if (!actif) return;
    void tick().then(() => {
      if (!actif.isConnected) [boutonChangerEpic, boutonConfirmerEpic, boutonConnecterEpic].find((b) => b?.isConnected)?.focus();
    });
  });
  $effect(() => {
    if (alerteNonRetenue || !focusApresAlerte) return;
    focusApresAlerte = false;
    void tick().then(() => [boutonChangerEpic, boutonConfirmerEpic, boutonConnecterEpic].find((b) => b?.isConnected)?.focus());
  });

  let filtre = $state('');
  let seulementInstalles = $state(false);
  onMount(() => {
    lireSteam();
    lireGog();
    lireGalaxy();
    lireGratuits();
    // 0.281.0 : un compte vu déconnecté : « Se souvenir de moi » est-il là (« Confirmer mon compte Epic ») ?
    // La lecture passe la garde « occupé » du cœur (programme = vrai) : jamais une page cachée pendant une partie.
    void verifierEpic().then(() => lireConfirmableEpic(true));
    lireEtatsPc();
  });

  // GOG Galaxy : filtre par boutique d'origine. Les jeux Steam y sont masqués par défaut si Steam est importé à part.
  let boutiqueGalaxy = $state<string>('tout');
  const plateformesGalaxy = $derived([...new Set(galaxy.jeux.map((j) => j.plateforme ?? ''))].sort());
  const affichesGalaxy = $derived(
    galaxy.jeux.filter(
      (j: JeuBoutique) =>
        (boutiqueGalaxy === 'tout' ? !(steam.jeux.length && j.plateforme === 'steam') : j.plateforme === boutiqueGalaxy) &&
        (!seulementInstalles || j.installe) &&
        j.nom.toLowerCase().includes(filtre.trim().toLowerCase()),
    ),
  );

  // La dernière erreur d'import Steam, seulement celle du profil ouvert.
  const erreurSteam = $derived(steam.erreurProfil === (etat.profilOuvert?.id ?? null) ? steam.erreur : null);
  // De même pour GOG (lot C4a).
  const erreurGog = $derived(gog.erreurProfil === (etat.profilOuvert?.id ?? null) ? gog.erreur : null);

  const affiches = $derived(
    steam.jeux.filter((j) => (!seulementInstalles || j.installe) && j.nom.toLowerCase().includes(filtre.trim().toLowerCase())),
  );
</script>

{#snippet psplusAction(o: OffreGratuite)}
  {#if psplusDansBibliotheque(o.ids.ps_concept_id)}
    <span class="tag ok">✅ Dans ta bibliothèque</span>
  {:else if o.ids.ps_concept_id}
    <button class="btn petit primary" aria-disabled={gratuits.psplusEnCours} onclick={() => o.ids.ps_concept_id && recolterPsPlus(false, o.ids.ps_concept_id)}>
      {gratuits.psplusEnCours && gratuits.psplusConcept === o.ids.ps_concept_id ? 'En cours…' : '🎮 Ajouter'}
    </button>
  {/if}
{/snippet}

{#snippet gogAction(o: OffreGratuite)}
  {#if gogDansBibliotheque(o)}
    <span class="tag ok">✅ Dans ta bibliothèque</span>
  {:else}
    <button class="btn petit primary" data-recuperer-gog aria-disabled={gratuits.boutique !== null || gogOccupe()} onclick={() => gratuits.boutique === null && !gogOccupe() && recuperer('gog', false)}>
      {gratuits.boutique === 'gog' ? 'En cours…' : '🎁 Récupérer'}
    </button>
  {/if}
{/snippet}

{#snippet carteOffre(o: OffreGratuite, action?: import('svelte').Snippet<[OffreGratuite]>)}
  <div class="carte">
    <span class="image">
      <span class="remplacement">{o.titre}</span>
      {#if o.jaquette}<img src={adresseJaquetteOffre(o.jaquette)} alt="" loading="lazy" onerror={(e) => ((e.currentTarget as HTMLElement).hidden = true)} />{/if}
    </span>
    <span class="nom">{o.titre}</span>
    {#if phraseDateOffre(o)}<span class="muted">{phraseDateOffre(o)}</span>{/if}
    {#if action}{@render action(o)}{/if}
  </div>
{/snippet}

<div class="boutiques">
  <header>
    <h1>🛒 Mes boutiques</h1>
    <p class="muted">Les jeux installés de tes boutiques (Steam, Epic, GOG, Ubisoft, Amazon, Xbox, Battle.net) entrent seuls dans ta ludothèque. Ils restent dans ton Frogtend.</p>
    <!-- 0.287.0 : la date de la liste de Firehouse et ses sources en panne valent pour TOUTES les boutiques. -->
    {#if listeDu}<p class="muted">{listeDu}</p>{/if}
    {#each pannes as p (p)}<p class="muted">{p}</p>{/each}
  </header>

  <!-- 0.287.0 (Seb 29/12) : une carte par boutique (Epic, PS Plus, Amazon Prime, Steam, GOG), le même gabarit pour
       chacune : nom, état de connexion, boutons, puis ses jeux offerts. -->
  <section class="cx-block boutique" aria-labelledby="boutique-epic">
    <div class="tete">
      <h2 id="boutique-epic">🎁 Epic Games</h2>
      <span class="muted">les jeux offerts de la semaine, ajoutés à ton compte Epic</span>
      <span class="espace"></span>
      {#if etatEpic.etat === 'connecte'}
        <span class="tag ok">✅ Connecté à Epic</span>
        <button class="btn petit" bind:this={boutonChangerEpic} aria-disabled={epicOccupe} onclick={siEpicInoccupe(connexionEpic)}>Changer de compte</button>
      {:else if etatEpic.etat === 'a_confirmer'}
        <!-- 0.281.0 : Epic se souvient du compte et demande seulement de le confirmer (un clic sur le compte, ou « Continuer ») : la fenêtre
             VISIBLE s'ouvre, la personne y clique elle-même ; « Changer de compte » n'est pas proposé (la page d'Epic
             le propose déjà). -->
        <span class="tag warn">🔑 Epic demande une confirmation</span>
        <button class="btn primary" bind:this={boutonConfirmerEpic} aria-disabled={epicOccupe} onclick={siEpicInoccupe(confirmerCompteEpic)}>🔑 Confirmer mon compte Epic</button>
      {:else}
        <button class="btn" bind:this={boutonConnecterEpic} aria-disabled={epicOccupe} onclick={siEpicInoccupe(connexionEpic)}>🔑 Se connecter à Epic</button>
      {/if}
      <!-- Seb (30/12) : vert seulement s'il reste un jeu à obtenir. -->
      <button class="btn" class:primary={resteAObtenir(gratuits.liste)} data-tout-epic bind:this={boutonToutEpic} onclick={siEpicLibre(siObtentionLibre(siPasDeConfirmation(() => obtenirTout(false))))} aria-disabled={epicAttend || obtentionEnCours || confirmationEpic}>🎁 Tout obtenir</button>
    </div>
    <!-- Lot LU2b-1 (Seb 22/12) : connecté sans « Se souvenir de moi », la connexion ne tiendra que quelques heures ; ou la
         connexion a expiré, ou Epic demande de confirmer le compte (0.281.0 : une seule ligne, une seule région
         annoncée ; « Me reconnecter » hors de la région). -->
    <!-- m2 : la région annoncée est TOUJOURS là (seul son contenu change : un lecteur d'écran l'annonce). -->
    <div class="ligne-epic" class:alerte={!attenteEpic && !!alerteEpic} class:vide={!ligneEpic}>
      <span role="status">{ligneEpic}</span>
      {#if alerteNonRetenue && !attenteEpic}<button class="btn petit" aria-disabled={epicAttend || confirmationEpic} onclick={siPasDeConfirmation(meReconnecter)}>{epicAttend ? '⏳ Reconnexion…' : '🔑 Me reconnecter'}</button>{/if}
    </div>
    {#if reussiteEpic}<p class="muted">{reussiteEpic}</p>{/if}
    <label class="auto">
      <input
        type="checkbox"
        checked={etat.profil.gratuits.auto}
        onchange={(e) => reglerToutSeul('epic', e.currentTarget.checked)}
      />
      Les obtenir tout seul (une fois par jour, quand Frogtend est ouvert ; jamais pendant une partie ni dans Taodbox). Si Epic demande de confirmer ton compte, Frogtend le fait aussi tout seul, sans mot de passe ; s’il n’y arrive pas, il te le dit. Si ta connexion expire, aucune page ne s’affiche toute seule.
    </label>
    {#if gratuits.liste.length}
      <div class="grille offerts" bind:this={grilleEpic}>
        {#each gratuits.liste as j (j.slug)}
          <div class="carte">
            <span class="image">
              <span class="remplacement">{j.titre}</span>
              {#if j.jaquette}<img src={adresseJaquetteOffre(j.jaquette)} alt="" loading="lazy" onerror={(e) => ((e.currentTarget as HTMLElement).hidden = true)} />
              {:else if j.image}<img src={adresseImageParUrl(j.image)} alt="" loading="lazy" onerror={(e) => ((e.currentTarget as HTMLElement).hidden = true)} />{/if}
            </span>
            <span class="nom">{j.titre}</span>
            {#if phraseDateOffre({ debut: null, fin: j.fin || null, fin_approx: false, a_venir: false })}<span class="muted">{phraseDateOffre({ debut: null, fin: j.fin || null, fin_approx: false, a_venir: false })}</span>{/if}
            {#if j.obtenu}
              <span class="tag ok">✅ Dans ta bibliothèque</span>
            {:else}
              <button class="btn petit primary" data-obtenir onclick={(e) => siObtentionLibre(siPasDeConfirmation(() => obtenirPuisFocus(j, e.currentTarget)))()} aria-disabled={obtentionEnCours || confirmationEpic}>
                {gratuits.enCours === j.slug ? (verificationEpic ? '⏳ Vérification du compte…' : 'En cours…') : '🎁 Obtenir'}
              </button>
            {/if}
          </div>
        {/each}
      </div>
    {:else if sansJeuEpic}
      <p class="muted">{sansJeuEpic}</p>
    {/if}
    {#if aVenirEpic.length}
      <!-- 0.286.0 : les offres à venir et les jeux mystère, à part et sans bouton (rien ne se récupère avant le début). -->
      <h3 class="a-venir">À venir sur Epic</h3>
      <div class="grille offerts">
        {#each aVenirEpic as o, i (i)}{@render carteOffre(o)}{/each}
      </div>
    {/if}

  </section>

  <section class="cx-block boutique" aria-labelledby="boutique-psplus">
    <div class="tete">
      <h2 id="boutique-psplus">🎮 PlayStation Plus</h2>
      <span class="muted">les jeux du mois, ajoutés à ton compte PlayStation (pas à la ludothèque)</span>
      <span class="espace"></span>
      {#if etat.profil.gratuits.connectes.psplus}
        <span class="tag ok">✅ Connecté à PlayStation</span>
        <button class="btn petit" onclick={connexionPlaystation}>Changer de compte</button>
      {:else}
        <button class="btn" onclick={connexionPlaystation}>🔑 Se connecter à PlayStation</button>
      {/if}
      <!-- Le bouton garde le focus pendant l'ajout (aria-disabled, jamais disabled ; le gardien est dans recolterPsPlus). -->
      <button class="btn primary" onclick={() => recolterPsPlus(false)} aria-disabled={gratuits.psplusEnCours}>
        {gratuits.psplusEnCours ? 'En cours… (quelques minutes)' : '🎮 Ajouter les jeux du mois'}
      </button>
    </div>
    <!-- 0.286.0 (Seb 29/12) : l'ajout automatique est repoussé après la bêta (la case est retirée, son réglage gardé). La
         liste vient de Firehouse ; Frogtend n'ouvre que la page de chacun de ces jeux. -->
    <p class="muted">Frogtend ouvre seulement la page de chacun des jeux du mois ci-dessous et ne clique que sur « Ajouter à la bibliothèque » : il ne peut rien acheter. Il faut l’abonnement PS Plus.</p>
    {#if moisPsPlus.length}
      <div class="grille offerts">
        {#each moisPsPlus as o, i (i)}
          <!-- 0.286.0 (Seb 29/12 « avoir les deux ») : « Ajouter » pour CE jeu seulement (même commande, file d'un seul
               concept revérifié par le cœur). aria-disabled pendant un passage, le gardien est dans recolterPsPlus. -->
          {@render carteOffre(o, psplusAction)}
        {/each}
      </div>
    {:else}
      <p class="muted">Aucun jeu du mois lu pour l’instant.</p>
    {/if}

    <!-- Lot C4a : GOG a son propre bloc « Mon compte GOG » (jeu offert + jeux du compte), plus bas. -->
    <!-- Lot LU1 : Amazon Prime, lu sur Luna ; les offres sur leur PAGE à part (décision de Seb, 19/12). La case « tout
         seul » est masquée jusqu'au lot LU2 (son réglage est gardé). -->
  </section>

  <section class="cx-block boutique">
    <BlocAmazonLuna />
  </section>

    <!-- Seb 21/11 : le compte Steam AVEC les autres comptes (Epic, PS Plus, GOG, Prime), pas sous « Mes jeux installés ». -->
    <!-- Lot C3 : oublier le compte ET le déconnecter du navigateur du profil (pour en changer) ; les jeux restent. Le
         bouton garde le focus pendant l'oubli (aria-disabled ; le gardien est dans oublierSteam). -->
    {#snippet boutonOublierSteam()}
      <button class="btn petit" aria-disabled={steam.oubliEnCours} onclick={oublierSteam}>{steam.oubliEnCours ? 'Déconnexion…' : 'Oublier ce compte'}</button>
    {/snippet}
    <!-- Lot C1 : la connexion à Steam par sa page officielle (clavier et souris : pas dans Taodbox). -->
  <section class="cx-block boutique" aria-labelledby="boutique-steam">
    <div class="tete">
      <h2 id="boutique-steam">🎮 Steam</h2>
      <span class="muted">sur sa page officielle ; ton mot de passe reste chez Steam</span>
      <span class="espace"></span>
      {#if connecteASteam(steam.etat) && connexionSteamExpiree()}
        <!-- Lot C2 : la connexion du navigateur du profil a expiré ; les jeux déjà importés restent. -->
        <span class="tag warn">🔑 Connexion expirée</span>
        <button class="btn primary" aria-disabled={steam.connexionEnCours || steam.oubliEnCours} onclick={() => !steam.connexionEnCours && !steam.oubliEnCours && connexionSteam()}>{steam.connexionEnCours ? 'Ouverture…' : '🔑 Me reconnecter à Steam'}</button>
        {@render boutonOublierSteam()}
      {:else if connecteASteam(steam.etat)}
        <span class="tag ok">✅ Connecté à Steam</span>
        <!-- Lot C2 : les jeux possédés du compte, sans clé d'API (aussi relus à chaque ouverture de Frogtend). Le bouton
             garde le focus pendant la lecture (aria-disabled, et le gardien ignore le clic). -->
        <button class="btn primary" aria-disabled={importSteamEnCours()} onclick={() => !importSteamEnCours() && mettreAJourSteam('main')}>
          {importSteamEnCours() ? 'Lecture…' : '🔄 Mettre à jour mes jeux Steam'}
        </button>
        <button class="btn petit" aria-disabled={steam.connexionEnCours || steam.oubliEnCours} onclick={() => !steam.connexionEnCours && !steam.oubliEnCours && connexionSteam()}>Changer de compte / se reconnecter</button>
        {@render boutonOublierSteam()}
      {:else}
        <button class="btn" aria-disabled={steam.connexionEnCours || steam.oubliEnCours} onclick={() => !steam.connexionEnCours && !steam.oubliEnCours && connexionSteam()}>{steam.connexionEnCours ? 'Ouverture…' : '🔑 Se connecter à Steam'}</button>
      {/if}
    </div>
    {#if connecteASteam(steam.etat)}
      <!-- La dernière erreur d'import reste affichée ici (une erreur au démarrage ne fait pas de message). -->
      <p class="muted ligne-steam" class:alerte={!!erreurSteam} role="status">
        {erreurSteam ??
          (steam.etat?.nb_jeux ? `${steam.etat.nb_jeux} jeu(x) de ton compte Steam dans ta ludothèque, relus à chaque ouverture de Frogtend.` : 'Tes jeux Steam sont relus à chaque ouverture de Frogtend.')}
      </p>
    {/if}

    <!-- Lot C4a (Seb 21/11) : UN bloc GOG — la connexion (la même pour le jeu offert et pour les jeux du compte), les jeux
         du compte (relus à chaque ouverture de Frogtend, à la main, et juste après la connexion), puis le jeu offert.
         Clavier et souris : pas dans Taodbox. Le bouton de mise à jour garde le focus pendant la lecture (aria-disabled,
         et le gardien ignore le clic). -->
  </section>

  <section class="cx-block boutique" aria-labelledby="boutique-gog">
    <div class="tete">
      <h2 id="boutique-gog">🟣 GOG</h2>
      <span class="muted">sur sa page officielle ; ton mot de passe reste chez GOG</span>
      <span class="espace"></span>
      <!-- Les boutons GOG gardent le focus quand ils attendent (aria-disabled ; le gardien est dans connexionGog et dans
           les onclick) : une lecture, la récupération du jeu offert ou l'ouverture de la fenêtre. -->
      {#if connexionGogExpiree()}
        <span class="tag warn">🔑 Connexion expirée</span>
        <button class="btn primary" aria-disabled={gogOccupe()} onclick={connexionGog}>{gog.connexionEnCours ? 'Ouverture…' : '🔑 Me reconnecter à GOG'}</button>
      {:else if connecteAGog()}
        <span class="tag ok">✅ Connecté à GOG</span>
      {:else}
        <button class="btn" aria-disabled={gogOccupe()} onclick={connexionGog}>{gog.connexionEnCours ? 'Ouverture…' : '🔑 Se connecter à GOG'}</button>
      {/if}
      {#if connecteAGog() || comptesGog.length}
        <!-- Lot C4b : relit TOUS les comptes GOG du profil, l'un après l'autre. -->
        <button class="btn primary" aria-disabled={gogOccupe()} onclick={() => !gogOccupe() && mettreAJourGog('main')}>
          {importGogEnCours() ? 'Lecture…' : '🔄 Mettre à jour mes jeux GOG'}
        </button>
      {/if}
      {#if connecteAGog() && !connexionGogExpiree()}
        <button class="btn petit" aria-disabled={gogOccupe()} onclick={connexionGog}>Me reconnecter</button>
      {/if}
    </div>
    <!-- Seb (30/12) : le bouton « 🎁 Récupérer » est SOUS la carte du jeu offert (il était loin du jeu), « ✅ Dans ta
         bibliothèque » une fois pris, et absent quand GOG n'offre rien. -->
    <div class="tete sous-ligne offre-gog">
      <span>🎁 Jeu offert du moment</span>
      <span class="muted">{offreGog.length ? 'ajouté à ton compte GOG' : 'pas de jeu offert GOG en ce moment'}</span>
    </div>
    <label class="auto">
      <input type="checkbox" checked={etat.profil.gratuits.gog} onchange={(e) => reglerToutSeul('gog', e.currentTarget.checked)} />
      Les récupérer tout seul (une fois par jour, quand Frogtend est ouvert ; jamais pendant une partie ni dans Taodbox). Note : GOG t’inscrit à sa lettre d’information quand tu prends un jeu offert ; Frogtend ne change pas tes réglages de compte.
    </label>
    {#if phraseSuspendu('gog')}<p class="ligne-epic alerte" role="status"><span>{phraseSuspendu('gog')}</span></p>{/if}
    {#if offreGog.length}
      <!-- 0.286.0 : le jeu offert par GOG, d'après la liste de Firehouse (la récupération ne change pas). -->
      <div class="grille offerts">
        {#each offreGog as o, i (i)}{@render carteOffre(o, gogAction)}{/each}
      </div>
    {/if}
    {#if comptesGog.length}
      <!-- Lot C4b (Seb 22/11 : « les deux comptes ») : chaque compte, son pseudo (jamais son numéro), ses jeux, et
           « Oublier ». Les boutons gardent le focus quand ils attendent (aria-disabled ; le gardien est dans
           oublierCompteGog). -->
      <ul class="etats comptes-gog" aria-label="Mes comptes GOG">
        {#each comptesGog as c, i (c.cle)}
          <li>
            <span>{ligneCompteGog(c, i)}</span>
            {#if c.profil}<span class="tag">celui du jeu offert</span>{/if}
            {#if c.reconnecter || etatLectureCompteGog(c.cle)?.expire}
              <span class="tag warn">🔑 Connexion perdue : « ➕ Ajouter un compte GOG » la refait</span>
            {:else if etatLectureCompteGog(c.cle)?.partiel}
              <span class="muted">liste partielle pour l’instant</span>
            {/if}
            <span class="espace"></span>
            <button class="btn petit" aria-disabled={gogOccupe()} onclick={() => oublierGog(c, i)}>{gog.oubliEnCours === c.cle ? 'Oubli…' : 'Oublier'}</button>
          </li>
        {/each}
      </ul>
    {/if}
    {#if connecteAGog() || connexionGogExpiree() || erreurGog || comptesGog.length}
      <!-- La dernière erreur de lecture reste affichée ici (une erreur au démarrage ne fait pas de message). Un seul
           « status » pour le bloc. -->
      <p class="muted ligne-steam" class:alerte={!!erreurGog} role="status">
        {erreurGog ??
          ((gog.etat?.nb_jeux
            ? `${nombreDeJeux(gog.etat.nb_jeux)} de ${comptesGog.length > 1 ? 'tes comptes' : 'ton compte'} GOG dans ta ludothèque, relus à chaque ouverture de Frogtend.`
            : 'Tes jeux GOG sont relus à chaque ouverture de Frogtend.') + (listeGogPartielle() ? ` ${MESSAGE_GOG_PARTIEL}` : ''))}
      </p>
    {/if}
    <!-- Sans aucun compte GOG : seulement « 🔑 Se connecter à GOG » (plus haut), pas « ➕ Ajouter ». -->
    {#if comptesGog.length || connecteAGog()}
    <div class="tete sous-ligne">
      {#if gog.etat?.galaxy_autre_compte && comptesGog.length}
        <!-- Lot C4b : seulement quand c'est sûr (un seul compte dans la base de Galaxy, aucun de Frogtend). -->
        <span class="muted">{MESSAGE_GALAXY_AUTRE_COMPTE}</span>
      {/if}
      <span class="espace"></span>
      <button class="btn" bind:this={boutonAjouterGog} aria-disabled={gogOccupe()} onclick={() => !gogOccupe() && ajouterCompteGog()}>
        {gog.ajoutEnCours ? 'Connexion…' : '➕ Ajouter un compte GOG'}
      </button>
    </div>
    {/if}
  </section>

  <section class="cx-block">
    <div class="tete">
      <h2>🎮 Mes jeux installés</h2>
      <span class="muted">ils entrent seuls dans ta ludothèque, relus à chaque ouverture de ton profil</span>
      <span class="espace"></span>
      <button class="btn primary" aria-disabled={boutiquesPc.enCours} onclick={() => !boutiquesPc.enCours && relireMaintenant()}>{boutiquesPc.enCours ? 'Lecture…' : '🔄 Relire maintenant'}</button>
    </div>
    {#if !etat.profil.boutiquesPc.auto}
      <p class="muted">⚠ L’ajout tout seul est coupé pour ton profil (⚙ Options ▸ Comptes ▸ Mes jeux installés).</p>
    {/if}
    <ul class="etats">
      {#each boutiquesPc.etats as e (e.boutique)}
        <li class:absent={!e.lu}>{ligneEtat(e)}</li>
      {:else}
        <li class="muted">{boutiquesPc.erreur ?? 'Lecture des boutiques de ce PC…'}</li>
      {/each}
    </ul>
  </section>

  <details class="cx-block secours">
    <summary>🛟 Secours : ma clé Steam et GOG Galaxy</summary>
    <p class="muted">Si la connexion à Steam ne marche pas, ta clé d’API Steam reste possible (⚙ Options ▸ Comptes ▸ Steam) ; GOG Galaxy montre aussi les jeux de tes comptes qu’il relie. Tes jeux installés, eux, entrent toujours seuls.</p>
    <section class="cx-block">
      <div class="tete">
        <h2>Steam</h2>
        <span class="muted">{libelleCompteSecours(steam.etat)}</span>
        <span class="espace"></span>
        <!-- Connecté par la page : le même import sans clé (jamais la clé demandée à un novice connecté). -->
        <button class="btn primary" aria-disabled={importSteamEnCours()} onclick={() => !importSteamEnCours() && importerSteam()}>
          {importSteamEnCours() ? 'Import…' : steam.jeux.length ? '🔄 Mettre à jour' : '⬇ Importer mes jeux Steam'}
        </button>
      </div>

      {#if steam.jeux.length}
        <div class="outils">
          <input type="search" bind:value={filtre} placeholder="Chercher un jeu" aria-label="Chercher un jeu Steam" />
          <label><input type="checkbox" bind:checked={seulementInstalles} /> installés sur ce PC</label>
          <span class="muted">{affiches.length} / {steam.jeux.length}</span>
        </div>
        <div class="grille">
          {#each affiches as j (j.id)}
            <button
              class="carte"
              title={j.installe ? `▶ Jouer à « ${j.nom} » (Steam)` : `⬇ Installer « ${j.nom} » (Steam)`}
              onclick={() => ouvrirDansSteam(j, j.installe ? 'jouer' : 'installer')}
            >
              <span class="image">
                <span class="remplacement">{j.nom}</span>
                <img src={adresseImageBoutique('steam', j.id)} alt="" loading="lazy" onerror={(e) => ((e.currentTarget as HTMLElement).hidden = true)} />
              </span>
              <span class="nom">{j.nom}</span>
              <span class="muted">{j.installe ? '✅ installé · ▶ Jouer' : '⬇ Installer'}{j.minutes ? ` · ${duree(j.minutes * 60)}` : ''}</span>
            </button>
          {/each}
        </div>
      {:else if !importSteamEnCours()}
        <p class="muted">Aucun jeu Steam importé pour l’instant.</p>
      {/if}
    </section>

    <section class="cx-block">
      <div class="tete">
        <h2>GOG Galaxy</h2>
        <span class="muted">{galaxy.installe ? 'GOG et les boutiques que tu y as reliées' : '⚠ GOG Galaxy n’est pas trouvé sur ce PC'}</span>
        <span class="espace"></span>
        <button class="btn primary" aria-disabled={galaxy.enCours || !galaxy.installe} onclick={() => !galaxy.enCours && galaxy.installe && importerGalaxy()}>
          {galaxy.enCours ? 'Lecture…' : galaxy.jeux.length ? '🔄 Mettre à jour' : '⬇ Lire mes jeux GOG Galaxy'}
        </button>
      </div>
      {#if galaxy.jeux.length}
        <div class="outils">
          <input type="search" bind:value={filtre} placeholder="Chercher un jeu" aria-label="Chercher un jeu" />
          <select bind:value={boutiqueGalaxy} aria-label="Boutique">
            <option value="tout">Toutes les boutiques</option>
            {#each plateformesGalaxy as p (p)}<option value={p}>{nomPlateforme(p)}</option>{/each}
          </select>
          <label><input type="checkbox" bind:checked={seulementInstalles} /> installés sur ce PC</label>
          <span class="muted">{affichesGalaxy.length} / {galaxy.jeux.length}</span>
        </div>
        <div class="grille">
          {#each affichesGalaxy as j (j.id)}
            <button class="carte" title={`Ouvrir « ${j.nom} » dans GOG Galaxy`} onclick={() => ouvrirDansGalaxy(j)}>
              <span class="image">
                <span class="remplacement">{j.nom}</span>
                {#if j.image}<img src={adresseImageParUrl(j.image)} alt="" loading="lazy" onerror={(e) => ((e.currentTarget as HTMLElement).hidden = true)} />{/if}
              </span>
              <span class="nom">{j.nom}</span>
              <span class="muted">{nomPlateforme(j.plateforme ?? '')}{j.installe ? ' · ✅ installé' : ''}{j.minutes ? ` · ${duree(j.minutes * 60)}` : ''}</span>
            </button>
          {/each}
        </div>
      {/if}
    </section>
  </details>
</div>

<style>
  .etats {
    margin: 0;
    padding-left: calc(18 * var(--u));
    display: grid;
    gap: calc(4 * var(--u));
  }
  .etats .absent {
    color: var(--dim);
  }
  .ligne-steam {
    margin: 0;
  }
  /* Lot C4b : une ligne par compte GOG (nom, étiquettes, puis « Oublier » à droite). */
  .comptes-gog li {
    display: flex;
    align-items: center;
    gap: calc(8 * var(--u));
    flex-wrap: wrap;
  }
  .sous-ligne {
    margin-top: calc(8 * var(--u));
  }
  /* Un bouton qui attend (aria-disabled, pour garder le focus au clavier et à la manette) a l'air désactivé, comme
     `.btn:disabled` (base.css) ; Steam et GOG. */
  .boutiques :global(.btn[aria-disabled='true']) {
    opacity: 0.45;
    cursor: default;
  }
  .ligne-steam.alerte {
    color: var(--warn-texte);
  }
  /* Lot LU2b-1 : la connexion Epic non retenue, sous la ligne « Connecté à Epic ». */
  .ligne-epic {
    display: flex;
    align-items: center;
    gap: calc(10 * var(--u));
    flex-wrap: wrap;
    margin: calc(8 * var(--u)) 0 0;
  }
  .ligne-epic.alerte {
    color: var(--warn-texte);
  }
  .ligne-epic.vide {
    margin: 0;
  }
  .secours > summary {
    cursor: pointer;
    font-weight: 600;
  }
  .secours[open] {
    display: grid;
    gap: calc(14 * var(--u));
  }
  .boutiques {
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
  .tete,
  .outils {
    display: flex;
    align-items: center;
    gap: calc(10 * var(--u));
    flex-wrap: wrap;
  }
  .espace {
    flex: 1;
  }
  .outils {
    margin: calc(10 * var(--u)) 0;
  }
  .outils input[type='search'] {
    flex: 1;
    min-width: calc(180 * var(--u));
  }
  .boutiques {
    max-width: none;
  }
  .auto {
    display: flex;
    gap: calc(8 * var(--u));
    align-items: center;
    margin: calc(8 * var(--u)) 0;
  }
  .offerts .carte {
    cursor: default;
  }
  /* 0.287.0 : une carte par boutique ; le nom de la boutique en tête, à la taille des titres de carte. */
  .boutique h2 {
    font-size: calc(20 * var(--u));
    overflow-wrap: anywhere;
  }
  .boutique .tete > .muted {
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .offre-gog {
    margin-top: 0;
  }
  .a-venir {
    margin: 0.75rem 0 0.25rem;
  }
  .grille {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(calc(150 * var(--u)), 1fr));
    gap: calc(14 * var(--u));
  }
  .carte {
    display: grid;
    gap: calc(4 * var(--u));
    padding: calc(4 * var(--u));
    background: none;
    border: calc(2 * var(--u)) solid transparent;
    border-radius: calc(8 * var(--u));
    color: var(--ink);
    text-align: left;
    cursor: pointer;
  }
  .carte:hover,
  .carte:focus-visible {
    border-color: var(--accent);
  }
  /* Le titre est DERRIÈRE l'image : visible tant qu'elle n'est pas là (ou si Steam n'en a pas). */
  .image {
    position: relative;
    aspect-ratio: 2 / 3;
    border-radius: calc(6 * var(--u));
    overflow: hidden;
    background: color-mix(in srgb, var(--ink) 8%, transparent);
  }
  .image img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .remplacement {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    padding: calc(8 * var(--u));
    text-align: center;
    color: var(--dim);
  }
  .nom {
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
