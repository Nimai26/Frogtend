// Frogtend — le jeu offert de GOG (giveaway), sur la page OFFICIELLE, connexion propre au profil. Méthode relevée dans
// vogler/free-games-claimer (rien n'est copié) : la bannière #giveaway annonce le jeu ; l'adresse officielle
// /giveaway/claim l'ajoute à la bibliothèque (« {} ») ou répond « Already claimed ».
// Résultat par le TITRE : « FROGTEND:{json} » avec etat = faite | connexion | aucun | erreur.
(function () {
  if (window.__frogtend || location.hostname !== 'www.gog.com') return;
  window.__frogtend = true;
  const dire = (o) => {
    document.title = 'FROGTEND:' + JSON.stringify(o);
  };
  const pause = (ms) => new Promise((ok) => setTimeout(ok, ms));
  (async () => {
    try {
      // 0.292.0 (essai de Seb, 30/12) : la nouvelle page de GOG n'a plus le menu du compte d'avant (tout finissait en
      // « connexion » alors que le compte était connecté). La connexion se lit comme pour la bibliothèque
      // (gog-jeux.js) : `/userData.json`, dont SEUL le booléen `isLoggedIn` est lu (jamais un nom ni une adresse).
      // « oui » (connecté), « non » (GOG dit déconnecté : isLoggedIn faux, ou 401/403), sinon « ? » (réseau, 429, 5xx,
      // page qui n'est pas du JSON) : seul « non » vaut « connexion », le reste est une erreur (jamais un compte noté
      // déconnecté à tort).
      const connexion = async () => {
        try {
          const r = await fetch('/userData.json', { credentials: 'same-origin', cache: 'no-store', headers: { Accept: 'application/json' } });
          if (r.status === 401 || r.status === 403) return 'non';
          if (!r.ok) return '?';
          const u = await r.json();
          if (!u || typeof u !== 'object' || typeof u.isLoggedIn !== 'boolean') return '?';
          return u.isLoggedIn === true ? 'oui' : 'non';
        } catch (e) {
          return '?';
        }
      };
      let vu = '?';
      for (let i = 0; i < 10 && (vu = await connexion()) === '?'; i++) await pause(1000);
      if (vu === 'non') return dire({ etat: 'connexion' });
      if (vu !== 'oui') return dire({ etat: 'erreur', motif: 'GOG ne répond pas (compte illisible)' });
      // La bannière (facultative : la nouvelle page peut ne plus l'avoir) ne sert qu'à nommer le jeu ; le jeu offert
      // est déjà annoncé par Firehouse, et l'adresse officielle /giveaway/claim dit elle-même s'il n'y en a plus.
      await pause(1500);
      const banniere = document.querySelector('#giveaway') || document.querySelector('[class*="giveaway__"]:not(style)');
      const zone = banniere ? banniere.closest('#giveaway') || banniere.parentElement || banniere : null;
      const entete = zone ? (document.querySelector('.giveaway__content-header') || zone.querySelector('h1, h2, h3, [class*="header"]') || zone).innerText || '' : '';
      const m = entete.match(/Claim (.*) and don't miss the|Success! (.*) was added to/);
      const titre = (m && (m[1] || m[2])) || entete.trim().slice(0, 80);
      const r = await fetch('/giveaway/claim', { credentials: 'same-origin', cache: 'no-store' });
      const texte = (await r.text()).trim();
      if (texte === '{}' && r.ok) return dire({ etat: 'faite', obtenus: [titre || 'le jeu offert de GOG'], deja: 0 });
      // Le motif montré : le seul `message` du JSON de GOG, sinon le statut (jamais un morceau de page brute).
      let message = 'réponse inattendue de GOG (statut ' + r.status + ')';
      try {
        const j = JSON.parse(texte);
        if (j && typeof j.message === 'string') message = j.message;
      } catch (e) {}
      if (message === 'Already claimed') return dire({ etat: 'faite', obtenus: [], deja: 1, titres_deja: titre ? [titre] : [] });
      if (message === 'Unauthorized' || r.status === 401) return dire({ etat: 'connexion' });
      if (message === 'Giveaway has ended' || r.status === 404) return dire({ etat: 'aucun' });
      dire({ etat: 'erreur', motif: String(message).slice(0, 120) });
    } catch (e) {
      dire({ etat: 'erreur', motif: String((e && e.message) || e).slice(0, 120) });
    }
  })();
})();
