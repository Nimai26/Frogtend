// Frogtend — ajouter UN jeu PS Plus du mois à la bibliothèque PlayStation de la personne (ces jeux ne vont PAS dans la
// ludothèque). 0.286.0 : la liste des jeux vient de Firehouse (offres « essential ») ; le CŒUR ouvre les pages une par
// une (`https://store.playstation.com/fr-fr/concept/<chiffres>`) et injecte ce script avec le rang de la page
// (`window.__frogtendPsPlusRang`). Le script ne lit aucune liste dans la page et ne navigue jamais.
// Règle de sûreté : le SEUL clic est sur le bouton dont le texte est EXACTEMENT « Ajouter à la bibliothèque » (ou
// « Add to library ») ; jamais un prix, « Acheter », « Ajouter au panier » ni un abonnement : il ne peut rien acheter.
// Résultat par le TITRE de la page : « FROGTEND:PSPLUS:<rang>:AJOUTE|DEJA|RIEN|CONNEXION|ERREUR:<motif> ».
(function () {
  if (window.__frogtend || location.protocol !== 'https:' || location.hostname !== 'store.playstation.com') return;
  if (!/^\/fr-fr\/concept\/\d+\/?$/.test(location.pathname)) return;
  const rang = window.__frogtendPsPlusRang;
  if (typeof rang !== 'number' || !Number.isInteger(rang) || rang < 0) return;
  window.__frogtend = true;
  // La page de départ : revérifiée juste avant le clic (une navigation interne du Store ne fait jamais cliquer ailleurs).
  const chemin = location.pathname;
  const memePage = () => location.protocol === 'https:' && location.hostname === 'store.playstation.com' && location.pathname === chemin;
  const dire = (m) => {
    document.title = 'FROGTEND:PSPLUS:' + rang + ':' + m;
  };
  const texte = (e) => ((e && (e.innerText || e.textContent)) || '').replace(/\s+/g, ' ').trim().toLowerCase();
  const attendre = (f, ms) =>
    new Promise((ok, ko) => {
      const debut = Date.now();
      const minuterie = setInterval(() => {
        let r = null;
        try {
          r = f();
        } catch (e) {
          r = null;
        }
        if (r) {
          clearInterval(minuterie);
          ok(r);
        } else if (Date.now() - debut > ms) {
          clearInterval(minuterie);
          ko('délai dépassé');
        }
      }, 400);
    });
  const pause = (ms) => new Promise((ok) => setTimeout(ok, ms));
  const connecte = () => !document.querySelector('[data-qa="web-toolbar#signin-button"]');
  // Les boutons d'action de la page d'un jeu (zone d'achat officielle « mfeCtaMain »).
  const actions = () => [...document.querySelectorAll('[data-qa^="mfeCtaMain"] button, [data-qa^="mfeCtaMain"] a')];
  // La SEULE condition de clic : le texte EXACT du bouton d'ajout gratuit (jamais une partie d'un texte plus long).
  const AJOUTS = ['ajouter à la bibliothèque', 'add to library'];
  const estAjout = (b) => AJOUTS.includes(texte(b));
  const estDeja = (b) => /dans la bibliothèque|in library|télécharger|download|^jouer$|^play$|acheté|purchased/.test(texte(b));

  (async () => {
    try {
      await pause(2500);
      // 0.286.1 (essai de Seb, 29/12) : la barre du Store se dessine tard ; « pas de bouton Se connecter » avant qu'elle
      // existe ne prouvait rien. On attend la barre (10 s au plus) avant de juger la connexion.
      await attendre(() => document.querySelector('[data-qa^="web-toolbar"]'), 10000).catch(() => null);
      if (!connecte()) return dire('CONNEXION');
      const bouton = await attendre(() => {
        const l = actions();
        return l.find(estAjout) || l.find(estDeja) || null;
      }, 12000).catch(() => null);
      if (bouton && estAjout(bouton) && !memePage()) return dire('RIEN');
      if (bouton && estAjout(bouton)) {
        bouton.click();
        await attendre(() => !actions().some(estAjout) || actions().some(estDeja), 15000).catch(() => {});
        return dire(actions().some(estAjout) ? 'RIEN' : 'AJOUTE');
      }
      dire(bouton ? 'DEJA' : 'RIEN');
    } catch (err) {
      dire('ERREUR:' + String((err && err.message) || err).slice(0, 100));
    }
  })();
})();
