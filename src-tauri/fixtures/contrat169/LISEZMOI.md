# Relevés réels du contrat 1.69 (fiches des jeux de boutique)

Source : `RELEVE-1.69.md`, relevé par Firehouse le 15/12/2026 sur Firehouse 4.102.0 (en-tête
`X-Api-Jeux-Version: 1.72`), compte admin de Seb, avec un jeton temporaire révoqué juste après. Aucun jeton ici.
Les blocs JSON sont recopiés tels quels (extraits par script), sauf ce qui est dit ci-dessous.

- `catalogue-page1.json` : `GET /catalogue?depuis=2026-12-01&page=1&par_page=200`. L'enveloppe est la vraie
  (`ok`, `total` 1119, `page`, `par_page`, `suivante` 2). Les `jeux` sont les QUATRE lignes complètes du relevé :
  Kingdom Come: Deliverance (Epic « Eel », 31850), Cyberpunk 2077 (GOG 1423049311, 31613), Age of Empires II: DE
  (Steam 813780, 31495), et une ligne `firehouse` (24304, `boutiques: []`). **Retouche** : `ids_visibles` ne garde que
  ces quatre ids (la vraie liste en compte 28 227, 187 Ko) ; les quatre y figuraient bien.
- `jeu-31850.json` : `GET /jeu/31850`, forme ADMIN de `possesseurs` (le seul possesseur est Seb, `compte_boutique`
  null). Le catalogue dit `jaquette: false` pour cette fiche, alors que `images` liste deux jaquettes
  `launchbox_local` non principales.
- `triche-31850.json` : `GET /jeu/31850/triche` (table `ce_1` rattachée).
- `recherche-kingdom-come.json` : `GET /recherche?texte=kingdom come` (`deja` = `{id, statut, origine}` ou `null`).
- `possesseurs-non-admin.json` : `possesseurs` d'un profil NON admin, obtenu par Firehouse en appelant la fonction de
  la route (pas un appel HTTP) avec le profil de Seb : ses lignes portent `moi: true` et `username`, celles des autres
  seulement `boutique`.
