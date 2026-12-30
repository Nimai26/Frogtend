<script lang="ts">
  // 📦 Contrat 1.79 partie D (30/12) : la section « 📦 Gardés par Firehouse » de « Trouver des mods » — les mods LOCAUX
  // du jeu de Nexus affiché (le lot Kingdom Hearts de Seb). Le MÊME composant au bureau et dans Taodbox : des boutons
  // ordinaires, atteints à la croix et pressés avec A (aucun écouteur de manette à part). Un bouton qui ne peut pas
  // servir reste focalisable (`aria-disabled`, jamais `disabled`) et désigne son motif ; aucune couleur en dur (jetons
  // de la charte). Une ligne par `mod_local` : deux mods du même nom restent deux lignes.
  import { nb } from './vortex';
  import type { ModsLocauxJeu } from './modsLocaux.svelte';
  import { BOUTON_INSTALLER_LOCAL, BOUTON_REMPLACER, detailLocal, etatLocal, ligneHorsLigneLocaux, motifLocal, PLAN_EN_LECTURE, REMPLACE_TITRE, TITRE_GARDES } from './modsLocaux';

  let { lx }: { lx: ModsLocauxJeu } = $props();
  const idHorsLigne = 'mods-gardes-hors-ligne';
</script>

{#if lx.mods.length || lx.erreur}
  <section class="gardes" aria-labelledby="mods-gardes-titre" data-gardes-firehouse>
    <h2 class="sous-titre" id="mods-gardes-titre">{TITRE_GARDES}{#if lx.mods.length}{` (${nb(lx.mods.length)})`}{/if}</h2>
    {#if lx.erreur}<p class="muted" data-gardes-erreur>⚠ {lx.erreur}</p>{/if}
    {#if lx.horsLigne && lx.gardeLe !== null}<p class="muted" id={idHorsLigne}>{ligneHorsLigneLocaux(lx.gardeLe)}</p>{/if}
    <ul class="gardes-liste">
      {#each lx.mods as m (m.mod_local)}
        {@const e = etatLocal(m)}
        {@const motif = motifLocal(m) ?? (e === 'posable' && !m.pose && !lx.horsLigne ? (lx.motifPlan(m) ?? (lx.planPret(m) ? null : PLAN_EN_LECTURE)) : null)}
        <li data-local={m.mod_local}>
          <div class="tete-garde">
            <strong>{m.nom}</strong>
            {#if e === 'posable' && !m.pose}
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
