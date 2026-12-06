# Projet de contrat 1.66 — 🏪 Les jeux et le savoir des mods selon la BOUTIQUE (besoins 74 et 75 de Frogtend)

> FIGÉ le 06/12/2026 (« bon pour figer » de Frogtend, ses 5 réponses intégrées ci-dessous, § 4) ; servi par
> Firehouse 4.59.0 (`API_JEUX_VERSION` 1.66).
> Point de départ : Skyrim SE installé par **Epic** chez Seb (Frogtend 0.252.0). La page Mods dit « Firehouse n'a pas
> encore préparé les mods de ce jeu » (besoin 75), et le savoir servi décrit la version Steam/GOG (besoin 74).
> Règle commune : **sans le nouveau paramètre, toutes les réponses restent celles de 1.65** (rien ne casse).

Constats réels du 06/12 (Firehouse) :

- `GET /nexus/jeux?titre=The Elder Scrolls V: Skyrim Special Edition` → `{"jeux": []}` ;
  `?titre=Skyrim Special Edition` → `skyrimspecialedition` (haute) + `skyrim` (moyenne).
- `GET /nexus/skyrimspecialedition/savoir` → `etat: verifie`, `version_jeu_visee: "1.6"`, racine `appdata_jeu` =
  `appdata_local` / `Skyrim Special Edition`, chargeur `SKSE64`.

Relevé réel de Frogtend chez Seb (Skyrim SE **Epic**, après un premier lancement) :
`AppData\Local\Skyrim Special Edition EPIC\Plugins.txt` (106 o, 2 lignes de commentaire, fins de ligne LF) ;
`Documents\My Games\Skyrim Special Edition EPIC\` (`Saves\`, `Skyrim.ini`, `SkyrimPrefs.ini`) ; `SkyrimSE.exe`
FileVersion 1.7.104.0 ; SKSE a un build propre à l'Epic Games Store.

## 1. Reconnaître un jeu Epic — `GET /api/jeux/v1/nexus/jeux` (besoin 75)

### 1.1 Nouveau critère `epic_app`

`GET /nexus/jeux?epic_app=<AppName>[&epic_namespace=<ns>][&epic_item=<item>]` (et `titre` facultatif à côté).

- Frogtend envoie `epic_app` + `epic_namespace` + `epic_item` + `titre` pour un jeu Epic.
- La correspondance `epic_app` → domaine Nexus est tenue par **Firehouse** (table `nexus_correspondances` :
  boutique, identifiant, domaine, qui l'a posée, quand). Elle est **établie** quand un admin l'a posée ou confirmée ;
  alors le jeu revient en `certitude: "haute"`.
- Pas encore établie : Firehouse cherche par le titre du jeu (le `titre` donné, sinon celui que la bibliothèque PC
  1.65 du profil connaît pour cet `epic_app`) avec la règle tolérante du § 1.2 → candidats en `moyenne` seulement.
- Amorce : Skyrim SE Epic posé d'office (`ac82db5035584c7f8a2c548d98c86b2c` → `skyrimspecialedition`), d'après ton
  relevé et la bibliothèque 1.65.
- `epic_namespace` / `epic_item` : gardés avec la correspondance quand ils sont fournis (aucun n'est exigé).

### 1.2 Titre tolérant (tous les critères qui passent par un titre)

En plus de la règle de 1.65 (même nom = haute ; nom qui commence pareil = moyenne), un titre de boutique est aussi
comparé sous des **formes réduites**, toujours en `moyenne`, jamais en `haute` :

- l'article de tête retiré (« The », « Le », « La », « Les ») ;
- la partie **après le deux-points** (« The Elder Scrolls V: Skyrim Special Edition » → « Skyrim Special Edition ») ;
- les chiffres romains seuls (« V », « IV ») retirés.

Exemple servi (projet) :

```json
GET /api/jeux/v1/nexus/jeux?titre=The%20Elder%20Scrolls%20V%3A%20Skyrim%20Special%20Edition
{"jeux": [
  {"domaine": "skyrimspecialedition", "nom": "Skyrim Special Edition", "game_id": 1704, "certitude": "moyenne",
   "par": "titre_reduit"},
  {"domaine": "skyrim", "nom": "Skyrim", "game_id": 110, "certitude": "moyenne", "par": "titre_reduit"}]}

GET /api/jeux/v1/nexus/jeux?epic_app=ac82db5035584c7f8a2c548d98c86b2c
{"jeux": [{"domaine": "skyrimspecialedition", "nom": "Skyrim Special Edition", "game_id": 1704,
           "certitude": "haute", "par": "correspondance", "boutique": "epic"}]}
```

`par` (nouveau, toujours présent) : `titre` | `titre_reduit` | `correspondance` | `fiche` (media_id) | `cle` (gog_id,
steam_appid). `boutique` : présent quand le critère la dit (`epic`, `gog`, `steam`).

## 2. Le savoir selon la boutique — `GET /nexus/{jeu}/savoir?boutique=…` (besoin 74)

- `boutique` : liste FERMÉE de 1.65 (`steam`, `epic`, `gog`, `uplay`, `amazon`, `xboxone`, `battlenet`) ; autre
  valeur = 400 `corps_invalide`. Absent = réponse de 1.65 inchangée.
- Le savoir déclare pour quelles boutiques il est établi : `boutiques` (liste). Un savoir écrit avant 1.66 vaut pour
  `["steam", "gog"]` (c'est sur eux qu'il a été établi).
- Une boutique peut avoir des **différences** : racines, `version_jeu_visee`, `exe`, `chargeurs`, `activation`,
  dossier des parties. Elles **remplacent** les champs de même nom ; le reste est commun.
- Boutique demandée **ni établie, ni décrite** → `{"ok": true, "jeu": …, "boutique": "uplay", "etat": "inconnu",
  "motif": "savoir établi pour steam, gog — pas encore pour uplay"}` : jamais le savoir d'une autre boutique à sa place.
- La réponse porte toujours `boutique` quand le paramètre est donné, et `etat` vaut celui de la partie servie (une
  différence de boutique a son propre `etat` : `a_confirmer` tant qu'aucune vérification ne l'a confirmée).

Nouveau champ commun : `parties` = `{"racine": "<nom de racine>", "chemin": "<relatif>"}` ou `null` (inconnu) — où
sont les sauvegardes (« Même question pour les emplacements de parties »).

Exemple servi (projet) — Skyrim SE, Epic :

```json
GET /api/jeux/v1/nexus/skyrimspecialedition/savoir?boutique=epic
{"ok": true, "jeu": "skyrimspecialedition", "boutique": "epic", "etat": "a_confirmer", "revision": "…",
 "version_jeu_visee": "1.7",
 "exe": {"racine": "jeu", "chemin": "SkyrimSE.exe"},
 "racines": [{"nom": "data", "base": "jeu", "chemin": "Data"},
             {"nom": "appdata_jeu", "base": "appdata_local", "chemin": "Skyrim Special Edition EPIC"},
             {"nom": "mes_jeux", "base": "documents_my_games", "chemin": "Skyrim Special Edition EPIC"}],
 "activation": {"fichier": {"racine": "appdata_jeu", "chemin": "plugins.txt"}, "format": "liste_texte",
                "prefixe_actif": "*", "encodage": "utf-8", "extensions": [".esp", ".esm", ".esl"]},
 "parties": {"racine": "mes_jeux", "chemin": "Saves"},
 "chargeurs": [{"nom": "SKSE64 (build Epic Games Store)", "mod_id": null,
                "note": "hors Nexus (skse.silverlock.org) : prendre le build marqué Epic Games Store, pas celui de Steam"}],
 "...": "le reste du savoir commun (reconnaissance, ne_jamais_ecraser, famille, gestionnaire…) inchangé"}
```

Sans `boutique` : la réponse de 1.65, inchangée (`version_jeu_visee: "1.6"`, `Skyrim Special Edition`).

## 3. Le plan de pose — `GET …/plan?boutique=…`

Même paramètre, même liste ; le plan est calculé sur le savoir **de cette boutique**. Boutique `inconnu` pour ce jeu
→ `{"ok": true, "etat": "inconnu", "motif": …}` sans plan (jamais un plan calculé sur une autre boutique).

## 4. Déclarer le choix de la personne — `POST /api/jeux/v1/nexus/correspondances`

Frogtend l'envoie **seulement après le choix explicite de la personne** parmi des candidats `moyenne` (jamais seul).

Corps : `{"boutique": "epic", "id": "<AppName>", "domaine": "<domaine Nexus>"}` (+ `epic_namespace`, `epic_item`
facultatifs). Réponse 200 : `{"ok": true, "etat": "proposee" | "etablie"}`.

- **Idempotent** : le même trio rend la même réponse.
- `proposee` jusqu'à la confirmation d'un admin (écran « 🧩 Mods PC ▸ 🏪 Jeux de boutique reliés à Nexus », ou l'IA) ;
  ensuite `etablie` pour tout le monde (`/nexus/jeux?epic_app=` la rend en `haute`). Un jeton **admin** établit
  d'emblée (le choix d'un admin vaut confirmation).
- Erreurs : 400 `corps_invalide` (boutique hors liste, `id` vide ou avec un caractère non permis, corps non objet) ;
  404 `introuvable` (domaine inconnu de Nexus) ; 409 `deja_etablie` (ce jeu est déjà relié à un AUTRE domaine — un
  admin le change depuis l'écran).

```json
POST /api/jeux/v1/nexus/correspondances
{"boutique": "epic", "id": "ac82db5035584c7f8a2c548d98c86b2c", "domaine": "skyrimspecialedition"}
→ {"ok": true, "etat": "etablie"}          (Skyrim SE Epic : déjà établi par l'amorce)
```

## 5. Réponses de Frogtend (06/12) intégrées

1. `par` et `boutique` dans `/nexus/jeux` : OK (des ajouts ; Frogtend ignore ce qu'il ne connaît pas).
2. Choix d'un candidat moyen : le DIRE à Firehouse (§ 4), proposée → établie par un admin.
3. Défaut `["steam", "gog"]` pour un savoir d'avant 1.66 (Cyberpunk de Seb est GOG et marche — inchangé). **Famille
   Bethesda** : `skyrimspecialedition` déclare `boutiques: ["steam"]` ; GOG aurait ses propres dossiers (« Skyrim
   Special Edition GOG », d'après la communauté, NON vérifié chez Seb) → GOG reste `inconnu` + motif, jamais les
   chemins Steam.
4. `parties` : racine + chemin suffit.
5. `plugins.txt` en minuscules (Windows ignore la casse ; Frogtend ouvre le fichier existant).

Remarques : la FileVersion relevée est 1.7.104.0 pour `version_jeu_visee` « 1.7 » ; les différences Epic restent
`a_confirmer` tant que l'essai réel de Seb n'est pas fait.

## 6. Ajouts à la forme de 1.65 (même sans paramètre)

- `/nexus/jeux` : chaque entrée porte `par` (et `boutique` quand le critère la dit).
- `savoir` : `boutiques` (liste) et `parties` (`null` = inconnu) sont toujours présents.
