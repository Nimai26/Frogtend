  // Frogtend — RELEVÉ de la page « choix de compte » d'Epic (0.282.0 ; V2 du relevé de 0.281.0). Suite de
  // epic-reconnaissance.js (le cœur colle les deux) : ce bout ne fait que REGARDER. Il ne clique sur rien, ne tape rien,
  // ne donne le focus à rien, n'envoie aucun événement, ne lit ni les cookies, ni le stockage de la page, ni AUCUN texte
  // de la page (les libellés fixes sont reconnus par XPath constant, dans la reconnaissance).
  // Il rend UNE ligne par le TITRE de la page, faite de codes d'une liste fermée et de nombres :
  // « FROGTEND-RELEVE:{"h":…,"c":…,"pl":…,"q":…,"b":…,"r":[…],"d":[…],"l":…,"s":…,"t":…,"k":…,"a":…,"g":…,"cn":…,
  // "ct":…,"cr":[…],"v":…,"rs":…} » (le cœur la relit et refuse tout code hors de ses listes). Il pose aussi, dans la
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

  const rendre = (stable) => {
    const p = reconnaitre();
    const codes = codesDe(p);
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
