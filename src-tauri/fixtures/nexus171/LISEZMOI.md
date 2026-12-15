# Relevés réels du contrat 1.71 (pack conseillé adapté)

Relevés par Firehouse 4.101.x le 15/12/2026 (accord de Seb), lecture seule, jeton temporaire révoqué ensuite.
Source : docs/frogtend/RELEVE-MS3C.md de Firehouse (commit ede5e434). En-têtes notés ici (absents des corps) :

- `skyrim-epic-plan-en-cours-202.json` : HTTP 202 + `Retry-After: 5` (calcul du plan en cours).
- `skyrim-gog-packs-en-preparation-200.json` : HTTP 200 + `Retry-After: 5` (`adapte.etat` = `en_preparation`).
- `skyrim-gog-packs-indisponible-200.json` : la même requête relue après l'échec de la préparation.
- `skyrim-epic-plan-preset-refuse-400.json` : HTTP 400 `pack_invalide` (preset hors propositions).
- Tous : `X-Api-Jeux-Version: 1.68` (en retard chez Firehouse : ne pas s'appuyer dessus).
- Versions envoyées : Skyrim SE `version_exe=1.7.104.0` (non reconnue), RE4 aucune, Cyberpunk `2.51`.
