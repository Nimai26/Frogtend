<script lang="ts">
  import '$lib/styles/base.css';
  import { onMount, untrack } from 'svelte';
  import { goto } from '$app/navigation';
  import { page } from '$app/state';
  import { api } from '$lib/api';
  import { arreterManette, demarrerManette } from '$lib/taodbox/manette.svelte';
  import { poserModeCanape } from '$lib/taodbox/canape';
  import { isTauri } from '@tauri-apps/api/core';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { adresseFond } from '$lib/api';
  import BarreTitre from '$lib/BarreTitre.svelte';
  import Dialogues from '$lib/dialogues/Dialogues.svelte';
  import { direAttendsLaFin } from '$lib/boutiques/installer-gog.svelte';
  import { demarrer, demarrerMenuJeu, etat } from '$lib/etat.svelte';
  import { verifierMiseAJour } from '$lib/mises-a-jour';
  import { arreterSuivi, suivreTelechargements, tele } from '$lib/ludotheque/telechargements.svelte';
  import { attenteLancement, lancementImpossible, partie, proposerCouperGameBar, suivreParties } from '$lib/ludotheque/jeu.svelte';
  import EcranLancement from '$lib/ludotheque/EcranLancement.svelte';
  import { listen } from '@tauri-apps/api/event';
  import { traiterLiensNexus } from '$lib/mods/nexus.svelte';
  import ChoixProfil from '$lib/profils/ChoixProfil.svelte';
  import { auDemarrage } from '$lib/sauvegarde.svelte';
  import { minuterieDuProfil, poserGardeInterface, suiviRetourAuBureau } from '$lib/boutiques/gratuits.svelte';
  import { boutiquesAuDemarrage } from '$lib/boutiques/boutiques-pc.svelte';
  import { arreterSuiviInstallations, demarrerSuiviInstallations, reglerPartieInstallations } from '$lib/boutiques/installations-boutiques.svelte';
  import { steamAuDemarrage } from '$lib/boutiques/steam.svelte';
  import { ecouterFenetresGog, gogAuDemarrage } from '$lib/boutiques/gog.svelte';
  import { emulateursAuDemarrage } from '$lib/emulateurs/majs.svelte';
  import { outilsAuDemarrage } from '$lib/emulateurs/outils.svelte';
  import { attendreQuestions, enFile } from '$lib/demarrage';
  import { ecouterQuestionsRacine } from '$lib/mods/racine';
  import { ecouterAbrisAuto } from '$lib/parties/abriAuto.svelte';
  import { ecouterRattrapage } from '$lib/parties/rattrapage.svelte';

  let { children } = $props();

  // Vidéo de fond du skin (Firehouse) : masquée si elle ne peut pas être lue (hors ligne, mode simulé).
  let videoEnPanne = $state(false);
  $effect(() => {
    void etat.fondVideo;
    videoEnPanne = false;
  });

  /** La fenêtre du menu en jeu : seulement son contenu (ni barre, ni profils, ni suivis). */
  const estMenuJeu = isTauri() && getCurrentWindow().label === 'menu-jeu';
  /** Le démarrage (profil, page Taodbox de `--taodbox`) est fini : la minuterie des jeux offerts peut partir. */
  let demarrageFini = $state(false);

  onMount(async () => {
    if (estMenuJeu) {
      await demarrerMenuJeu();
      return;
    }
    // Lot S7 : le rattrapage des parties jouées hors de Frogtend part à l'ouverture du profil (dans `demarrer`) : écouté
    // AVANT, filtré sur le profil ouvert.
    await ecouterRattrapage(() => etat.profilOuvert?.id);
    await demarrer();
    // Lot S3 : les abris automatiques des parties, écoutés dès le montage (un abri repris à l'ouverture d'un profil
    // arrive avant toute partie) ; filtrés sur le profil ouvert.
    void ecouterAbrisAuto(() => etat.profilOuvert?.id, (jeu) => tele.jeux[jeu]?.titre ?? 'ce jeu');
    // Lancé en Taodbox (`--taodbox`, par exemple depuis Sunshine) : directement le mode canapé.
    if (isTauri() && (await api.taodboxLance().catch(() => false))) await goto('/taodbox');
    // Lot LU2b-4a : les passages automatiques des jeux offerts n'attendent plus que la page de départ (Taodbox ou le
    // bureau) : jamais un passage lancé avant que `--taodbox` ait pris sa page.
    demarrageFini = true;
    // Vérification discrète : on ne propose que s'il y a une nouvelle version, jamais d'installation sans accord. La
    // première étape de la file des fenêtres du démarrage (les outils et les émulateurs l'attendent).
    void enFile(() => verifierMiseAJour(true));
  });

  // Taodbox : plein écran, échelle ×2, la manette pilote tout (y compris le choix du profil et les fenêtres maison).
  const enTaodbox = $derived(!estMenuJeu && page.url.pathname.startsWith('/taodbox'));
  $effect(() => {
    if (estMenuJeu) return;
    const actif = enTaodbox;
    poserModeCanape(actif);
    if (actif) demarrerManette();
    else arreterManette();
    if (isTauri()) getCurrentWindow().setFullscreen(actif).catch(() => {});
  });

  // Les téléchargements et les parties du profil ouvert : suivis tant qu'il est ouvert, oubliés quand il se ferme.
  $effect(() => {
    if (estMenuJeu) return;
    if (etat.profilOuvert) {
      suivreTelechargements();
      suivreParties();
      // Dans la file des fenêtres (Seb, 08/12), après la mise à jour de Frogtend et l'une après l'autre : la sauvegarde à
      // restaurer, puis (une seule fois par PC) la question du bouton Xbox (Game Bar de Windows), puis les OUTILS, puis
      // les mises à jour des émulateurs (une fois par jour, Seb 08/11) — jamais deux fenêtres à la fois.
      untrack(() => {
        void enFile(() => attendreQuestions([() => auDemarrage(), () => proposerCouperGameBar()]));
        void enFile(() => outilsAuDemarrage());
        void enFile(() => emulateursAuDemarrage());
      });
      // Les jeux INSTALLÉS des boutiques de ce PC entrent seuls dans la ludothèque (lot A, Seb 18/11), en tâche de
      // fond : jamais attendu par l'ouverture du profil.
      untrack(() => void boutiquesAuDemarrage());
      // Lot C2 (Seb 20/11) : les jeux Steam POSSÉDÉS du compte connecté par la page, relus à chaque ouverture, en
      // tâche de fond et sans message sauf nouveaux jeux ou connexion expirée.
      untrack(() => void steamAuDemarrage().catch(() => {}));
      // Les jeux offerts (Epic, PS Plus, GOG) et les jeux du compte GOG : par la minuterie des passages (effet
      // suivant, lot LU2b-4a), jamais pendant une partie ni dans Taodbox.
      untrack(() => ecouterFenetresGog());
    } else {
      arreterSuivi();
    }
  });

  // Lot LU2b-4a (Seb 23/12) : LA minuterie des jeux offerts du profil ouvert (un tour toutes les 30 min, une seule chaîne
  // Epic → PS Plus → GOG → jeux du compte GOG), arrêtée au changement ou à la sortie du profil. Ne dépend que du NUMÉRO
  // du profil. Les jeux du compte GOG sont relus APRÈS le jeu offert de GOG (même compte, même fenêtre de GOG).
  // Le numéro seul (un renommage ou une protection du profil ne relance pas la minuterie).
  const idProfilGratuits = $derived(etat.profilOuvert?.id ?? null);
  $effect(() => {
    if (estMenuJeu) return;
    const fini = demarrageFini;
    const profil = idProfilGratuits;
    return untrack(() => minuterieDuProfil(fini, profil, { lireGog: (p) => gogAuDemarrage(p).catch(() => {}) })) ?? undefined;
  });
  // Ce que seule l'interface voit : Taodbox (par son URL, avant même le plein écran) et une partie, un lancement, un
  // émulateur ouvert seul ou un serveur. Au RETOUR au bureau, les messages gardés se montrent et un tour part 2 min
  // plus tard.
  if (!estMenuJeu) poserGardeInterface(() => enTaodbox || lancementImpossible());
  const retourAuBureau = suiviRetourAuBureau();
  $effect(() => {
    if (estMenuJeu) return;
    const occupe = enTaodbox || lancementImpossible();
    const ouvert = idProfilGratuits !== null;
    untrack(() => retourAuBureau(occupe, ouvert));
  });

  // Seb 05/12 : les installations faites par Epic ou Steam, suivies pour le profil ouvert (une installation déjà en
  // cours et qui grossit est retrouvée à l'ouverture) ; tout est oublié au changement de profil. Ne dépend que du
  // NUMÉRO du profil (jamais d'un objet : un objet recalculé relancerait l'effet).
  $effect(() => {
    if (estMenuJeu) return;
    const profil = etat.profilOuvert?.id ?? null;
    untrack(() => {
      arreterSuiviInstallations();
      if (profil) void demarrerSuiviInstallations();
    });
  });
  // Pendant une partie, le suivi ne relit rien (relecture immédiate à la fin).
  $effect(() => {
    if (estMenuJeu) return;
    const enJeu = partie.enJeu !== null;
    untrack(() => reglerPartieInstallations(enJeu));
  });

  // Nexus (lot 0.82.0) : un lien « Mod Manager Download » arrivé est traité quand un profil est ouvert, hors partie et
  // hors Taodbox (sinon il attend : rien ne s'ouvre par-dessus un jeu ni au canapé).
  let courrierNexus = $state(0);
  onMount(() => {
    if (!isTauri() || estMenuJeu) return;
    const arret = listen('nxm-recu', () => courrierNexus++);
    // SV7 (interface 5) : le cœur a refusé la fermeture de la fenêtre (Alt+F4…) pendant un rangement de Minecraft
    // Hikari après le retrait de l'ancien dossier, ou un installeur de SV6 qui tourne : on le dit.
    const fermeture = listen<string>('fermeture-bloquee', (e) => void direAttendsLaFin(e.payload));
    // Un mod rangé dans un seul dossier : la question posée pendant son installation.
    const racine = ecouterQuestionsRacine();
    return () => {
      void arret.then((f) => f());
      void fermeture.then((f) => f());
      void racine.then((f) => f());
    };
  });
  $effect(() => {
    void courrierNexus;
    if (estMenuJeu || !etat.profilOuvert || enTaodbox || lancementImpossible() || partie.installation !== null) return;
    untrack(() => traiterLiensNexus());
  });
</script>

{#if estMenuJeu}
  {#if etat.pret}{@render children()}{/if}
{:else}
{#if etat.fondVideo && !videoEnPanne}
  <video
    class="fond-video"
    src={adresseFond(etat.fondVideo)}
    autoplay
    muted
    loop
    playsinline
    aria-hidden="true"
    onerror={() => (videoEnPanne = true)}
  ></video>
  <div class="voile-video" aria-hidden="true"></div>
{/if}

<div class="application" inert={attenteLancement.montre}>
  {#if !enTaodbox}<BarreTitre />{/if}
  <main>
    {#if etat.pret}
      {#if !etat.profilOuvert}
        <ChoixProfil />
      {:else}
        {@render children()}
      {/if}
    {/if}
  </main>
</div>

{#if etat.profilOuvert}<EcranLancement />{/if}
{/if}

<Dialogues />

<style>
  /* Derrière toute l'interface : la vidéo du skin, puis son voile de lisibilité (charte § 3). */
  .fond-video,
  .voile-video {
    position: fixed;
    inset: 0;
    width: 100%;
    height: 100%;
    z-index: -1;
    pointer-events: none;
  }
  .fond-video {
    object-fit: cover;
  }
  .voile-video {
    background: var(--voile-video);
  }
  /* La fenêtre elle-même ne défile jamais : seul le contenu (main) le fait. */
  :global(html:has(.application)),
  :global(body:has(.application)) {
    overflow: hidden;
  }
  .application {
    height: 100vh;
    width: 100%;
    min-width: 0;
    display: grid;
    grid-template-rows: auto 1fr;
  }
  main {
    min-height: 0;
    overflow: auto;
  }
</style>
