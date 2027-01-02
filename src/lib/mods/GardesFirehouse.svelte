<script lang="ts">
  // 📦 Contrat 1.79 partie D (30/12) : la section « 📦 Gardés par Firehouse » de « Trouver des mods » — les mods LOCAUX
  // du jeu de Nexus affiché (le lot Kingdom Hearts de Seb). Le MÊME composant au bureau et dans Taodbox : des boutons
  // ordinaires, atteints à la croix et pressés avec A (aucun écouteur de manette à part). Un bouton qui ne peut pas
  // servir reste focalisable (`aria-disabled`, jamais `disabled`) et désigne son motif ; aucune couleur en dur (jetons
  // de la charte). Une ligne par `mod_local` : deux mods du même nom restent deux lignes.
  import { nb } from './vortex';
  import type { ModsLocauxJeu } from './modsLocaux.svelte';
  // Contrat 1.79 B et C : les patchs KH et les scripts `.lua` (ouverts seulement quand Firehouse sert leur outil) —
  // « 🗑 Retirer » une fois posés, la vérification des fichiers due dite en une phrase (« 🛠 Vérifier avec Steam »,
  // « ✅ C'est fini »), « ⏳ » pendant la pose (jamais de pourcentage), le motif d'un échec en mots simples.
  import { auCanape } from '$lib/taodbox/canape';
  import { getContext } from 'svelte';
  import { selectionner } from '$lib/taodbox/manette.svelte';
  import { CLE_ECHAP_TM, estAffiche, type EchapTM } from './pageTriches';
  import {
    BOUTON_C_EST_FINI,
    BOUTON_CONFIRMER_QUAND_MEME,
    texteSuiviSteam,
    BOUTON_INSTALLER_LOCAL,
    BOUTON_REMPLACER,
    BOUTON_RETIRER_KH,
    BOUTON_VERIFIER_STEAM,
    detailLocal,
    etatLocal,
    LIGNE_A_REJOUER,
    LIGNE_INTERROMPUE,
    ligneHorsLigneLocaux,
    ligneRestesKh,
    motifLocal,
    PLAN_EN_LECTURE,
    REMPLACE_TITRE,
    SCRIPT_A_ACTIVER,
    sorteKh,
    texteAttenteKh,
    texteIntegrite,
    TITRE_GARDES,
  } from './modsLocaux';

  let { lx }: { lx: ModsLocauxJeu } = $props();
  const idHorsLigne = 'mods-gardes-hors-ligne';

  // Seb (30/12) : la section est REPLIÉE par défaut — une ligne-bouton « 📦 Gardés par Firehouse (N) ▾ » (aria-expanded ;
  // un bouton et non <details> : la croix de la manette n'atteint pas <summary>, même motif que les anciens mods). Un
  // clic ou A déplie ; Échap / B replie quand la sélection est dedans (l'unique écouteur de la coquille), puis la
  // sélection revient sur la ligne-bouton. Elle reste dépliée pendant une action, un geste KH dû ou un échec à lire.
  let section = $state<HTMLElement | null>(null);
  let bouton = $state<HTMLButtonElement | null>(null);

  function basculer() {
    if (lx.deplieForce) return;
    lx.deplie = !lx.deplie;
  }

  function replierDepuisDedans(): boolean {
    if (!lx.deplie || lx.deplieForce || !estAffiche(section)) return false;
    const actif = document.activeElement;
    if (!actif || actif === bouton || !section?.contains(actif)) return false;
    lx.deplie = false;
    if (auCanape()) selectionner(bouton);
    else bouton?.focus();
    return true;
  }

  const echapTM = getContext<EchapTM | undefined>(CLE_ECHAP_TM);
  $effect(() => {
    if (!echapTM) return;
    return echapTM.brancher({ echap: () => replierDepuisDedans() });
  });
</script>

{#if lx.mods.length || lx.erreur}
  <section class="gardes" aria-labelledby="mods-gardes-titre" data-gardes-firehouse bind:this={section}>
    {#if lx.mods.length}
      <h2 class="sous-titre" id="mods-gardes-titre">
        <button
          class="btn petit replier"
          bind:this={bouton}
          data-gardes-basculer
          aria-expanded={lx.ouverte}
          aria-controls="mods-gardes-contenu"
          aria-disabled={lx.deplieForce ? 'true' : undefined}
          onclick={basculer}>{`${TITRE_GARDES} (${nb(lx.mods.length)})`}<span aria-hidden="true">{lx.ouverte ? ' ▴' : ' ▾'}</span></button
        >
      </h2>
    {:else}
      <h2 class="sous-titre" id="mods-gardes-titre">{TITRE_GARDES}</h2>
    {/if}
    {#if lx.erreur}<p class="muted" data-gardes-erreur>⚠ {lx.erreur}</p>{/if}
    <div class="contenu" id="mods-gardes-contenu" hidden={!lx.ouverte}>
    {#if lx.ouverte}
    {#if lx.horsLigne && lx.gardeLe !== null}<p class="muted" id={idHorsLigne}>{ligneHorsLigneLocaux(lx.gardeLe)}</p>{/if}
    {#if lx.kh?.interrompu}<p data-kh-interrompu>{LIGNE_INTERROMPUE}</p>{/if}
    {#if lx.kh?.a_rejouer}<p data-kh-a-rejouer>{LIGNE_A_REJOUER}</p>{/if}
    {#if lx.kh && lx.kh.restes_octets > 0}<p class="muted" data-kh-restes>{ligneRestesKh(lx.kh.restes_octets)}</p>{/if}
    <ul class="gardes-liste">
      {#each lx.mods as m (m.mod_local)}
        {@const kh = sorteKh(m.sorte)}
        {@const e = etatLocal(m, lx.kh)}
        {@const motif = motifLocal(m, lx.kh) ?? (!kh && e === 'posable' && !m.pose && !lx.horsLigne ? (lx.motifPlan(m) ?? (lx.planPret(m) ? null : PLAN_EN_LECTURE)) : null)}
        {@const af = lx.aFaire[m.mod_local]}
        {@const ec = lx.echec[m.mod_local]}
        <li data-local={m.mod_local}>
          <div class="tete-garde">
            <strong>{m.nom}</strong>
            {#if kh && m.pose}
              <button
                class="btn petit"
                data-local-retirer={m.mod_local}
                aria-label={`${BOUTON_RETIRER_KH} : ${m.nom}`}
                aria-describedby={lx.horsLigne ? idHorsLigne : `local-detail-${m.mod_local}`}
                aria-disabled={lx.gesteKhDesactive() ? 'true' : undefined}
                onclick={() => {
                  if (lx.gesteKhDesactive()) return;
                  void lx.retirer(m);
                }}>{BOUTON_RETIRER_KH}</button
              >
            {:else if m.pose}
              <!-- Seb (31/12) : un mod gardé posé (archive) se retire aussi depuis sa carte, comme dans « 🧩 Installés ». -->
              <button
                class="btn petit"
                data-local-retirer={m.mod_local}
                aria-label={`${BOUTON_RETIRER_KH} : ${m.nom}`}
                aria-describedby={`local-detail-${m.mod_local}`}
                aria-disabled={lx.bloque ? 'true' : undefined}
                onclick={() => {
                  if (lx.bloque) return;
                  void lx.retirerPose(m);
                }}>{BOUTON_RETIRER_KH}</button
              >
            {:else if e === 'posable' && !m.pose}
              <button
                class="btn petit"
                data-local-installer={m.mod_local}
                aria-label={`${BOUTON_INSTALLER_LOCAL} : ${m.nom}`}
                aria-describedby={lx.horsLigne ? idHorsLigne : motif ? `local-motif-${m.mod_local}` : `local-detail-${m.mod_local}`}
                aria-disabled={lx.desactivee(m) ? 'true' : undefined}
                onclick={() => {
                  // Grisé mais focalisable (la manette ne le saute pas) : le geste est refusé ici et par la source.
                  if (lx.desactivee(m)) return;
                  void lx.installer(m);
                }}>{BOUTON_INSTALLER_LOCAL}</button
              >
            {/if}
          </div>
          <p class="muted" id={`local-detail-${m.mod_local}`}>{detailLocal(m)}{#if m.pose}{' · ✅ Posé par Frogtend'}{/if}</p>
          {#if motif}<p class="muted" id={`local-motif-${m.mod_local}`}>{motif}</p>{/if}
          {#if kh && lx.action === m.mod_local}<p data-kh-attente={m.mod_local}>{texteAttenteKh(m.nom, m.pose)}</p>{/if}
          {#if kh && m.pose && lx.kh?.a_activer.includes(m.mod_local)}<p data-kh-a-activer={m.mod_local}>{SCRIPT_A_ACTIVER}</p>{/if}
          {#if ec}
            <div class="kh-echec" data-kh-echec={m.mod_local}>
              <p>⚠ {ec.message ?? 'La pose n’a pas abouti. Rien n’a changé dans le jeu.'}</p>
              {#each ec.ecran as l, i (i)}<p class="muted ecran">{l}</p>{/each}
            </div>
          {/if}
          {#if af}
            {@const sv = lx.suiviSteam[m.mod_local]}
            {@const canape = auCanape()}
            {@const finiGrise = lx.gesteKhDesactive() || (!!af.steam_appid && sv?.etat !== 'fini')}
            <div class="remplace" data-kh-integrite={m.mod_local}>
              <p id={`local-integrite-${m.mod_local}`}>{texteIntegrite(af, canape)}</p>
              {#if sv}<p id={`local-suivi-${m.mod_local}`} data-kh-suivi={m.mod_local} aria-live="polite">{texteSuiviSteam(sv)}</p>{/if}
              <div class="gestes">
                {#if af.steam_appid}
                  <button
                    class="btn petit"
                    data-kh-verifier={m.mod_local}
                    aria-describedby={`local-integrite-${m.mod_local}`}
                    aria-disabled={lx.gesteKhDesactive() ? 'true' : undefined}
                    onclick={() => {
                      if (lx.gesteKhDesactive()) return;
                      void lx.verifier(m);
                    }}>{BOUTON_VERIFIER_STEAM}</button
                  >
                {/if}
                {#if !(af.steam_appid && canape)}
                  <!-- Au canapé, Steam suivi : aucun « C'est fini » à viser, Frogtend passe seul à la suite. -->
                  <button
                    class="btn petit"
                    data-kh-fini={m.mod_local}
                    aria-describedby={sv ? `local-suivi-${m.mod_local}` : `local-integrite-${m.mod_local}`}
                    aria-disabled={finiGrise ? 'true' : undefined}
                    onclick={() => {
                      if (finiGrise) return;
                      void lx.cestFini(m);
                    }}>{BOUTON_C_EST_FINI}</button
                  >
                {/if}
                {#if sv?.etat === 'attente' && sv.repli_permis}
                  <button
                    class="btn petit"
                    data-kh-repli={m.mod_local}
                    aria-describedby={`local-suivi-${m.mod_local}`}
                    aria-disabled={lx.gesteKhDesactive() ? 'true' : undefined}
                    onclick={() => {
                      if (lx.gesteKhDesactive()) return;
                      void lx.cestFini(m, true);
                    }}>{BOUTON_CONFIRMER_QUAND_MEME}</button
                  >
                {/if}
              </div>
            </div>
          {/if}
          {#if m.remplace_par}
            <div class="remplace">
              <p id={`local-remplace-${m.mod_local}`}>{REMPLACE_TITRE}</p>
              <button
                class="btn petit"
                data-local-remplacer={m.mod_local}
                aria-label={`${BOUTON_REMPLACER} : ${m.nom}`}
                aria-describedby={lx.horsLigne ? idHorsLigne : `local-remplace-${m.mod_local}`}
                aria-disabled={lx.remplacementDesactive() ? 'true' : undefined}
                onclick={() => {
                  if (lx.remplacementDesactive()) return;
                  void lx.prendreNouvelle(m);
                }}>{BOUTON_REMPLACER}</button
              >
            </div>
          {/if}
        </li>
      {/each}
    </ul>
    {/if}
    </div>
  </section>
{/if}

<style>
  .gardes {
    display: grid;
    gap: calc(6 * var(--u));
    padding: calc(10 * var(--u)) calc(12 * var(--u));
    border: 1px solid var(--line);
    border-radius: calc(10 * var(--u));
    background: var(--panel);
  }
  .sous-titre {
    font-size: calc(14 * var(--u));
  }
  .contenu {
    display: grid;
    gap: calc(6 * var(--u));
  }
  .contenu[hidden] {
    display: none;
  }
  .replier {
    font-size: inherit;
    font-weight: inherit;
  }
  .gardes-liste {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: calc(8 * var(--u));
  }
  .gardes-liste li {
    display: grid;
    gap: calc(2 * var(--u));
    padding-bottom: calc(6 * var(--u));
    border-bottom: 1px solid var(--line);
  }
  .gardes-liste li:last-child {
    border-bottom: none;
    padding-bottom: 0;
  }
  .gestes {
    display: flex;
    gap: calc(8 * var(--u));
    flex-wrap: wrap;
  }
  .kh-echec {
    display: grid;
    gap: calc(2 * var(--u));
    overflow-wrap: anywhere;
  }
  .ecran {
    font-family: var(--mono, monospace);
    font-size: calc(12 * var(--u));
  }
  .tete-garde,
  .remplace {
    display: flex;
    gap: calc(8 * var(--u));
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    overflow-wrap: anywhere;
  }
</style>
