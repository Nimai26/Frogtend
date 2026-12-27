  // Frogtend — RELEVÉ de la page « choix de compte » d'Epic (0.282.0 ; V2 du relevé de 0.281.0). Suite de
  // epic-reconnaissance.js (le cœur colle les deux) : ce bout ne fait que REGARDER. Il ne clique sur rien, ne tape rien,
  // ne donne le focus à rien, n'envoie aucun événement, ne lit ni les cookies, ni le stockage de la page, ni AUCUN texte
  // de la page (les libellés fixes sont reconnus par XPath constant, dans la reconnaissance).
  // Il rend UNE ligne par le TITRE de la page, faite de codes d'une liste fermée et de nombres :
  // « FROGTEND-RELEVE:{"h":…,"c":…,"pl":…,"q":…,"b":…,"r":[…],"d":[…],"l":…,"s":…,"t":…,"k":…,"a":…,"g":…,"cn":…,
  // "ct":…,"cr":[…],"v":…,"rs":…,"st":[…],"sn":…} » (le cœur la relit et refuse tout code hors de ses listes ; « st » :
  // la structure du conteneur, codes seulement, 0.284.0). Il pose aussi, dans la
  // page, la SIGNATURE de ce qu'il a vu (codes seulement) : le clic refuse si elle a changé.
  if (window.__frogtendReleve) return;
  window.__frogtendReleve = true;

  // Les repères stables PRÉSENTS sur les boutons « Continuer » (des booléens : jamais la valeur d'un attribut).
  const reperes = (l) => {
    const r = [];
    if (l.some((b) => b.hasAttribute('id'))) r.push('id');
    if (l.some((b) => b.hasAttribute('data-testid'))) r.push('testid');
    if (l.some((b) => b.matches('[type="submit" i]'))) r.push('submit');
    if (l.some((b) => b.hasAttribute('disabled') || b.getAttribute('aria-disabled') === 'true')) r.push('desactive');
    return r;
  };

  // 0.284.0 : la STRUCTURE du conteneur, sans AUCUN texte (constat du 27/12 au soir : titre, « autre compte », « gérer »
  // et conteneur trouvés, mais aucune carte). Les éléments du conteneur placés ENTRE le titre et « autre compte » (ordre
  // du document), hors intérieur des svg (le svg compte pour un), hors titre, « autre compte » et « gérer » (et leur
  // intérieur), à une profondeur de 8 au plus sous le conteneur ; les 40 premiers décrits, tous comptés (plafond 99).
  // Un nœud = UNE chaîne de codes « d<profondeur>:<balise>,r<rôle>,t<0|1>,p<0|1>,s<0|1>,i<0|1>,e<0-9>,l<0|1>,x<0|1>,
  // n<0|1>,o<0|1> » : balise et rôle en listes fermées ; t : tabindex présent et ≥ 0 ; p : curseur « main » calculé ;
  // s : contient un svg ; i : contient une image ; e : enfants éléments (plafond 9) ; l, x, n, o : PRÉSENCE (jamais la
  // valeur) de aria-label, data-testid, id, et du gestionnaire de clic écrit en attribut (la SEULE fois où le mot anglais
  // du clic apparaît dans le relevé : une présence d'attribut, épinglée par les tests). Jamais un texte, une classe, une
  // adresse ni une valeur d'attribut.
  const NOEUDS_MAX = 40;
  const NOEUDS_COMPTES_MAX = 99;
  const PROFONDEUR_MAX = 8;
  const BALISES = ['div', 'span', 'p', 'button', 'a', 'img', 'svg', 'li', 'ul', 'section', 'h1', 'h2', 'h3', 'h4', 'h5', 'h6'];
  // Le rôle est comparé par des sélecteurs CONSTANTS (sa valeur n'est jamais lue).
  const ROLES = ['button', 'link', 'listitem', 'option', 'menuitem'];
  const balise = (e) => (BALISES.includes(e.localName) ? e.localName : 'autre');
  const role = (e) => {
    if (!e.hasAttribute('role')) return '-';
    const r = ROLES.find((x) => e.matches('[role="' + x + '"]'));
    return r || 'autre';
  };
  const bit = (b) => (b ? '1' : '0');
  const profondeur = (e, c) => {
    let d = 0;
    for (let n = e; n && n !== c; n = n.parentElement) d++;
    return d;
  };
  const codeNoeud = (e, d) =>
    'd' + d + ':' + balise(e) +
    ',r' + role(e) +
    ',t' + bit(e.hasAttribute('tabindex') && e.tabIndex >= 0) +
    ',p' + bit(window.getComputedStyle(e).cursor === 'pointer') +
    ',s' + bit(!!e.querySelector('svg')) +
    ',i' + bit(!!e.querySelector('img')) +
    ',e' + Math.min(e.children.length, 9) +
    ',l' + bit(e.hasAttribute('aria-label')) +
    ',x' + bit(e.hasAttribute('data-testid')) +
    ',n' + bit(e.hasAttribute('id')) +
    ',o' + bit(e.hasAttribute('onclick'));
  const structure = (p) => {
    const st = [];
    let n = 0;
    if (!p.conteneur || !p.titre || !p.autre) return { st, n };
    const exclus = [p.titre, p.autre, ...p.gerer];
    for (const e of p.conteneur.querySelectorAll('*')) {
      if (e.parentElement.closest('svg')) continue;
      if (exclus.some((x) => x === e || x.contains(e))) continue;
      if (!suit(p.titre, e) || !suit(e, p.autre)) continue;
      const d = profondeur(e, p.conteneur);
      if (d > PROFONDEUR_MAX) continue;
      n++;
      if (st.length < NOEUDS_MAX) st.push(codeNoeud(e, d));
    }
    return { st, n: Math.min(n, NOEUDS_COMPTES_MAX) };
  };

  const rendre = (stable) => {
    const p = reconnaitre();
    const codes = codesDe(p);
    const s = structure(p);
    window.__frogtendSignature = JSON.stringify(codes);
    const r = {
      h: codes.h,
      c: codes.c,
      pl: codes.pl,
      q: !!location.search,
      b: Math.min(p.continuer.length, 9),
      r: reperes(p.continuer),
      d: p.defis,
      l: langue(),
      s: stable,
      t: codes.t,
      k: codes.k,
      a: codes.a,
      g: codes.g,
      cn: codes.cn,
      ct: codes.ct,
      cr: codes.cr,
      v: document.visibilityState === 'visible',
      rs: document.readyState === 'complete',
      st: s.st,
      sn: s.n,
    };
    document.title = 'FROGTEND-RELEVE:' + JSON.stringify(r);
  };

  // Une page STABLE (cadrage du 27/12) : le document est complet, au moins 3 s depuis son début, 1,5 s sans ajout ni
  // retrait de nœud (les attributs sont ignorés : une animation les change sans cesse), et le titre attendu présent.
  // Sinon, au bout de 25 s : le relevé « pas stable » (jamais de clic).
  const DEBUT_MIN_MS = 3000;
  const CALME_MS = 1500;
  const PLAFOND_MS = 25000;
  let fini = false;
  let calme = false;
  let minuterieCalme = null;
  const titrePresent = () => noeuds(X_TITRE_FR).some(visible) || noeuds(X_TITRE_EN).some(visible);
  const finir = (stable) => {
    if (fini) return;
    fini = true;
    if (minuterieCalme) clearTimeout(minuterieCalme);
    observateur.disconnect();
    rendre(stable);
  };
  const essayer = () => {
    if (!fini && calme && document.readyState === 'complete' && performance.now() >= DEBUT_MIN_MS && titrePresent()) finir(true);
  };
  const relancer = () => {
    calme = false;
    if (minuterieCalme) clearTimeout(minuterieCalme);
    minuterieCalme = setTimeout(() => {
      calme = true;
      essayer();
    }, CALME_MS);
  };
  // Le temps passe sans mutation (les 3 s, le document complet) : on regarde de nouveau toutes les 250 ms.
  const sonder = () => {
    if (fini) return;
    essayer();
    setTimeout(sonder, 250);
  };
  const observateur = new MutationObserver(relancer);
  observateur.observe(document.documentElement, { childList: true, subtree: true });
  relancer();
  sonder();
  setTimeout(() => finir(false), PLAFOND_MS);
})();
