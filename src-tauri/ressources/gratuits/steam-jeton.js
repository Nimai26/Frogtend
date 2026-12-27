// Frogtend — l'état du compte Steam affiché par la boutique, dans la fenêtre CACHÉE ouverte sur la boutique (navigateur
// propre au profil). 0.283.0 (lot « C2 bis ») : depuis décembre 2026, Steam ne donne plus de jeton aux pages ; le cœur
// le lit lui-même dans le navigateur du profil. Ce script, CONSTANT, ne fait plus aucune requête et ne lit aucun
// jeton : il dit seulement ce que la page affiche du compte, pour choisir le bon message.
// L'état est remis au cœur par une navigation vers https://frogtend.invalid/… que le cœur INTERCEPTE et ANNULE : la
// page n'est jamais chargée, rien n'entre dans l'historique, rien ne passe par le titre.
//   https://frogtend.invalid/steam-etat#connecte            la page dit le compte connecté ;
//   https://frogtend.invalid/steam-etat#deconnecte          la page dit le compte déconnecté ;
//   https://frogtend.invalid/steam-etat#sans-configuration  la page n'a plus sa configuration (maintenance, page changée).
// Ce script ne clique sur rien, ne lit rien d'autre que `data-userinfo`, n'envoie rien ailleurs qu'au cœur.
(function () {
  try {
    if (window.__frogtendSteamJeton) return;
    window.__frogtendSteamJeton = true;
    if (location.protocol !== 'https:' || location.hostname !== 'store.steampowered.com') return;
  } catch (e) {
    return;
  }
  // Lot C3 : ce que la page dit du compte (`data-userinfo` : `logged_in`), rien d'autre.
  const etatDuCompte = () => {
    try {
      const el = document.getElementById('application_config');
      if (!el) return 'sans-configuration';
      const brut = el.getAttribute('data-userinfo');
      if (!brut) return 'sans-configuration';
      const u = JSON.parse(brut);
      return u && u.logged_in === true ? 'connecte' : 'deconnecte';
    } catch (e) {
      return 'sans-configuration';
    }
  };
  try {
    location.replace('https://frogtend.invalid/' + 'steam-etat' + '#' + etatDuCompte());
  } catch (e) {
    // Rien : le cœur attendra puis dira « pas de réponse ».
  }
})();
