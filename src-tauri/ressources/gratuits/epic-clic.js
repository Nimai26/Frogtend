  // Frogtend — le CLIC sur la carte du compte de la page « choix de compte » d'Epic (0.282.0, décision de Seb du 27/12).
  // Suite de epic-reconnaissance.js (le cœur colle les deux). Le cœur l'injecte UNE fois, dans la fenêtre CACHÉE de la
  // confirmation seulement (jamais dans la fenêtre de la personne), après le relevé, sa décision et une pause naturelle.
  // Ce bout revérifie tout dans LE MÊME document (le relevé doit y avoir tourné, la signature ne doit pas avoir changé),
  // puis fait UN seul click() sur la seule carte du compte, jamais sur « Utiliser un autre compte » ni sur « Gérer les
  // comptes ». Rien d'autre : aucun texte lu, rien de tapé, aucun focus, aucun événement fabriqué.
  // Il rend par le TITRE : « FROGTEND-CLIC:{"k":…,"d":[…]} », k dans la liste fermée (clique, refus, change, defi), d
  // les défis (liste fermée) ; puis il regarde 10 s si un défi apparaît (mot de passe, captcha, code).
  if (window.__frogtendClic) return;
  window.__frogtendClic = true;

  const rendre = (k, d) => {
    document.title = 'FROGTEND-CLIC:' + JSON.stringify({ k: k, d: d });
  };

  // Le relevé doit avoir tourné dans CE document (une navigation crée une nouvelle page, sans ces marques).
  const vue = window.__frogtendSignature;
  if (!window.__frogtendReleve || typeof vue !== 'string') {
    rendre('change', []);
    return;
  }
  const page = reconnaitre();
  const signatureIdentique = signature(page) === vue;
  // La carte est à part : ni « autre compte », ni « gérer », ni l'un dans l'autre, et AVANT « autre compte ».
  const aPart = (c) => !!c && !!page.autre && !mele(c, page.autre) && !page.gerer.some((g) => mele(c, g)) && suit(c, page.autre);
  const ok = page.titre !== null && page.autres.length === 1 && page.gerer.length > 0 && page.cartes.length === 1 && page.cliquables.length === 1 && page.cliquables.at(0) === page.cartes.at(0) && page.defis.length === 0 && page.continuer.length === 0 && signatureIdentique && aPart(page.cartes.at(0));
  if (!ok) {
    rendre(page.defis.length ? 'defi' : signatureIdentique ? 'refus' : 'change', page.defis);
    return;
  }
  // 0.285.0 : la vraie carte est un div de rôle bouton (relevé du 29/12), dans une page React. « click() » y envoie UN
  // événement « click » qui BOUILLONNE jusqu'à la racine de la page, où React écoute (délégation) : c'est ce qui suffit à
  // ses gestionnaires (épinglé par un test jsdom : un écouteur posé sur la racine le reçoit, venu de la carte). Aucun
  // événement de souris, de pointeur ou de clavier n'est fabriqué en plus (interdits des tests de source).
  const carte = page.cartes.at(0);
  carte.click();
  rendre('clique', []);

  // Après le clic, 10 s d'observation : le premier défi vu est rendu (le cœur ferme alors la fenêtre, sans second clic).
  let defiVu = false;
  const observateur = new MutationObserver(() => {
    if (defiVu) return;
    const d = defis();
    if (!d.length) return;
    defiVu = true;
    observateur.disconnect();
    rendre('defi', d);
  });
  observateur.observe(document.documentElement, { childList: true, subtree: true, attributes: true });
  setTimeout(() => observateur.disconnect(), 10000);
})();
