  // Frogtend — le clic sur « Sign in » de la BOUTIQUE d'Epic (0.285.0, décision de Seb du 29/12 : « Frogtend peut
  // cliquer Sign in si le clic sur la carte ne suffit pas »). Suite de epic-reconnaissance.js (le cœur colle les deux).
  // Le cœur l'injecte UNE fois par épisode, dans la fenêtre CACHÉE de la confirmation seulement, APRÈS le clic sur la
  // carte, quand la boutique dit « pas connecté », après une pause naturelle. Ce bout revérifie l'hôte (la boutique,
  // en égalité stricte), cherche le SEUL « Sign in » / « Se connecter » visible (XPath constant en égalité : aucun texte
  // lu), et fait UN seul click() dessus. Rien d'autre : rien de tapé, aucun focus, aucun événement fabriqué.
  // Il rend par le TITRE : « FROGTEND-CONNEXION:{"k":…,"d":[…],"n":…,"o":…} », k dans la liste fermée (clique, absent,
  // plusieurs, hote, defi), d les défis (liste fermée), n le nombre de boutons vus (plafonné à 9), o OÙ ils ont été vus
  // (doc, shadow, mixte, absent).
  // 0.285.0 (relecture m1) : l'en-tête de la boutique est un composant (<egs-navigation>) dont le « Sign in » est
  // peut-être dans une racine FANTÔME. Les racines OUVERTES des éléments visibles sont fouillées aussi, un seul niveau,
  // par la MÊME égalité (XPath constant, chaque enfant de la racine en contexte : aucun texte lu) ; une racine fermée
  // n'est pas visible d'ici (elle reste « absent », sans clic). L'unicité compte le document ET les racines.
  if (window.__frogtendConnexion) return;
  window.__frogtendConnexion = true;

  const rendre = (k, d, n, o) => {
    document.title = 'FROGTEND-CONNEXION:' + JSON.stringify({ k: k, d: d, n: n, o: o });
  };

  const dansLeDocument = noeuds(X_SE_CONNECTER).filter(visible);
  const hotes = [...document.querySelectorAll('*')].filter((e) => e.shadowRoot && visible(e));
  const dansLesOmbres = hotes.flatMap((e) => [...e.shadowRoot.children].flatMap((c) => noeuds(X_SE_CONNECTER_OMBRE, c))).filter(visible);
  const boutons = [...dansLeDocument, ...dansLesOmbres];
  const n = Math.min(boutons.length, 9);
  const o = !boutons.length ? 'absent' : !dansLesOmbres.length ? 'doc' : !dansLeDocument.length ? 'shadow' : 'mixte';
  if (hote() !== 'store') {
    rendre('hote', [], n, o);
    return;
  }
  // La boutique a une barre de recherche (un champ de saisie ordinaire) : seul ce défi-là ne compte pas ICI ; un mot de
  // passe, un code, un captcha ou une adresse arrêtent tout.
  const d = defis().filter((x) => x !== 'saisie');
  if (d.length) {
    rendre('defi', d, n, o);
    return;
  }
  if (boutons.length !== 1) {
    rendre(boutons.length ? 'plusieurs' : 'absent', [], n, o);
    return;
  }
  const bouton = boutons.at(0);
  bouton.click();
  rendre('clique', [], n, o);
})();
