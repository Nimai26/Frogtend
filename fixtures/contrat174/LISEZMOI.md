# Contrat 1.74 — réponses réelles de Firehouse

Relevées le 21/12/2026 en LECTURE SEULE (GET, accord de Seb), avec le jeton d'un profil admin :

- `recherche-aoe4.json` : `GET /api/jeux/v1/triche/recherche?titre=Age of Empires IV&steam_appid=1466860`
  (une option conseillée : `-nomovies`).
- `recherche-cyberpunk.json` : `GET /api/jeux/v1/triche/recherche?titre=Cyberpunk 2077&steam_appid=1091500`
  (`-skipStartScreen` conseillée, `-modded` non conseillée ; le mod « Bypass REDlauncher or GOG Galaxy » porte
  `options_liees: ["-skipStartScreen", "-modded"]`, une liste d'ARGUMENTS).

Aucun secret ni donnée personnelle (vérifié). `/jeu/31497/triche` et `/jeu/31613/triche` répondent 404 à ce profil :
ces jeux n'ont pas de fiche, ils passent par la recherche. Réponses aussi porteuses de `reglages_conseilles` (1.76).
