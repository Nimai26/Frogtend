# Relevé réel du contrat 1.68 (08/12/2026, accord de Seb, lecture seule)

- `triche-recherche-kcd.json` : `GET /triche/recherche?titre=Kingdom Come: Deliverance&plateforme=Windows`
  (Firehouse 4.63.2), 23 598 octets, une table `ce_1` révision 1.
- `ce_1-KingdomCome.CT` : `GET /triche/tables/ce_1/fichier`, 92 390 octets, sha256
  860480efe56966e8023faba6f0dc02c12aa56ddac6d62f2e735f419023800d59 (conforme à l'annonce).

À savoir pour le menu à la manette : 149 entrées, 18 `script` et 131 `valeur`, aucun `groupe`. Les valeurs sont
presque toutes ENFANTS d'un script (« Pointeur de base », id 186, `enfants: true`) : une valeur ne vaut rien tant que
son script parent n'est pas activé. Aucune `valeurs_proposees`, aucun Lua.
