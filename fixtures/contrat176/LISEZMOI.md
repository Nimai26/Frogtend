# Contrat 1.76 — réponses réelles de Firehouse

Relevées le 22/12/2026 en LECTURE SEULE (GET, accord de Seb), avec le jeton d'un profil admin :

- `recherche-skyrimse.json` : `GET /api/jeux/v1/triche/recherche?titre=The Elder Scrolls V: Skyrim Special Edition&steam_appid=489830`
  (`skyrim.sintrosequence` conseillé et `skyrim.balwaysactive` au choix, révision 2 ; 3 actions `ini_cle` chacun,
  base `documents_my_games`, une par boutique : gog / steam / epic, cp1252, séparateur `=`).
- `recherche-cyberpunk.json` : `GET /api/jeux/v1/triche/recherche?titre=Cyberpunk 2077&steam_appid=1091500`
  (`user.antialiasing` au choix, révision 1 ; 2 actions `ini_cle`, base `jeu`, `engine/config/platform/pc/user.ini`,
  section `Developer/FeatureToggles`, séparateur ` = ` avec espaces, cp1252, `boutiques: []`).

Aucun secret ni donnée personnelle (vérifié). `cle_reglage` est opaque (ce ne sont pas ceux des exemples du contrat).
