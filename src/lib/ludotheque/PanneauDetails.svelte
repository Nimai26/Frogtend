<script lang="ts">
  // La colonne de droite : le jeu sélectionné (jaquette, informations, actions) ; sans sélection, la plateforme
  // choisie et un « Jeu au hasard ».
  // Dans le catalogue : « Mettre dans ma ludothèque ». Dans la ludothèque : l'état du jeu sur le PC.
  import { goto } from '$app/navigation';
  import { api, duree, taille } from '$lib/api';
  import { categorieDe, ICONES_CATEGORIES } from './categories';
  import { rangCourt } from './versions';
  import Jaquette from './Jaquette.svelte';
  import { jeuAuHasard, ludo, nomAffiche } from './ludotheque.svelte';
  import FicheSysteme from './FicheSysteme.svelte';
  import ResumeBase from './ResumeBase.svelte';
  import { annuler, jeuSurPc, mettreDansLaLudotheque, mettreEnPause, reprendre } from './telechargements.svelte';
  import { attenteEmulateurSeul, boutonEmulateurSeul, emulateursDuJeu, gererLaCarte, installer, jouerAvec, jouerLaCarte, lancementImpossible, libelleEmulateurSeul, ouvrirEmulateurSeul, partie } from './jeu.svelte';
  import { libellePreparation } from '$lib/emulateurs/pret.svelte';
  import { contrepartieGogDirect, estGogInstalle, estJeuDeBoutique, libelleOuverture } from '$lib/boutiques/jeu-boutique';
  import { etat } from '$lib/etat.svelte';
  import { abrisAuto, chargerLigneGardee } from '$lib/parties/abriAuto.svelte';
  import { messageLanceur, ouvrirParLaBoutique } from '$lib/boutiques/boutiques-pc.svelte';
  import { arreterInstallationGog, enInstallationGog, installGog } from '$lib/boutiques/installer-gog.svelte';
  import { installationDe, libellesInstallation, nomLanceur, voirDansLeLanceur } from '$lib/boutiques/installations-boutiques.svelte';
  import { nomPlateforme } from '$lib/boutiques/galaxy.svelte';
  import BlocSucces from '$lib/succes/BlocSucces.svelte';
  import RappelTriches from './RappelTriches.svelte';
  import BlocContenus from '$lib/contenus/BlocContenus.svelte';
  import ResumeModsPc from '$lib/mods/ResumeModsPc.svelte';
  import BlocDecompression from '$lib/decompression/BlocDecompression.svelte';
  import IconesBoutiques from '$lib/boutiques/IconesBoutiques.svelte';
  import FicheBoutique from '$lib/boutiques/FicheBoutique.svelte';
  import { originesCarte } from '$lib/boutiques/copies';
  import { aDesEmplacements } from '$lib/parties/parties';
  import { adresseTrichesEtMods, reprendreRetourTriches, retenirRetourTriches, trichesHorsPartie, trichesPendantLaPartie } from '$lib/mods/pageTriches';
  import { selectionner } from '$lib/taodbox/manette.svelte';
  import { tick } from 'svelte';
  import { estFicheBoutique } from './origine';
  import FicheDeLaCarte from './FicheDeLaCarte.svelte';

  const j = $derived(ludo.selection);
  // Un jeu réuni (A6c) : sa copie sur ce PC peut être une autre que la carte (la carte Steam, la copie GOG installée).
  const surPc = $derived(j ? (jeuSurPc(j.id) ?? j.copies?.map((c) => jeuSurPc(c.id)).find((x) => !!x?.installation)) : undefined);
  /** Le numéro du jeu SUR CE PC (un jeu importé relié : son numéro local ; la ligne montre sa fiche). */
  const idPc = $derived(surPc?.id ?? j?.id ?? 0);
  /** Une partie en cours sur CETTE carte, quelle que soit la copie lancée (A6c). */
  const enJeuIci = $derived(partie.enJeu !== null && (partie.enJeu === idPc || !!j?.copies?.some((c) => c.id === partie.enJeu)));

  /** TM1 : « 🎯 Triches et mods » — au retour, ce bouton reprend le focus (le seul mécanisme, commun à la fiche).
   * `retour` : le jeu de CE panneau (pendant la partie, la page ouverte est celle de la copie lancée, mais c'est ce
   * panneau qui reprend la sélection — même si la partie s'est finie entre-temps). */
  function ouvrirTriches(id: number, retour = id) {
    retenirRetourTriches(retour);
    void goto(adresseTrichesEtMods(id, false));
  }
  function retourTriches(bouton: HTMLElement, id: number) {
    if (reprendreRetourTriches(id)) tick().then(() => selectionner(bouton));
  }
  const plateforme = $derived(ludo.plateformes.find((p) => p.nom === ludo.plateforme));
  const catalogue = $derived(ludo.espace === 'catalogue');
  /** Un jeu de boutique désinstallé hors de Frogtend (lot A) : sa ligne du PC peut rester (temps de jeu gardé), mais
   * il se réinstalle par sa boutique, jamais « Jouer ». */
  const boutiquePasInstalle = $derived(!!j && estJeuDeBoutique(j) && j.installe === false);
  /** Seb 05/12 : l'installation de ce jeu par Epic ou Steam, suivie (sa progression) ; `null` : rien en cours. */
  const installBoutique = $derived(j && estJeuDeBoutique(j) ? installationDe(j) : null);
  let ajout = $state(false);
  /** Contrat 1.69 : la boutique a-t-elle donné un résumé (`FicheBoutique`) ? Sinon, celui de la fiche de Firehouse. */
  let resumeBoutique = $state<'attente' | 'avec' | 'sans'>('attente');

  /** Lot C4c-1 : ce jeu GOG installé se lance directement (le cœur a lu sa tâche, sans rien rendre d'autre) : la fiche
   * dit alors la contrepartie, une fois. */
  let gogDirect = $state(false);
  $effect(() => {
    const id = idPc;
    const gog = estGogInstalle(surPc?.installation);
    gogDirect = false;
    if (!gog) return;
    let annule = false;
    api
      .gogLancementDirect(id)
      .then((ok) => {
        if (!annule) gogDirect = ok;
      })
      .catch(() => {});
    // La ligne gardée de l'abri automatique (emplacement inconnu…), si l'interface ne la connaît pas encore.
    void chargerLigneGardee(id);
    return () => {
      annule = true;
    };
  });

  async function ajouter() {
    if (!j) return;
    ajout = true;
    try {
      await mettreDansLaLudotheque(j.id);
    } finally {
      ajout = false;
    }
  }

  const pourcent = (recus: number, total: number) => (total > 0 ? Math.floor((recus / total) * 100) : 0);
</script>

<aside class="colonne" aria-label="Détails">
  {#if j}
    <div class="jaquette">
      <Jaquette id={j.id} titre={j.titre} plateforme={j.plateforme} disponible={j.jaquette} largeur={260} />
    </div>
    <h2>{j.titre}</h2>

    {#if surPc && surPc.etat !== 'telecharge'}
      <div class="progression cx-block">
        <p class="etat">
          {#if surPc.etat === 'en_cours'}⬇ Téléchargement : {pourcent(surPc.recus, surPc.total)} %
          {:else if surPc.etat === 'attente'}⏳ En attente de téléchargement
          {:else if surPc.etat === 'pause'}⏸ En pause ({pourcent(surPc.recus, surPc.total)} %)
          {:else}⛔ Échec du téléchargement{/if}
        </p>
        <div class="bar"><span style="width: {pourcent(surPc.recus, surPc.total)}%"></span></div>
        <p class="muted">
          {taille(surPc.recus)} sur {taille(surPc.total)}
          {#if surPc.etat === 'en_cours' && surPc.debit}
            · {taille(surPc.debit)}/s · encore {duree((surPc.total - surPc.recus) / surPc.debit)}
          {/if}
        </p>
        {#if surPc.message}<p class="muted">{surPc.message}</p>{/if}
        <div class="boutons">
          {#if surPc.etat === 'en_cours' || surPc.etat === 'attente'}
            <button class="btn" onclick={() => mettreEnPause(idPc)}>⏸ Pause</button>
          {:else}
            <button class="btn primary" onclick={() => reprendre(idPc)}>▶ Reprendre</button>
          {/if}
          <button class="btn danger" onclick={() => annuler(idPc)}>Annuler</button>
        </div>
      </div>
    {/if}

    <div class="actions">
      {#if estJeuDeBoutique(j) && (!surPc || boutiquePasInstalle)}
        <!-- Un jeu de tes boutiques pas encore sur ce PC (ou que Frogtend ne sait pas encore lancer) : SA boutique s'en
             charge. Installé, c'est un jeu du PC : Jouer passe par Frogtend (partie suivie). -->
        {#if messageLanceur(j)}
          <p class="tag sur-pc">{messageLanceur(j)}</p>
        {:else if j.boutique === 'gog' && !j.installe && enInstallationGog(j.cle_boutique)}
          <!-- Lot C4c-2 : l'installation GOG en cours (sa progression est dans le message du bas) ; Arrêter pendant le
               téléchargement seulement (confirmé avant). -->
          <p class="tag sur-pc">{installGog.phase === 'preparation' ? '⏳ Préparation de l’installation…' : '⬇ Installation en cours…'}</p>
          {#if installGog.phase === 'telechargement'}
            <button class="btn danger" onclick={arreterInstallationGog}>⏹ Arrêter l’installation</button>
          {/if}
        {:else if installBoutique}
          <!-- Seb 05/12 : Epic ou Steam installe le jeu ; Frogtend suit (lecture seule de leurs fichiers). Le bouton
               ramène le lanceur, il ne relance JAMAIS l'installation ; pas de Pause ni d'Annuler (c'est le lanceur). -->
          {@const l = libellesInstallation(installBoutique)}
          <div class="progression cx-block">
            <p class="etat">{l.etat}</p>
            {#if l.barre}<div class="bar"><span style="width: {installBoutique.pourcent}%"></span></div>{/if}
            {#if l.detail}<p class="muted">{l.detail}</p>{/if}
          </div>
          {#if !installBoutique.finie}
            <button class="btn grand" onclick={() => installBoutique && voirDansLeLanceur(installBoutique)}>Voir dans {nomLanceur(installBoutique.boutique)}</button>
          {/if}
        {:else}
          <button class="btn primary grand" onclick={() => j && ouvrirParLaBoutique(j)}>
            {j.installe ? '▶ Jouer' : '⬇ Installer'} <span class="muted">({libelleOuverture(j)})</span>
          </button>
        {/if}
      {:else if catalogue && !surPc && !estFicheBoutique(j)}
        <!-- Contrat 1.69 : jamais pour une fiche `boutique` (rien à mettre dans la ludothèque ; elle n'est d'ailleurs pas
             dans la grille du catalogue). -->
        <button class="btn primary grand" onclick={ajouter} disabled={ajout}>
          {ajout ? 'Préparation…' : '➕ Mettre dans ma ludothèque'}
        </button>
      {:else if catalogue && surPc}
        <p class="tag ok sur-pc">{surPc.id < 0 ? '✅ Déjà sur ce PC (un fichier importé du disque)' : '✅ Dans ta ludothèque'}</p>
      {/if}
      {#if !catalogue && surPc?.etat === 'telecharge' && !boutiquePasInstalle}
        {#if enJeuIci}
          <p class="tag ok sur-pc">🎮 Partie en cours…</p>
          <!-- Pendant la partie, « ⚙ Gérer le jeu » est grisé : les triches (ouvrir une table dans Cheat Engine) restent
               atteignables ici, même pour un jeu sans fiche Firehouse (Seb 12/12, Kingdom Come Epic). -->
          <!-- Le jeu RÉELLEMENT lancé (une autre copie d'un jeu réuni peut tourner : la page compare son id à la partie). -->
          {#if partie.enJeu !== null && trichesPendantLaPartie(enJeuIci, jeuSurPc(partie.enJeu))}
            {@const enCours = partie.enJeu}
            <button class="btn grand" data-triches-et-mods use:retourTriches={idPc} onclick={() => ouvrirTriches(enCours, idPc)}>🎯 Triches et mods</button>
          {/if}
        {:else if partie.installation === idPc}
          <button class="btn primary grand" disabled>📦 Installation…</button>
        {:else if !surPc.installation}
          <button class="btn primary grand" onclick={() => installer(idPc)} disabled={!!surPc.d_un_autre} title={surPc.d_un_autre ? 'Seule la personne qui l’a importé peut l’installer' : undefined}>📦 Installer</button>
        {:else if estJeuDeBoutique(j) && messageLanceur(j)}
          <p class="tag sur-pc">{messageLanceur(j)}</p>
        {:else}
          <button class="btn primary grand" onclick={() => jouerLaCarte(idPc)} disabled={lancementImpossible() || libellePreparation(j.plateforme) !== null} title={attenteEmulateurSeul() ?? undefined}>{libellePreparation(j.plateforme) ?? (partie.lancement === idPc ? 'Lancement…' : '▶ Jouer')}</button>
          {#if emulateursDuJeu(j.plateforme).liste.length > 1 || (surPc.installation.versions?.length ?? 0) > 1}
            <button class="btn grand" onclick={() => jouerAvec(idPc)} disabled={lancementImpossible() || libellePreparation(j.plateforme) !== null}>▶ Jouer avec…</button>
          {/if}
          {#if boutonEmulateurSeul(idPc, j.plateforme)}
            <button class="btn grand" onclick={() => ouvrirEmulateurSeul(idPc)} disabled={lancementImpossible() || libellePreparation(j.plateforme) !== null} title="L’émulateur s’ouvre sans jeu, avec ton profil : pour régler sa manette ou ses réglages ; les mises à jour et DLC Switch se choisissent dans le panneau 📦">{libelleEmulateurSeul(idPc, j.plateforme)}</button>
          {/if}
          {#if attenteEmulateurSeul()}<p class="muted">{attenteEmulateurSeul()}</p>{/if}
          <RappelTriches id={idPc} />
          <!-- Lot C4c-1 (✅ Seb 25/11) : un jeu GOG se lance directement ; la contrepartie est dite ici, une fois. -->
          {#if gogDirect}<p class="muted">{contrepartieGogDirect(etat.profil.parties?.abriApresPartie !== false, abrisAuto.derniers[idPc]?.etat)}</p>{/if}
        {/if}
      {/if}
      {#if !catalogue && surPc?.etat === 'telecharge' && !surPc.d_un_autre}
        <button class="btn grand" onclick={() => gererLaCarte(idPc)} disabled={enJeuIci}>
          ⚙ Gérer le jeu <span class="muted">(installer, désinstaller, parties…)</span>
        </button>
      {/if}
      {#if !catalogue && !enJeuIci && surPc?.etat === 'telecharge' && trichesHorsPartie(surPc)}
        <!-- TM1 (Seb, 16/12) : la page unique « 🎯 Triches et mods » (mods, packs, trainer, Cheat Engine, codes), aussi hors
             partie ; elle remplace « 🧩 Gérer les mods » et « Ouvrir les mods » des blocs ci-dessous. -->
        <button class="btn grand" data-triches-et-mods use:retourTriches={idPc} onclick={() => ouvrirTriches(idPc)}>🎯 Triches et mods</button>
      {/if}
      {#if j.id > 0}<button class="btn grand" onclick={() => goto(`/jeu/${j.id}`)}>📄 Voir la fiche</button>{/if}
      {#if surPc && (surPc.installation || surPc.etat === 'telecharge')}
        <button class="btn grand" onclick={() => goto(`/boutons?jeu=${idPc}&titre=${encodeURIComponent(j.titre)}`)}>🗺 Les boutons</button>
      {/if}
      <!-- Un jeu PC (lot S1) : où il range ses parties sur ce PC. Firehouse n'est demandé qu'au clic (jamais en
           parcourant la grille : chaque demande part chez PCGamingWiki). -->
      {#if aDesEmplacements(j.plateforme) && !surPc?.d_un_autre}
        <button class="btn grand" onclick={() => j && goto(`/parties?jeu=${idPc}&titre=${encodeURIComponent(j.titre)}`)}>📁 Où sont mes parties</button>
      {/if}
    </div>

    <dl class="cx-kv">
      <dt>Plateforme</dt>
      <dd>{nomAffiche(j.plateforme)}</dd>
      {#if j.annee}<dt>Année</dt><dd>{j.annee}</dd>{/if}
      {#if j.developpeur}<dt>Développeur</dt><dd>{j.developpeur}</dd>{/if}
      {#if j.editeur}<dt>Éditeur</dt><dd>{j.editeur}</dd>{/if}
      {#if catalogue && j.versions != null && !estFicheBoutique(j)}<dt>Versions</dt><dd>{j.versions || 'aucune pour l’instant'}</dd>{/if}
      {#if surPc}<dt>Sur ce PC</dt><dd title={surPc.installation?.boutique ? surPc.installation.dossier : surPc.dossier}>{surPc.installation?.boutique ? surPc.installation.dossier : surPc.dossier}</dd>{/if}
      {#if surPc?.temps_jeu}<dt>Temps de jeu</dt><dd>{duree(surPc.temps_jeu)}</dd>{/if}
      {#if (surPc?.installation?.versions?.length ?? 0) > 1}
        <dt>Versions</dt>
        <dd>{surPc?.installation?.versions?.length} ({surPc?.installation?.versions?.map((v) => rangCourt(v)).join(', ')})</dd>
      {/if}
      {#if surPc?.d_un_autre}
        <dt>Origine</dt><dd>importé du disque par une autre personne de ce PC : tu peux y jouer, elle seule peut le gérer</dd>
      {:else if j.source === 'local' || (surPc && surPc.id < 0)}
        <dt>Origine</dt><dd>importé de ton disque (Frogtend n’efface jamais ses fichiers){surPc && surPc.id < 0 && j.id > 0 ? ' ; fiche et images : Firehouse' : ''}</dd>
      {/if}
      {#if estJeuDeBoutique(j)}
        <!-- Un jeu réuni (A6c) : toutes ses boutiques, et le temps de jeu en somme avec le détail (Seb, 21/10). -->
        <dt>{j.copies?.length ? 'Boutiques' : 'Boutique'}</dt><dd><IconesBoutiques origines={originesCarte(j)} /></dd>
        <dt>Sur ce PC</dt><dd>{j.installe ? `✅ installé${j.copies?.length ? ` (${j.copies.filter((c) => c.installe).map((c) => nomPlateforme(c.boutique)).join(', ')})` : ''}` : installBoutique?.finie ? '✅ installé' : installBoutique ? `installation en cours (${nomLanceur(installBoutique.boutique)})` : 'pas installé'}</dd>
        {#if j.minutes}<dt>Temps de jeu</dt><dd>{duree(j.minutes * 60)}{j.copies && j.copies.filter((c) => c.minutes).length > 1 ? ` (${j.copies.filter((c) => c.minutes).map((c) => `${nomPlateforme(c.boutique)} ${duree(c.minutes * 60)}`).join(', ')})` : ''}</dd>{/if}
      {:else if !surPc?.d_un_autre && j.source !== 'local' && !(surPc && surPc.id < 0)}
        <dt>Origine</dt><dd><IconesBoutiques origines={originesCarte(j)} /></dd>
      {/if}
    </dl>
    {#if !catalogue && surPc?.installation}<BlocDecompression id={idPc} titre={j.titre} />{/if}
    {#if !catalogue && estJeuDeBoutique(j) && j.source !== 'local'}<FicheBoutique jeu={j} bind:resume={resumeBoutique} />{/if}
    <!-- Contrat 1.69 : la fiche de Firehouse de cette carte de boutique (« 📄 Voir la fiche », son résumé si la boutique n'en a pas), si ce profil la voit. -->
    {#if !catalogue && estJeuDeBoutique(j) && j.source !== 'local'}<FicheDeLaCarte carte={j.id} {resumeBoutique} />{/if}
    {#if !catalogue}<BlocSucces jeu={j} surPc={!!surPc?.installation} idPc={idPc} />{/if}
    {#if !catalogue && surPc?.installation}<BlocContenus id={idPc} titre={j.titre} plateforme={surPc.plateforme ?? j.plateforme} />{/if}
    <!-- M2a : les mods d'un jeu PC installé sur ce PC — un résumé (TM1 : la page s'ouvre par « 🎯 Triches et mods »,
         où se trouvent aussi les anciens mods de Vortex du lot M1) ; invisible s'il n'y a rien à gérer. -->
    {#if !catalogue && surPc?.installation && aDesEmplacements(surPc.plateforme ?? j.plateforme)}<ResumeModsPc id={idPc} />{/if}
    <!-- Un jeu importé de ton disque, sans fiche : son résumé trouvé dans la base de Firehouse (contrat 1.32). -->
    {#if j.id < 0 && j.source === 'local'}<ResumeBase jeu={j.id} genresConnus={j.genres.length > 0} />{/if}
    {#if j.genres.length}
      <div class="genres">
        {#each j.genres as g (g)}<span class="tag">{g}</span>{/each}
      </div>
    {/if}
  {:else}
    <div class="entete">
      <span class="icone" aria-hidden="true">{ludo.plateforme ? ICONES_CATEGORIES[categorieDe(ludo.plateforme)] : catalogue ? '🛒' : '🎮'}</span>
      <h2>{ludo.plateforme ? nomAffiche(ludo.plateforme) : catalogue ? 'Catalogue Firehouse' : 'Ma ludothèque'}</h2>
      <p class="muted">
        {#if ludo.plateforme}
          {categorieDe(ludo.plateforme)} · {(plateforme?.jeux ?? 0).toLocaleString('fr-FR')} jeu(x)
        {:else}
          {ludo.totalLudotheque.toLocaleString('fr-FR')} jeu(x) sur {ludo.plateformes.length} plateforme(s)
        {/if}
      </p>
    </div>
    {#if ludo.plateforme}<FicheSysteme nom={ludo.plateforme} />{/if}
    <button class="btn hasard" onclick={jeuAuHasard} disabled={ludo.totalLudotheque === 0}>
      <span class="de" aria-hidden="true">🎲</span>
      Jeu au hasard
    </button>
    <p class="muted aide">Choisis un jeu dans la grille pour voir ses informations ici.</p>
  {/if}
</aside>

<style>
  .colonne {
    display: flex;
    flex-direction: column;
    gap: calc(12 * var(--u));
    overflow-y: auto;
    min-height: 0;
    padding: calc(4 * var(--u));
  }
  .jaquette {
    width: min(100%, calc(260 * var(--u)));
    align-self: center;
  }
  h2 {
    margin: 0;
    font-size: calc(22 * var(--u));
    line-height: 1.2;
  }
  .actions {
    display: grid;
    gap: calc(8 * var(--u));
  }
  .grand {
    min-height: calc(44 * var(--u));
    font-size: calc(14 * var(--u));
  }
  .sur-pc {
    justify-self: start;
    margin: 0;
    font-size: calc(13 * var(--u));
  }
  .progression {
    display: grid;
    gap: calc(8 * var(--u));
  }
  .progression p {
    margin: 0;
  }
  .etat {
    font-weight: 600;
  }
  .boutons {
    display: flex;
    gap: calc(8 * var(--u));
    flex-wrap: wrap;
  }
  .cx-kv dd {
    white-space: nowrap;
  }
  .genres {
    display: flex;
    flex-wrap: wrap;
    gap: calc(6 * var(--u));
  }
  .entete {
    text-align: center;
    padding: calc(20 * var(--u)) calc(10 * var(--u)) calc(6 * var(--u));
    background: linear-gradient(160deg, color-mix(in srgb, var(--accent2) 25%, transparent), color-mix(in srgb, var(--accent) 18%, transparent));
    border-radius: calc(14 * var(--u));
  }
  .entete .icone {
    font-size: calc(48 * var(--u));
  }
  .entete h2 {
    text-transform: uppercase;
    letter-spacing: 0.5px;
    margin-top: calc(8 * var(--u));
  }
  .hasard {
    flex-direction: column;
    min-height: calc(110 * var(--u));
    font-size: calc(13 * var(--u));
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }
  .de {
    font-size: calc(34 * var(--u));
  }
  .aide {
    text-align: center;
  }
</style>
