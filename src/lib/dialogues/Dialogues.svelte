<script lang="ts">
  // Affiche la pile des fenêtres maison et les toasts. À poser une seule fois, dans la mise en page.
  import { annulerDessus, fermerToast, MESSAGE_ARRET_ATTENTE, pile, valeursAccord, type Dialogue } from './fenetres.svelte';
  import { retenirFocus } from './focus';
  import { aucune, basculer as basculerFomod, choixCoches, cleEtape, cochesInitiales, estRadio, premierNouveau, refusFomod, rienCoche, type EtapeFomodFenetre } from './fomod';
  import { motifDuRefus } from './messages';
  import { tick } from 'svelte';
  import { elementChoisi, marquer, prendreLaFenetre, selectionner, taodbox, type CommandeFenetre } from '$lib/taodbox/manette.svelte';
  import { autourDuCurseur, caractereTape, deplacerCurseur, disposition, effacerApres, effacerAvant, effacerUne, inserer, longueur, voisinTouche, type Saisie, type Touche } from './clavier';
  import { filtrerOptions, SEUIL_FILTRE } from './filtre';
  import FenetreOptionsLancement from './FenetreOptionsLancement.svelte';
  import FenetreReglagesConseilles from './FenetreReglagesConseilles.svelte';

  // Texte en cours de saisie de la fenêtre « Demander », par identifiant de fenêtre.
  let saisies = $state<Record<number, string>>({});
  /** Le texte cherché dans une longue liste de choix (par fenêtre). */
  let filtres = $state<Record<number, string>>({});

  const dessus = $derived(pile.dialogues.at(-1));

  // « Appuie sur une touche » : pourquoi la dernière touche n'est pas possible, par fenêtre.
  let refusTouche = $state<Record<number, string>>({});

  // Fenêtre « touche » au-dessus : le clavier est à elle seule (phase de capture : Échap, Entrée, Tab n'agissent
  // plus ailleurs). La touche est rendue à son RELÂCHEMENT. Une fausse touche de la manette (sans `code`) est ignorée.
  $effect(() => {
    const d = dessus;
    if (!d || d.sorte !== 'touche') return;
    let attendue: { code: string; key: string } | null = null;
    const bas = (e: KeyboardEvent) => {
      if (!e.code) return;
      e.preventDefault();
      e.stopImmediatePropagation();
      if (e.repeat) return;
      // Deux touches à la fois (AltGr = Ctrl + Alt droite sous Windows) : on recommence.
      if (attendue) {
        attendue = null;
        refusTouche[d.id] = 'Une seule touche à la fois : appuie de nouveau.';
        return;
      }
      const refus = d.verifier({ code: e.code, key: e.key });
      if (refus) refusTouche[d.id] = refus;
      else {
        delete refusTouche[d.id];
        attendue = { code: e.code, key: e.key };
      }
    };
    const haut = (e: KeyboardEvent) => {
      if (!e.code) return;
      e.preventDefault();
      e.stopImmediatePropagation();
      if (attendue && e.code === attendue.code) d.fermer(attendue);
    };
    // La fenêtre perd la main entre l'appui et le relâchement : cette touche ne compte plus.
    const oubli = () => (attendue = null);
    window.addEventListener('keydown', bas, true);
    window.addEventListener('keyup', haut, true);
    window.addEventListener('blur', oubli);
    return () => {
      window.removeEventListener('keydown', bas, true);
      window.removeEventListener('keyup', haut, true);
      window.removeEventListener('blur', oubli);
    };
  });

  // ---- MS3b : le clavier à la manette (`saisir`). ----
  type Clavier = Extract<Dialogue, { sorte: 'clavier' }>;

  /** Le texte et le curseur changent ensemble. */
  function poser(d: Clavier, s: Saisie) {
    d.texte = s.texte;
    d.curseur = s.curseur;
  }
  /** Une touche de la grille appuyée (A, clic, ou Entrée / Espace du clavier physique quand elle a le focus : le clic
   * natif du bouton) : elle devient la touche qui reçoit Tab. */
  function appuyer(d: Clavier, t: Touche, i: number) {
    d.touche = i;
    d.colonne = null;
    if (t.sorte === 'car') poser(d, inserer(d, caractereTape(t.car, d.majuscules), d.max));
    else if (t.sorte === 'maj') d.majuscules = !d.majuscules;
    else if (t.sorte === 'espace') poser(d, inserer(d, ' ', d.max));
    else if (t.sorte === 'effacer') poser(d, effacerUne(d));
    else d.fermer(d.texte);
  }

  /** La manette dans le clavier, tant qu'il est la fenêtre du dessus : la croix dans la grille (en boucle), B efface puis
   * ferme, LB / RB le curseur, Y une espace, Start valide ; A reste à la navigation (il « clique » la touche choisie).
   * La touche choisie se lit au moment de la commande (`elementChoisi`), jamais par l'événement `focus`. */
  function manetteClavier(noeud: HTMLElement, d: Clavier) {
    const fenetre = noeud.closest('[role="dialog"]') ?? noeud;
    const touches = disposition(d.libelleValider, d.etendu);
    const rendre = prendreLaFenetre(fenetre, (c: CommandeFenetre) => {
      if (c === 'retour') {
        if (d.texte) poser(d, effacerUne(d));
        else d.fermer(null);
        return true;
      }
      if (c === 'precedent' || c === 'suivant') {
        poser(d, deplacerCurseur(d, c === 'suivant' ? 1 : -1));
        return true;
      }
      if (c === 'y') {
        poser(d, inserer(d, ' ', d.max));
        return true;
      }
      if (c === 'start') {
        d.fermer(d.texte);
        return true;
      }
      if (c === 'haut' || c === 'bas' || c === 'gauche' || c === 'droite') {
        const choisi = elementChoisi(noeud, document.activeElement) as HTMLElement | null;
        const i = choisi?.dataset.touche !== undefined ? Number(choisi.dataset.touche) : NaN;
        // Hors de la grille (le champ, « Annuler ») : la navigation habituelle.
        if (Number.isNaN(i)) return false;
        const v = voisinTouche(touches, i, c, d.colonne);
        d.touche = v.index;
        d.colonne = v.colonne;
        selectionner(noeud.querySelector<HTMLElement>(`[data-touche="${v.index}"]`));
        return true;
      }
      return false;
    });
    return { destroy: rendre };
  }

  // Le clavier physique dans la fenêtre « clavier » du dessus (phase de capture : les flèches du champ ne naviguent pas).
  // Un caractère s'ajoute au curseur, où que soit le focus dans la fenêtre — sauf Espace sur un bouton (une touche de la
  // grille, « Annuler ») : elle le clique, comme partout. Retour arrière / Suppr effacent ; Début / Fin, et les flèches
  // gauche / droite DANS le champ, déplacent le curseur. Au bureau, les flèches sur une touche de la grille vont à la
  // voisine (en boucle, comme la croix). Au canapé, Échap fait comme B (Steam, en configuration bureau, change B en
  // Échap) : une lettre de moins, et la fenêtre ne se ferme que texte vide ; au bureau, Échap annule (`surTouche`).
  // Entrée reste à `surTouche`.
  $effect(() => {
    const d = dessus;
    if (!d || d.sorte !== 'clavier') return;
    const bas = (e: KeyboardEvent) => {
      if (e.defaultPrevented || e.isComposing) return;
      // Les raccourcis (Ctrl + lettre, Windows) ne sont pas du texte ; AltGr (Ctrl + Alt) en est.
      if (e.metaKey || (e.ctrlKey && !e.altKey)) return;
      const cible = e.target as HTMLElement | null;
      const dansLeChamp = !!cible?.closest?.('[data-champ-clavier]');
      if (e.key === 'Escape') {
        if (!taodbox.actif) return;
        e.preventDefault();
        e.stopImmediatePropagation();
        if (d.texte) poser(d, effacerUne(d));
        else d.fermer(null);
        return;
      }
      const fleches: Record<string, 'haut' | 'bas' | 'gauche' | 'droite'> = { ArrowUp: 'haut', ArrowDown: 'bas', ArrowLeft: 'gauche', ArrowRight: 'droite' };
      const indexTouche = cible?.dataset?.touche !== undefined ? Number(cible.dataset.touche) : NaN;
      if (!taodbox.actif && fleches[e.key] && !Number.isNaN(indexTouche)) {
        e.preventDefault();
        e.stopImmediatePropagation();
        const v = voisinTouche(disposition(d.libelleValider, d.etendu), indexTouche, fleches[e.key], d.colonne);
        d.touche = v.index;
        d.colonne = v.colonne;
        cible?.closest('.clavier')?.querySelector<HTMLElement>(`[data-touche="${v.index}"]`)?.focus();
        return;
      }
      // Espace sur un bouton : son clic natif (la touche choisie, « Annuler »), jamais une espace tapée.
      if (e.key === ' ' && cible?.tagName === 'BUTTON') return;
      let s: Saisie | null = null;
      if ([...e.key].length === 1) s = inserer(d, e.key, d.max);
      else if (e.key === 'Backspace') s = effacerAvant(d);
      else if (e.key === 'Delete') s = effacerApres(d);
      else if (e.key === 'Home') s = deplacerCurseur(d, 'debut');
      else if (e.key === 'End') s = deplacerCurseur(d, 'fin');
      else if (dansLeChamp && (e.key === 'ArrowLeft' || e.key === 'ArrowRight')) s = deplacerCurseur(d, e.key === 'ArrowRight' ? 1 : -1);
      if (!s) return;
      e.preventDefault();
      e.stopImmediatePropagation();
      poser(d, s);
    };
    // Coller dans la fenêtre : le texte du presse-papiers, sur une ligne.
    const coller = (e: ClipboardEvent) => {
      const t = e.clipboardData?.getData('text') ?? '';
      if (!t) return;
      e.preventDefault();
      poser(d, inserer(d, t.replace(/\s+/g, ' '), d.max));
    };
    window.addEventListener('keydown', bas, true);
    window.addEventListener('paste', coller, true);
    return () => {
      window.removeEventListener('keydown', bas, true);
      window.removeEventListener('paste', coller, true);
    };
  });

  /** Les cases cochées d'une fenêtre « Cocher » (par fenêtre ; au départ, celles qu'elle a reçues). */
  let cases = $state<Record<number, boolean[]>>({});
  const cochees = (d: Extract<Dialogue, { sorte: 'cocher' }>) => cases[d.id] ?? d.coches;
  const valeursCochees = (d: Extract<Dialogue, { sorte: 'cocher' }>) => d.options.filter((_, i) => cochees(d)[i]).map((o) => o.valeur);
  /** MS3a : déplie (ou replie) le détail d'un accord ; déplié, il est amené en vue SANS déplacer le focus (il reste sur
   * le bouton « Voir le détail »). */
  async function basculerDetail(d: Extract<Dialogue, { sorte: 'accord' }>) {
    d.ouvert = !d.ouvert;
    if (!d.ouvert) return;
    await tick();
    document.getElementById(`dlg-detail-${d.id}`)?.scrollIntoView?.({ block: 'nearest' });
  }

  function basculer(d: Extract<Dialogue, { sorte: 'cocher' }>, i: number) {
    const l = [...cochees(d)];
    l[i] = !l[i];
    cases[d.id] = l;
  }
  /** « Tout cocher » / « Tout décocher ». */
  function tout(d: Extract<Dialogue, { sorte: 'cocher' }>, oui: boolean) {
    cases[d.id] = d.options.map(() => oui);
  }

  type Fomod = Extract<Dialogue, { sorte: 'fomod' }>;
  /** M2c : un appui sur une option (rien pendant un rappel). */
  function cocherFomod(d: Fomod, e: EtapeFomodFenetre, id: string) {
    if (d.enRappel) return;
    d.coches = basculerFomod(e, d.coches, id);
    d.refus = null;
  }
  function aucuneFomod(d: Fomod, e: EtapeFomodFenetre) {
    if (d.enRappel) return;
    d.coches = aucune(e, d.coches);
    d.refus = null;
  }
  /** « Continuer ▸ » : refusé sur place s'il manque un choix (dit) ; sinon Firehouse est rappelé avec TOUS les choix. */
  async function continuerFomod(d: Fomod) {
    if (d.enRappel) return;
    const r = refusFomod(d.etapes, d.coches);
    if (r) {
      d.refus = r;
      return;
    }
    const choix = choixCoches(d.etapes, d.coches);
    d.enRappel = true;
    d.refus = null;
    try {
      const rep = await d.rappel(choix);
      if (!pile.dialogues.some((x) => x.id === d.id)) return;
      if (rep.sorte === 'fini') {
        d.fermer(choix);
        return;
      }
      if (rep.sorte === 'refus') {
        d.refus = rep.detail;
        return;
      }
      const avant = d.etapes;
      d.coches = cochesInitiales(rep.etapes, d.coches);
      d.etapes = rep.etapes;
      d.focusSur = premierNouveau(avant, rep.etapes);
    } catch (x) {
      d.refus = `Firehouse n’a pas pu répondre : ${motifDuRefus(x)}`;
    } finally {
      d.enRappel = false;
    }
    if (d.focusSur) {
      await tick();
      const id = d.focusSur;
      selectionner([...document.querySelectorAll<HTMLElement>('[data-choix-fomod]')].find((e) => e.dataset.choixFomod === id));
      d.focusSur = null;
    }
  }

  function valider(d: Dialogue) {
    if (d.sorte === 'fomod') {
      void continuerFomod(d);
      return;
    }
    if (d.sorte === 'cocher') {
      const v = valeursCochees(d);
      if (v.length && !d.refus?.(v)) d.fermer(v);
    } else if (d.sorte === 'accord') d.fermer(valeursAccord(d));
    else if (d.sorte === 'confirmer' || d.sorte === 'rejoindre') d.fermer(true);
    else if (d.sorte === 'demander') d.fermer(saisies[d.id] ?? d.valeur);
    else if (d.sorte === 'clavier') d.fermer(d.texte);
    else if (d.sorte === 'informer') d.fermer();
    // Lot C4c-3 : Entrée (ou A) sur une fenêtre d'attente qui a perdu le focus : « Annuler », son seul bouton.
    else if (d.sorte === 'attente') annulerDessus();
  }

  /** La marque de la manette (`data-choisi`) : seulement quand la manette pilote cette fenêtre (Taodbox, menu en jeu).
   * À la souris, au bureau, aucun contour ne doit rester après un clic (revue UI, 12/12). */
  function marquerSiManette(e: HTMLElement) {
    if (taodbox.actif) marquer(e);
  }

  // Seule la fenêtre du dessus écoute le clavier.
  function surTouche(e: KeyboardEvent) {
    if (!dessus) return;
    if (e.key === 'Escape') {
      e.preventDefault();
      annulerDessus();
    } else if (e.key === 'Enter' && dessus.sorte !== 'choisir') {
      const cible = e.target as HTMLElement;
      if (cible.tagName === 'TEXTAREA' || cible.tagName === 'BUTTON') return;
      e.preventDefault();
      valider(dessus);
    }
  }
</script>

<svelte:window onkeydown={surTouche} />

{#each pile.dialogues as d (d.id)}
  <!-- Lot C4c-3 : le voile d'une fenêtre d'attente ne fait rien (un clic à côté n'arrête jamais un travail). -->
  <!-- M2c : la fenêtre des choix d'un mod ne se ferme pas non plus d'un clic à côté (les choix faits seraient perdus). -->
  <div class="voile" role="presentation" onclick={(e) => e.target === e.currentTarget && d === dessus && d.sorte !== 'attente' && d.sorte !== 'fomod' && annulerDessus()}>
    <div
      class="boite"
      role={d.sorte === 'confirmer' || d.sorte === 'accord' || d.sorte === 'informer' || d.sorte === 'conflit' || d.sorte === 'cestToi' || d.sorte === 'attente' || d.sorte === 'rejoindre'
        ? 'alertdialog'
        : 'dialog'}
      aria-modal="true"
      aria-busy={d.sorte === 'attente' ? 'true' : undefined}
      aria-labelledby="dlg-titre-{d.id}"
      aria-describedby={d.sorte === 'attente'
        ? `dlg-message-${d.id}`
        : d.sorte === 'accord'
          ? `dlg-lignes-${d.id}${d.alertes.length ? ` dlg-alertes-${d.id}` : ''}`
          : undefined}
      inert={d !== dessus}
      use:retenirFocus={{ marquer: marquerSiManette }}
    >
      <h2 id="dlg-titre-{d.id}">{d.titre}</h2>
      {#if d.sorte === 'attente'}
        <!-- Lot C4c-3 : la phrase (celle de l'arrêt après « Annuler ») et une barre « en cours », sans valeur. -->
        <p class="message" id="dlg-message-{d.id}" aria-live="polite">{d.enArret ? (d.messageArret ?? MESSAGE_ARRET_ATTENTE) : (d.message ?? '')}</p>
        <div class="bar indeterminee" role="progressbar" aria-label={d.titre} aria-valuemin="0" aria-valuemax="100"><span></span></div>
      {:else if d.message}<p class="message">{d.message}</p>{/if}

      {#if d.sorte === 'demander'}
        {#if d.multiligne}
          <textarea rows="5" value={d.valeur} maxlength={d.longueurMax} oninput={(e) => (saisies[d.id] = e.currentTarget.value)}></textarea>
        {:else}
          <input
            type={d.masque ? 'password' : 'text'}
            maxlength={d.longueurMax}
            autocomplete="off"
            spellcheck="false"
            value={d.valeur}
            oninput={(e) => (saisies[d.id] = e.currentTarget.value)}
          />
        {/if}
      {/if}

      {#if d.sorte === 'clavier'}
        {@const [avant, apres] = autourDuCurseur(d)}
        <!-- MS3b : le clavier à la manette. Le champ (focalisé d'office au bureau : on y tape) montre le texte et le
             curseur ; la grille ABC est faite de vrais boutons, un seul reçoit Tab (focus en roulement) ; au canapé, la
             sélection part de « a ». Rien n'est branché sur onfocus. -->
        <div class="clavier" use:manetteClavier={d}>
          <div
            class="champ-clavier"
            role="textbox"
            aria-readonly="true"
            tabindex="0"
            aria-label={d.titre}
            aria-describedby={d.aide ? `dlg-aide-${d.id}` : undefined}
            data-champ-clavier
            data-premier={taodbox.actif ? undefined : ''}
          >
            <output aria-live="polite">{avant}<span class="curseur" aria-hidden="true"></span>{apres}</output>
          </div>
          {#if d.aide || d.max !== undefined}
            <p class="muted aide-clavier">
              {#if d.aide}<span id="dlg-aide-{d.id}">{d.aide}</span>{/if}
              {#if d.max !== undefined}<span class="compte">{longueur(d.texte)} / {d.max}</span>{/if}
            </p>
          {/if}
          <div class="grille-clavier" role="group" aria-label="Clavier">
            {#each disposition(d.libelleValider, d.etendu) as t, i (i)}
              <!-- Majuscules allumées : les lettres s'affichent (et se disent) en majuscules ; « ⇧ Maj » est une bascule
                   (aria-pressed). -->
              <button
                class="btn touche-clavier"
                class:primary={t.sorte === 'valider'}
                style:grid-column="span {t.largeur}"
                tabindex={i === d.touche ? 0 : -1}
                aria-label={t.sorte === 'car' && t.nom && d.majuscules && t.car !== t.car.toUpperCase() ? `${t.nom} majuscule` : t.nom}
                aria-pressed={t.sorte === 'maj' ? (d.majuscules ? 'true' : 'false') : undefined}
                data-touche={i}
                data-premier={taodbox.actif && i === d.touche ? '' : undefined}
                onclick={() => appuyer(d, t, i)}>{t.sorte === 'car' ? caractereTape(t.libelle, d.majuscules) : t.libelle}</button
              >
            {/each}
          </div>
          {#if taodbox.actif}
            <p class="muted aide-clavier aide-manette">Ⓐ taper · Ⓑ effacer (vide : fermer) · LB / RB : déplacer · Ⓨ espace · Start {d.libelleValider.toLowerCase()}</p>
          {/if}
        </div>
      {/if}

      {#if d.sorte === 'touche'}
        <!-- Le focus va ICI (jamais sur « Annuler » : Entrée y serait prise pour annuler, alors qu'elle est lue). -->
        <p class="attente" tabindex="-1" data-premier aria-live="polite">{refusTouche[d.id] ?? '⌨ En attente d’une touche…'}</p>
      {/if}

      {#if d.sorte === 'optionsLancement'}
        <FenetreOptionsLancement {d} />
      {/if}

      {#if d.sorte === 'reglagesConseilles'}
        <FenetreReglagesConseilles {d} />
      {/if}

      {#if d.sorte === 'choisir'}
        {#if d.case}
          {@const cas = d.case}
          <!-- M4a : une case (interrupteur maison, jamais un input natif) ; A ou Entrée la coche ou la décoche. -->
          <button
            class="btn case"
            role="switch"
            aria-checked={cas.coche}
            onclick={() => {
              cas.coche = !cas.coche;
              cas.changer(cas.coche);
            }}><span aria-hidden="true">{cas.coche ? '☑' : '☐'}</span> {cas.libelle}</button
          >
        {/if}
        {#if d.options.length === 0}
          <p class="muted">Aucun choix possible pour l'instant.</p>
        {:else}
          {@const montrees = d.options.length > SEUIL_FILTRE ? filtrerOptions(d.options, filtres[d.id] ?? '') : d.options}
          {#if d.options.length > SEUIL_FILTRE}
            <input
              class="filtre"
              type="search"
              placeholder="🔎 Chercher…"
              aria-label="Chercher dans la liste"
              value={filtres[d.id] ?? ''}
              oninput={(e) => (filtres[d.id] = e.currentTarget.value)}
            />
            <p class="muted">{montrees.length ? `${montrees.length} sur ${d.options.length}` : 'Aucun choix ne correspond : essaie un autre mot.'}</p>
          {/if}
          <ul class="choix">
            {#each montrees as o (o)}
              <li>
                <button class="btn option" class:avec-image={!!o.image} data-premier={o.premier ? '' : undefined} onclick={() => d.fermer(o.valeur)}>
                  {#if o.image}
                    <!-- MS3c : l'aperçu d'un preset, de taille fixe (rien ne bouge quand il arrive) ; introuvable : caché. -->
                    <img class="option-image" src={o.image} alt={o.imageAlt ?? ''} loading="lazy" onerror={(e) => ((e.currentTarget as HTMLImageElement).hidden = true)} />
                    <span class="option-textes">
                      <span>{o.libelle}</span>
                      {#if o.detail}<span class="muted">{o.detail}</span>{/if}
                    </span>
                  {:else}
                    <span>{o.libelle}</span>
                    {#if o.detail}<span class="muted">{o.detail}</span>{/if}
                  {/if}
                </button>
              </li>
            {/each}
          </ul>
        {/if}
      {/if}

      {#if d.sorte === 'fomod'}
        <!-- M2c : une étape = un groupe ; radio (une, au plus une) ou cases (au moins une, plusieurs) ; jamais d'input
             natif ; la description toujours visible ; pendant le rappel, aria-disabled (le focus reste où il est). -->
        <div class="fomod" aria-busy={d.enRappel ? 'true' : undefined}>
          {#each d.etapes as e, ie (cleEtape(e, ie))}
            <fieldset class="etape-fomod">
              <legend>{e.titre}</legend>
              <div role={estRadio(e) ? 'radiogroup' : 'group'} aria-label={e.titre}>
                {#each e.choix as c, ic (c.id)}
                  <button
                    class="btn option"
                    role={estRadio(e) ? 'radio' : 'checkbox'}
                    aria-checked={!!d.coches[c.id]}
                    aria-disabled={d.enRappel ? 'true' : undefined}
                    data-choix-fomod={c.id}
                    data-premier={ie === 0 && ic === 0 ? '' : undefined}
                    onclick={() => cocherFomod(d, e, c.id)}
                  >
                    <span>
                      <span aria-hidden="true">{estRadio(e) ? (d.coches[c.id] ? '◉' : '○') : d.coches[c.id] ? '☑' : '☐'}</span>
                      {c.libelle}{#if c.conseille}<span class="conseille"> ⭐ conseillé</span>{/if}
                    </span>
                    {#if c.description}<span class="muted description-fomod">{c.description}</span>{/if}
                  </button>
                {/each}
                {#if e.selection === 'au_plus_une'}
                  <button
                    class="btn option"
                    role="radio"
                    aria-checked={e.choix.every((c) => !d.coches[c.id])}
                    aria-disabled={d.enRappel ? 'true' : undefined}
                    onclick={() => aucuneFomod(d, e)}
                  >
                    <span><span aria-hidden="true">{e.choix.every((c) => !d.coches[c.id]) ? '◉' : '○'}</span> Aucune</span>
                  </button>
                {/if}
              </div>
            </fieldset>
          {/each}
        </div>
        {#if rienCoche(d.etapes, d.coches)}<p class="muted">Tu n’as rien coché : rien ne sera installé.</p>{/if}
        {#if d.enRappel}<p class="muted" aria-live="polite">⏳ Firehouse prépare la suite…</p>{/if}
        {#if d.refus}<p class="refus" role="alert">{d.refus}</p>{/if}
      {/if}

      {#if d.sorte === 'accord'}
        <!-- MS3a : l'accord court. Les alertes ne se replient jamais ; une case est un bouton role=checkbox (A coche) ; le
             détail se déplie par UN bouton aria-expanded qui reste en place (le focus ne bouge pas) ; rien sur onfocus. -->
        <div class="accord">
          <div class="lignes-accord" id="dlg-lignes-{d.id}">
            {#each d.lignes as l, i (i)}<p class="ligne-accord">{l}</p>{/each}
          </div>
          {#if d.alertes.length}
            <div class="alertes-accord" id="dlg-alertes-{d.id}">
              {#each d.alertes as a, i (i)}<p>{a}</p>{/each}
            </div>
          {/if}
          {#if d.elements.length}
            <ul class="choix" role="group" aria-label={d.libelleGroupe}>
              {#each d.elements as e, i (i)}
                <li>
                  {#if e.coche === null}
                    <p class="element-accord">
                      <span>{e.libelle}</span>
                      {#if e.detail}<span class="muted">{e.detail}</span>{/if}
                    </p>
                  {:else}
                    <button class="btn option" role="checkbox" aria-checked={e.coche} onclick={() => (e.coche = !e.coche)}>
                      <span><span aria-hidden="true">{e.coche ? '☑' : '☐'}</span> {e.libelle}</span>
                      {#if e.detail}<span class="muted">{e.detail}</span>{/if}
                    </button>
                  {/if}
                </li>
              {/each}
            </ul>
          {/if}
          {#if d.detail.length}
            <button class="btn detail-bouton" aria-expanded={d.ouvert} aria-controls="dlg-detail-{d.id}" onclick={() => basculerDetail(d)}>
              📋 {d.ouvert ? 'Cacher le détail' : 'Voir le détail'}
            </button>
            <div class="detail-accord" id="dlg-detail-{d.id}" hidden={!d.ouvert}>
              {#each d.detail as l, i (i)}<p>{l}</p>{/each}
            </div>
          {/if}
        </div>
      {/if}

      {#if d.sorte === 'rejoindre'}
        <!-- SV4 : des étapes numérotées ; une valeur (adresse, mot de passe) en grand, à chasse fixe, sélectionnable. -->
        <ol class="etapes">
          {#each d.etapes as e, i (i)}
            <li>
              <span>{e.texte}</span>
              {#if e.valeur}<code class="valeur-grande">{e.valeur}</code>{/if}
            </li>
          {/each}
        </ol>
      {/if}

      {#if d.sorte === 'conflit'}
        <!-- Lot S5 : deux colonnes, jamais un chemin ni une empreinte ; le badge seulement quand c'est sûr. -->
        <div class="conflit">
          {#each d.colonnes as c, i (i)}
            <section class="colonne" aria-label={c.titre}>
              <h3>{c.titre}</h3>
              {#if c.recente}<p class="recente">⭐ la plus récente</p>{/if}
              {#each c.lignes as l, j (j)}<p>{l}</p>{/each}
            </section>
          {/each}
        </div>
      {/if}

      {#if d.sorte === 'cocher'}
        {#if d.toutCocher}
          <div class="actions tout">
            <button class="btn" onclick={() => tout(d, true)}>Tout cocher</button>
            <button class="btn" onclick={() => tout(d, false)}>Tout décocher</button>
          </div>
        {/if}
        <ul class="choix" role="group" aria-labelledby="dlg-titre-{d.id}">
          {#each d.options as o, i (o)}
            <li>
              <!-- Le focus d'office reste sur la première case (pas sur « Tout cocher », au-dessus). -->
              <button class="btn option" role="checkbox" aria-checked={cochees(d)[i]} data-premier={d.toutCocher && i === 0 ? '' : undefined} onclick={() => basculer(d, i)}>
                <span><span aria-hidden="true">{cochees(d)[i] ? '☑' : '☐'}</span> {o.libelle}</span>
                {#if o.detail}<span class="muted">{o.detail}</span>{/if}
              </button>
            </li>
          {/each}
        </ul>
        {#if d.resume}<p class="muted" aria-live="polite">{d.resume(valeursCochees(d))}</p>{/if}
        {#if d.refus?.(valeursCochees(d))}<p class="refus" role="alert">{d.refus(valeursCochees(d))}</p>{/if}
      {/if}

      <div class="actions">
        {#if d.sorte === 'informer'}
          <button class="btn primary" data-valider onclick={() => d.fermer()}>OK</button>
        {:else if d.sorte === 'conflit'}
          <button class="btn primary" data-premier onclick={() => d.fermer('ici')}>Garder celle de ce PC</button>
          <button class="btn" onclick={() => d.fermer('firehouse')}>Reprendre celle de Firehouse</button>
          <button class="btn" onclick={() => d.fermer('plus_tard')}>Décider plus tard</button>
        {:else if d.sorte === 'attente'}
          <!-- Lot C4c-3 : le seul bouton, focalisé d'office ; pendant l'arrêt, il garde le focus mais ne fait plus rien. -->
          <button class="btn" data-premier aria-disabled={d.enArret ? 'true' : undefined} onclick={annulerDessus}>{d.enArret ? 'Arrêt…' : (d.libelleAnnuler ?? 'Annuler')}</button>
        {:else if d.sorte === 'rejoindre'}
          <!-- SV4 : « Lancer » a le focus d'office ; « Copier » (bureau) agit sans fermer. -->
          {#if d.copier}<button class="btn" onclick={() => d.copier?.action()}>{d.copier.libelle}</button>{/if}
          <button class="btn" onclick={annulerDessus}>Annuler</button>
          <button class="btn primary" data-valider onclick={() => d.fermer(true)}>{d.libelleValider}</button>
        {:else if d.sorte === 'optionsLancement'}
          <!-- ZR1-d/e : rien à valider (chaque ligne agit seule) : un seul bouton pour fermer. U1 (relecture du 18/12) :
               il a le focus d'arrivée quand on ne peut rien ajouter (le premier `data-premier` du DOM l'emporte : celui
               du contenu, s'il y en a un) ; jamais « 🗑 Retirer ». -->
          <button class="btn" data-fermer-options data-premier onclick={annulerDessus}>Fermer</button>
        {:else if d.sorte === 'reglagesConseilles'}
          <!-- ZR2 : rien à valider (chaque bouton agit seul) ; « Fermer » a le focus d'arrivée (jamais « Appliquer » ni
               « Remettre comme avant »). -->
          <button class="btn" data-fermer-reglages data-premier aria-disabled={d.enCours ? 'true' : undefined} onclick={annulerDessus}>Fermer</button>
        {:else if d.sorte === 'cestToi'}
          <!-- Lot S7 : « Décider plus tard » a le focus d'office (jamais une réponse pour quelqu'un d'autre par deux appuis). -->
          <button class="btn primary" onclick={() => d.fermer('oui')}>Oui, c’est moi</button>
          <button class="btn" onclick={() => d.fermer('non')}>Non</button>
          <button class="btn" data-premier onclick={() => d.fermer('plus_tard')}>Décider plus tard</button>
        {:else}
          {#if !(d.sorte === 'choisir' && d.sansAnnuler)}
            <button class="btn" data-premier={(d.sorte === 'confirmer' && (d.danger || d.focusAnnuler)) || (d.sorte === 'accord' && d.focusAnnuler) ? '' : undefined}
              onclick={annulerDessus}
            >
              {d.sorte === 'confirmer' && d.libelleAnnuler ? d.libelleAnnuler : 'Annuler'}
            </button>
          {/if}
          {#if d.sorte === 'accord'}
            <button class="btn primary" data-valider onclick={() => d.fermer(valeursAccord(d))}>{d.libelleValider}</button>
          {:else if d.sorte === 'confirmer'}
            <button class="btn {d.danger ? 'danger' : 'primary'}" data-valider onclick={() => d.fermer(true)}>
              {d.libelleValider}
            </button>
          {:else if d.sorte === 'demander'}
            <button class="btn primary" data-valider onclick={() => valider(d)}>{d.libelleValider}</button>
          {:else if d.sorte === 'clavier'}
            <!-- MS3b : la validation est la touche ✓ de la grille (et Start) ; ici, seulement « Annuler ». -->
          {:else if d.sorte === 'cocher'}
            <button class="btn primary" disabled={valeursCochees(d).length === 0 || !!d.refus?.(valeursCochees(d))} onclick={() => valider(d)}>{d.libelleValider}</button>
          {:else if d.sorte === 'fomod'}
            <button class="btn primary" data-valider aria-disabled={d.enRappel ? 'true' : undefined} onclick={() => continuerFomod(d)}>Continuer ▸</button>
          {:else if d.sorte === 'touche'}
            <button class="btn" onclick={() => d.fermer('rien')}>⬜ Aucune touche</button>
            <button class="btn" onclick={() => d.fermer('liste')}>📋 Dans la liste…</button>
          {/if}
        {/if}
      </div>
    </div>
  </div>
{/each}

<div class="toasts" aria-live="polite">
  {#each pile.toasts as t (t.id)}
    {#if t.progres}
      <!-- Un travail en cours : jamais fermé au clic ; seule l'étape est annoncée, les chiffres se lisent à la demande. -->
      <div class="toast progres {t.type}">
        <p class="message">{t.message}</p>
        {#if t.progres.etape}<p class="etape">{t.progres.etape}</p>{/if}
        {#if t.progres.pourcent < 0}
          <!-- Rien à compter (l'installeur de GOG travaille) : une barre « en cours » qui bouge, sans valeur. -->
          <div class="bar indeterminee" role="progressbar" aria-label={t.progres.etape || t.message} aria-valuemin="0" aria-valuemax="100"><span></span></div>
        {:else}
          <div class="bar" role="progressbar" aria-label={t.progres.etape || t.message} aria-valuemin="0" aria-valuemax="100" aria-valuenow={t.progres.pourcent}>
            <span style="width: {t.progres.pourcent}%"></span>
          </div>
        {/if}
        <p class="chiffres muted" aria-live="off">{t.progres.chiffres}</p>
      </div>
    {:else}
      <button class="toast {t.type}" onclick={() => fermerToast(t.id)}>{t.message}</button>
    {/if}
  {/each}
</div>

<style>
  .voile {
    position: fixed;
    inset: 0;
    background: var(--voile);
    display: grid;
    place-items: center;
    z-index: 100;
  }
  .boite {
    background: var(--panel);
    border: 1px solid color-mix(in srgb, var(--ink) 16%, transparent);
    border-radius: calc(14 * var(--u));
    padding: calc(18 * var(--u));
    width: min(calc(440 * var(--u)), 94vw);
    max-height: 86vh;
    overflow: auto;
    box-shadow: 0 calc(20 * var(--u)) calc(60 * var(--u)) var(--ombre-noire);
    backdrop-filter: blur(16px);
  }
  h2 {
    margin: 0 0 calc(10 * var(--u));
    font-size: calc(16 * var(--u));
  }
  .message {
    margin: 0 0 calc(14 * var(--u));
    white-space: pre-line;
    /* Un long chemin de dossier, sans espaces, passe à la ligne au lieu de sortir de la fenêtre. */
    overflow-wrap: anywhere;
  }
  .boite > .bar {
    margin: 0 0 calc(14 * var(--u));
  }
  [aria-disabled='true'] {
    opacity: 0.6;
    cursor: progress;
  }
  .attente {
    margin: 0 0 calc(14 * var(--u));
    padding: calc(14 * var(--u));
    text-align: center;
    border: 2px dashed var(--accent);
    border-radius: calc(10 * var(--u));
    font-size: calc(15 * var(--u));
  }
  textarea,
  input {
    margin-bottom: calc(14 * var(--u));
  }
  .filtre {
    width: 100%;
    margin-bottom: calc(6 * var(--u));
  }
  .choix {
    list-style: none;
    margin: 0 0 calc(14 * var(--u));
    padding: 0;
    display: grid;
    gap: calc(6 * var(--u));
  }
  .option {
    width: 100%;
    justify-content: space-between;
    text-align: left;
  }
  /* MS3c : un choix avec son aperçu (un preset) : la vignette à gauche, le nom et la raison à droite. */
  .option.avec-image {
    justify-content: flex-start;
    gap: calc(10 * var(--u));
  }
  .option-image {
    flex: none;
    width: calc(192 * var(--u));
    height: calc(108 * var(--u));
    object-fit: cover;
    border-radius: calc(6 * var(--u));
    background: var(--bg2);
  }
  .option-textes {
    display: grid;
    gap: calc(2 * var(--u));
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .etapes {
    margin: 0 0 calc(14 * var(--u));
    padding-left: calc(22 * var(--u));
    display: grid;
    gap: calc(10 * var(--u));
  }
  .etapes li {
    overflow-wrap: anywhere;
  }
  .valeur-grande {
    display: block;
    margin-top: calc(4 * var(--u));
    font-family: var(--mono);
    font-size: calc(22 * var(--u));
    font-weight: 600;
    background: var(--bg);
    border: 1px solid var(--line);
    border-radius: calc(8 * var(--u));
    padding: calc(4 * var(--u)) calc(10 * var(--u));
    user-select: all;
    overflow-wrap: anywhere;
  }
  .conflit {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(calc(160 * var(--u)), 1fr));
    gap: calc(10 * var(--u));
    margin: 0 0 calc(14 * var(--u));
  }
  .colonne {
    border: 1px solid var(--line);
    border-radius: calc(10 * var(--u));
    background: var(--bg2);
    padding: calc(10 * var(--u)) calc(12 * var(--u));
    display: grid;
    gap: calc(4 * var(--u));
    align-content: start;
  }
  .colonne h3 {
    margin: 0;
    font-size: calc(14 * var(--u));
  }
  .colonne p {
    margin: 0;
  }
  .recente {
    font-weight: 600;
    color: var(--ok-texte);
  }
  .refus {
    color: var(--err);
    margin: 0 0 calc(10 * var(--u));
  }
  /* M2c : les choix d'un installateur de mod (une fenêtre plus large : descriptions longues). */
  .boite:has(.fomod) {
    width: min(calc(640 * var(--u)), 94vw);
  }
  .fomod {
    display: grid;
    gap: calc(10 * var(--u));
    margin: 0 0 calc(10 * var(--u));
  }
  .etape-fomod {
    border: 1px solid var(--line);
    border-radius: calc(10 * var(--u));
    padding: calc(8 * var(--u)) calc(10 * var(--u));
    margin: 0;
  }
  .etape-fomod legend {
    font-weight: 600;
    padding: 0 calc(4 * var(--u));
  }
  .etape-fomod [role='radiogroup'],
  .etape-fomod [role='group'] {
    display: grid;
    gap: calc(6 * var(--u));
  }
  .etape-fomod .option {
    display: grid;
    justify-items: start;
    gap: calc(2 * var(--u));
  }
  .etape-fomod [aria-checked='true'] {
    border-color: var(--accent);
    background: color-mix(in srgb, var(--accent) 14%, transparent);
  }
  .description-fomod {
    white-space: pre-line;
    overflow-wrap: anywhere;
    font-size: calc(12 * var(--u));
  }
  .conseille {
    font-weight: 600;
  }
  /* MS3b : le clavier à la manette (dix colonnes : une fenêtre plus large). */
  .boite:has(.clavier) {
    width: min(calc(620 * var(--u)), 94vw);
  }
  .clavier {
    display: grid;
    gap: calc(8 * var(--u));
    margin: 0 0 calc(14 * var(--u));
  }
  .champ-clavier {
    min-height: var(--cible-min);
    padding: calc(8 * var(--u)) calc(12 * var(--u));
    border: 1px solid var(--line);
    border-radius: calc(10 * var(--u));
    background: var(--bg);
    color: var(--ink);
    font-size: calc(18 * var(--u));
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    cursor: text;
  }
  .curseur {
    display: inline-block;
    width: calc(2 * var(--u));
    height: 1.1em;
    margin: 0 calc(-1 * var(--u));
    vertical-align: text-bottom;
    background: var(--accent);
  }
  .aide-clavier {
    margin: 0;
    font-size: calc(12 * var(--u));
    display: flex;
    justify-content: space-between;
    gap: calc(8 * var(--u));
    flex-wrap: wrap;
  }
  /* L'aide de la manette se lit de loin (la télé) ; elle passe à la ligne si la fenêtre est étroite. */
  .aide-manette {
    font-size: calc(14 * var(--u));
  }
  .compte {
    margin-left: auto;
  }
  .grille-clavier {
    display: grid;
    grid-template-columns: repeat(10, minmax(0, 1fr));
    gap: calc(5 * var(--u));
  }
  .touche-clavier {
    padding: calc(6 * var(--u)) 0;
    font-size: calc(16 * var(--u));
    min-width: 0;
  }
  /* MS3a : l'accord court (une fenêtre un peu plus large : les alertes et le détail). */
  .boite:has(.accord) {
    width: min(calc(520 * var(--u)), 94vw);
  }
  .accord {
    display: grid;
    gap: calc(8 * var(--u));
    margin: 0 0 calc(14 * var(--u));
  }
  .accord p {
    margin: 0;
    white-space: pre-line;
    overflow-wrap: anywhere;
  }
  .lignes-accord {
    display: grid;
    gap: calc(8 * var(--u));
  }
  .ligne-accord {
    font-size: calc(14 * var(--u));
  }
  .alertes-accord {
    display: grid;
    gap: calc(6 * var(--u));
    border-left: calc(3 * var(--u)) solid var(--warn);
    background: color-mix(in srgb, var(--warn) 10%, transparent);
    border-radius: calc(8 * var(--u));
    padding: calc(8 * var(--u)) calc(10 * var(--u));
  }
  .accord .choix {
    margin: 0;
  }
  .element-accord {
    display: grid;
    gap: calc(2 * var(--u));
    padding: calc(6 * var(--u)) calc(10 * var(--u));
    border: 1px solid var(--line);
    border-radius: calc(8 * var(--u));
  }
  .accord .option {
    display: grid;
    justify-items: start;
    gap: calc(2 * var(--u));
  }
  .accord [aria-checked='true'] {
    border-color: var(--accent);
    background: color-mix(in srgb, var(--accent) 14%, transparent);
  }
  .detail-bouton {
    justify-self: start;
  }
  .detail-accord {
    display: grid;
    gap: calc(6 * var(--u));
    font-size: calc(13 * var(--u));
    border: 1px solid var(--line);
    border-radius: calc(8 * var(--u));
    background: var(--bg2);
    padding: calc(8 * var(--u)) calc(10 * var(--u));
  }
  .detail-accord[hidden] {
    display: none;
  }
  .actions {
    display: flex;
    justify-content: flex-end;
    gap: calc(8 * var(--u));
    flex-wrap: wrap;
  }
  .actions.tout {
    justify-content: flex-start;
  }
  .toasts {
    position: fixed;
    left: 50%;
    bottom: calc(20 * var(--u));
    transform: translateX(-50%);
    display: grid;
    gap: calc(8 * var(--u));
    z-index: 200;
    width: min(calc(520 * var(--u)), 94vw);
  }
  .toast {
    font: inherit;
    text-align: left;
    background: var(--panel);
    color: var(--ink);
    border: 1px solid var(--line);
    border-left: calc(3 * var(--u)) solid var(--dim);
    border-radius: calc(10 * var(--u));
    padding: calc(10 * var(--u)) calc(14 * var(--u));
    min-height: var(--cible-min);
    box-shadow: 0 calc(8 * var(--u)) calc(24 * var(--u)) var(--ombre-noire);
    backdrop-filter: blur(16px);
    cursor: pointer;
    overflow-wrap: anywhere;
  }
  .toast.progres {
    cursor: default;
    display: grid;
    gap: calc(6 * var(--u));
  }
  .toast.progres p {
    margin: 0;
    overflow-wrap: anywhere;
  }
  .toast.progres .etape {
    font-weight: 600;
  }
  .bar.indeterminee > span {
    width: 30%;
    animation: en-cours 1.6s ease-in-out infinite;
  }
  @keyframes en-cours {
    from { transform: translateX(-100%); }
    to { transform: translateX(340%); }
  }
  /* Mouvements réduits : la barre pleine, qui « respire » doucement au lieu de glisser. */
  @media (prefers-reduced-motion: reduce) {
    .bar.indeterminee > span {
      width: 100%;
      animation: respire 2.4s ease-in-out infinite;
    }
    @keyframes respire {
      0%, 100% { opacity: 0.35; }
      50% { opacity: 0.8; }
    }
  }
  .toast.ok { border-left-color: var(--ok); }
  .toast.alerte { border-left-color: var(--warn); }
  .toast.erreur { border-left-color: var(--err); }
</style>
