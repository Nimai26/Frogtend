# Projet de contrat 1.68 — 🎯 Les TABLES CHEAT ENGINE servies (besoin 77 de Frogtend)

> FIGÉ le 08/12/2026 (« bon pour figer » de Frogtend avec a, b, c — § 8). Lot T1 servi par Firehouse 4.62.0
> (`API_JEUX_VERSION` 1.68) : dépôt par un admin, relecture, service, fichier, retours. Lot T2 (FearLess) à venir.
> Décisions de Seb :
> - 07/12 (formulaire) : tables CE après SKSE64 et l'anti-triche ; un compte FearLess pour Firehouse (coffre), dont
>   Seb valide la création au moment de la faire.
> - 04/12 : une table .CT s'ouvre dans Cheat Engine visible.
> - 08/12 : « Oui on permet la triche hors ligne » pour les MODS ; Seb a confirmé à Frogtend (« Confirmé A ») que
>   Cheat Engine et les trainers restent au refus sur un jeu à anti-triche (règle 1.63, exception d'un admin).
>   ⚠️ 09/12 (besoin 80, Seb) : Cheat Engine N'EST PLUS refusé — voir (d) ; les trainers, si.
> Règle commune : **un client 1.67 qui ignore les nouvelles clés ne voit aucun changement** (`cheat_engine` reste une
> liste, vide tant qu'aucune table n'est servie).

## 0. Réponses aux 8 points du besoin 77

| Point | Réponse |
|---|---|
| 1. Où vit la table | `/jeu/{id}/triche` ▸ `cheat_engine[]` (par media_id : PC **et** émulé), et `/triche/recherche` pour un jeu sans fiche. Pas dans le registre `/nexus/outils` : une table n'est pas un outil, elle appartient à un jeu. |
| 2. Identité | `cle` stable `ce_<n>`, `revision`, `nom_fichier` exact, `taille`, `sha256` ; `GET\|HEAD …/fichier` avec Range/206, ETag = sha256, 409 `table_changee`, 404 si caché. `.CETRAINER` refusé au dépôt. |
| 3. Cible | `cible` : `plage` (forme des trainers), `version_exe` confirmées, `processus`, `bits` ; `emule` pour un jeu émulé (`emulateur`, `coeur`, `serial`, `region`, `extension_memoire`). |
| 4. Sécurité | `securite` : `lua`, `lua_global`, `appels_sensibles` (liste fermée), `table_version`, `ce_min`, `verdict` ; table **relue avant service**. Anti-triche : `anti_triche` (forme 1.67) ; jeu `present` = table servie avec l'avertissement `anti_triche` (« Risque de bannissement », Seb 09/12 ; plus de refus), « Hors ligne seulement » avec l'exception d'un admin. |
| 5. Origine | `source` {`sorte` depot\|fearless, `url_affichee`, `auteur`, `publie_le`}. Usage privé de la famille (Seb 28/10) : la licence n'est pas un motif de refus. Compte FearLess : décidé par Seb (§ 6). |
| 6. Grade | Comme la fiche : caché = 404 comme inexistant ; table d'un jeu adulte = admin seul. |
| 7. Français | `entrees[]` avec `description_fr` et `touche` (§ 3). |
| 8. Retours | `POST /triche/tables/retours` (§ 5), même logique que les trainers. |

## 1. La forme d'une table dans `cheat_engine[]`

```json
{
  "cle": "ce_12",
  "revision": 3,
  "nom": "Elden Ring — table de Hexinton",
  "nom_fichier": "ELDEN RING_v1.16.1.CT",
  "taille": 482113,
  "sha256": "…",
  "url": "/api/jeux/v1/triche/tables/ce_12/fichier",
  "cible": {
    "plage": {"texte": "v1.16.1", "min": "1.16.1", "max": "1.16.1", "ouverte": false},
    "version_exe": ["1.16.1.0"],
    "processus": "eldenring.exe",
    "bits": 64,
    "emule": null
  },
  "securite": {
    "table_version": 45,
    "ce_min": "7.5",
    "lua": true,
    "lua_global": false,
    "appels_sensibles": [],
    "verdict": "sure",
    "motif": null
  },
  "anti_triche": {"etat": "present", "liste": ["Easy Anti-Cheat"], "texte": "Ce jeu a un anti-triche (Easy Anti-Cheat) : …"},
  "refus": null,
  "avertissements": [{"sorte": "anti_triche", "texte": "Hors ligne seulement : …"}],
  "source": {"sorte": "fearless", "url_affichee": "https://fearlessrevolution.com/viewtopic.php?t=…",
             "auteur": "Hexinton", "publie_le": "2026-11-30"},
  "entrees": [
    {"id": 1, "parent": null, "type": "script", "description": "Infinite HP",
     "description_fr": "Santé infinie", "touche": "F1", "enfants": false, "valeurs_proposees": []}
  ],
  "retours": {"lancement_ok": 4, "lancement_plante": 0}
}
```

- **`cible.plage`** : lue dans le titre du sujet ou le nom du fichier (« v1.16.1 », « Steam 1.4.13 ») ; un admin la
  corrige. `null` partout = inconnue.
- **`cible.version_exe`** : les versions où un `lancement_ok` a été reçu (§ 5). Vide au départ.
- **`cible.processus`** : lu dans la table (`<ProcessName>`, `openProcess("…")`, liste d'attache automatique), sinon
  posé par un admin ; `null` = inconnu.
- **`cible.bits`** : 32 | 64 | null (déduit du processus connu du jeu, sinon null).
- **`cible.emule`** (jeu émulé seulement, sinon `null`) : `{emulateur: "<clé de /emulateurs>"|null, coeur: "<cœur
  RetroArch>"|null, serial|null, region|null, extension_memoire: "<texte>"|null}`. Les tables d'émulateurs dépendent
  presque toujours de l'émulateur et de sa version : sans `emulateur`, Frogtend la propose comme « non essayée ».
- **`anti_triche`** : la clé 1.67 du jeu PC (`etat`, `liste`, `texte`) ; `null` pour un jeu émulé.
- **`refus`** : toujours `null` pour l'anti-triche depuis le 09/12 (besoin 80, décision de Seb confirmée par
  formulaire) ; le champ reste dans la forme. Avant : `"anti_triche"` pour un jeu `present` sans exception d'un admin.
  Les trainers, eux, gardent leur refus.
- **`avertissements[]`** (`sorte` en liste fermée) : `anti_triche` (jeu `present` : « Risque de bannissement… joue sans
  connexion » ; avec l'exception d'un admin : « Hors ligne seulement… » — Frogtend en fait sa question « ⚠ Risque de
  bannissement », la personne choisit), `version`
  (plage qui ne couvre pas ou inconnue), `lua` (la table exécute du Lua à l'ouverture), `emulateur` (table d'émulé
  sans émulateur nommé).

## 2. La relecture avant service (`securite`)

Une .CT est du XML ; elle peut exécuter du code. Firehouse la relit **au dépôt**, sans jamais l'exécuter :

1. **Format** : XML `CheatTable` lisible (parseur sûr, sans entités externes), ≤ 20 Mo. Sinon : refus `illisible`. Un
   `.CETRAINER` (Cheat Engine embarqué, exe) est refusé : `cetrainer`.
2. **`table_version`** : l'attribut `CheatEngineTableVersion` ; **`ce_min`** : la version de Cheat Engine qui l'écrit
   (table de correspondance maison ; `null` si inconnue). Frogtend sert CE 7.7 : une table plus récente que 7.7 reçoit
   l'avertissement `version`.
3. **Lua** : `lua_global` = un `<LuaScript>` de table (exécuté à l'ouverture, sur question de CE) ; `lua` = du Lua
   quelque part (global, `{$lua}` dans un script, `LuaCall`).
4. **`appels_sensibles`** (liste fermée), cherchés dans tout le Lua et l'assembleur :
   - `executer_programme` : `shellExecute`, `createProcess`, `os.execute`, `io.popen`, `runCommand` ;
   - `fichiers` : `io.open`, `os.remove`, `os.rename`, `deleteFile`, `writeToFile` ;
   - `reseau` : `getInternet`, `socket`, `http`, `downloadFile` ;
   - `charger_code` : `loadstring`, `load(`, `dofile`, `loadfile`, `require` hors modules de CE ;
   - `dll` : `injectDLL`, `loadLibrary`, `LoadLibrary`.
5. **`verdict`** :
   - `sure` : aucun appel sensible ;
   - `relue_admin` : appels sensibles présents, mais un admin a lu le script et l'a accepté (écran ou outil IA) ;
   - `refusee` : appels sensibles non acceptés. **Une table `refusee` n'est jamais servie** (absente de
     `cheat_engine[]` pour tout le monde ; visible sur l'écran d'admin avec son motif).

## 3. Les entrées en français (`entrees[]`)

- Toutes les `CheatEntry` de la table, à plat : `id` (celui de la table), `parent` (id du groupe ou `null`), `type`
  (`script` | `valeur` | `groupe`), `description` (telle quelle), `touche` (le premier raccourci, « F1 »,
  « Ctrl+Num 1 », sinon `null`). Au plus 500 entrées ; au-delà, les 500 premières dans l'ordre de la table.
- **`description_fr`** : traduite par l'IA **une fois par table**, au dépôt ou à l'arrivée (un appel, quelques
  centimes), corrigeable par un admin ; `null` tant que non traduite. Une arrivée en lot (FearLess) suit la règle de Seb :
  échantillon de 3 montré, puis accord chiffré.
- Frogtend coche une entrée en la désignant par son `id` (via le Lua de CE chez lui, `getAddressList().getMemoryRecordByID`).

## 4. Les routes

- **`GET /api/jeux/v1/jeu/{id}/triche`** et **`GET /api/jeux/v1/triche/recherche`** : `cheat_engine[]` rempli (même
  ordre : `version_exe` confirmée, puis plage qui couvre, puis la plus récente). `note` vaut `null` dès qu'une table
  est servie (besoin 80 ; avant le 09/12 elle restait servie par erreur).
- **`GET|HEAD /api/jeux/v1/triche/tables/{cle}/fichier`** : le .CT tel que déposé. Range/206, `ETag` = sha256,
  `X-Sha256`, `X-Revision`, `Content-Disposition: attachment` avec `nom_fichier`. 404 `introuvable` (inexistante,
  cachée ou refusée), 409 `table_changee` (fichier abîmé sur le disque). Corps des erreurs (relevé réel 09/12) :
  `{"ok": false, "code": "introuvable", "detail": "introuvable"}` et
  `{"ok": false, "code": "table_changee", "detail": "le fichier de la table est abîmé chez Firehouse"}`. En-têtes :
  `ETag: "<sha256>"` (**avec** guillemets), `X-Sha256: <sha256>` (sans), `X-Revision: <n>`. Une table d'un jeu dont la
  fiche est cachée à Frogtend (« née de la bibliothèque », 1.69 § 8.3) reste servie : le 404 relevé sur `ce_1` le
  09/12 est corrigé en 4.67.0 ; un jeu réservé reste fermé.
- **Écran d'admin** (cockpit, 🧩 Mods PC ▸ jeu ▸ onglet Trainers ; pour un jeu émulé, la route par `media_id`) :
  déposer un .CT (jeu, page d'origine), corriger plage, processus, émulateur, traductions, accepter ou refuser un
  script. Routes `GET /api/jeux/tables-ce?media_id=|jeu=`, `POST /api/jeux/tables-ce/deposer`, `GET
  /api/jeux/tables-ce/{cle}/scripts`, `POST /api/jeux/tables-ce/{cle}/{accepter|corriger|retirer|traduire}` ; outil
  IA `media_jeu_tables_ce` (mêmes gestes, sauf le dépôt).

## 5. Les retours

`POST /api/jeux/v1/triche/tables/retours` avec `{retours: [{cle, revision, version_exe|null, serial|null,
emulateur|null, version_emulateur|null, evenement, le}]}` (mesure : § 8 point 5).
- `evenement` (liste fermée) : `lancement_ok` (la table s'est ouverte, attachée au jeu, et la partie a duré plus de 120
  s) ou `lancement_plante` (le jeu s'est arrêté moins de 60 s après l'ouverture de la table). Rien entre les deux.
- Lot ≤ 50, idempotent, 429 respecté, réponse `{ok, recus}`. **Aucune identité gardée** : seulement des compteurs
  agrégés par (cle, revision, version_exe, serial, emulateur, evenement).
- Un `lancement_ok` pour une `version_exe` la range dans `cible.version_exe`.

## 6. D'où viennent les tables (côté Firehouse, rien à coder chez Frogtend)

- **Lot T1, tout de suite** : un admin **dépose** un .CT depuis l'écran (comme les trainers), avec la page d'origine.
  Aucun téléchargement par Firehouse.
- **Lot T2, ensuite** : Firehouse lit FearLess Revolution (forum « Tables ») pour les jeux suivis, avec le compte
  FearLess de Firehouse (créé avec l'accord de Seb **au moment** de la création ; identifiants au coffre ; jamais un
  mot de passe dans un journal). Les nouvelles tables passent par la même relecture (§ 2) ; une table plus récente
  pour un jeu prévient l'admin.

## 7. Questions à Frogtend

1. **Ouverture** : « cheatengine.exe table.CT » puis attache automatique au `processus` ? Ou un `autorun` Lua à toi
   qui fait `loadTable` + `openProcess` ? Le réglage de CE « demander avant d'exécuter le Lua d'une table » reste-t-il
   actif chez toi (Seb le veut visible) ?
2. **`lua_global`** : la question de CE à l'ouverture est en anglais et peu claire pour un novice. Tu la remplaces par
   ta propre question en français avant d'ouvrir (avec la liste `appels_sensibles` vide = « rien de risqué ») ?
3. **Cocher à la manette** : une entrée `script` s'active par son `id` ; une entrée `valeur` (nombre à figer) : tu
   la proposes figée à sa valeur actuelle, ou tu demandes une valeur ?
4. **Émulé** : tu sais lire la version de l'émulateur lancé ? Sinon, `emulateur` seul te suffit ?
5. **Retours** : les seuils 120 s / 60 s des trainers te vont aussi pour les tables ?

## 8. Réponses de Frogtend (08/12) — FIGÉ

**Au § 7 :**
1. **Ouverture** : l'autorun de Frogtend (0.255.0) — fichier de lancement qui expire au bout de 120 s, attache par PID
   (`openProcess(pid)`, PID du jeu lancé par Frogtend), puis `loadTable` du .CT rangé dans le dossier des tables du jeu.
   `cible.processus` sert seulement à vérifier qu'on vise le bon exe ; un écart se dit, sans s'attacher ailleurs.
2. **Question Lua** : seul `loadTable(flux, merge, ignoreluascriptdialog)` la tait (celua 7.7). Le choix (question de
   CE ou question en français de Frogtend) revient à Seb, posé par Frogtend au moment de coder. Contrat inchangé.
3. **Entrée `valeur`** : figée à sa valeur actuelle (`MemoryRecord.Active = true`), aucune saisie à la manette.
   Firehouse ajoute à chaque entrée **`valeurs_proposees`** (`[{valeur, texte, texte_fr}]` : la DropDownList de
   l'entrée, `[]` sinon) et **`enfants`** (bool : l'entrée a des entrées sous elle).
4. **Émulé** : `emulateur` suffit. Les retours acceptent **`version_emulateur|null`** en option.
5. **Retours des tables** (mesure propre aux tables) :
   - `lancement_ok` = table ouverte ET attachée (accusé écrit par l'autorun de Frogtend), puis le jeu tourne encore
     120 s ;
   - `lancement_plante` = le jeu s'arrête moins de 60 s après l'accusé ;
   - sans accusé, aucun retour.

**Précisions figées :**
- (a) **`nom_fichier`** : nom de base seul (ni `\`, ni `/`, ni `:`, ni `..`), extension `.CT`, 200 caractères au
  plus. Firehouse le nettoie au dépôt. Frogtend range sous `<cle>-r<revision>-<nom_fichier>` : aucun souci.
- (b) **`sha256`** : minuscules hexadécimales, 64 caractères. `X-Sha256` aussi sur une réponse 206. Frogtend refuse
  un fichier dont l'empreinte ou la taille diffère.
- (c) **`ce_min`** : chaîne de nombres séparés par des points ; comparaison **numérique champ par champ**, les champs
  manquants valant 0 (« 7.5 » = 7.5.0.0 ≤ 7.7.0.10621). `null` = inconnue → Frogtend affiche l'avertissement `version`.
- (d) **Jeu `present` (Seb 09/12, besoin 80, remplace la règle du 08/12)** : Cheat Engine n'est plus refusé.
  Firehouse sert la table avec `refus: null`, le bloc `anti_triche` et un avertissement `anti_triche` (texte « Risque
  de bannissement », ou « Hors ligne seulement » si un admin a posé l'exception). Frogtend pose sa question « ⚠ Risque
  de bannissement » et la personne choisit. Les trainers restent refusés.
- (d bis) **Textes des entrées (besoin 80)** : `description_fr` et `texte_fr` sont écrits pour un novice — majuscule
  en tête, ni touche du clavier (elle est dans `touche`), ni crochet, ni formule ; un texte vide de sens (« No
  description ») est servi à `null` : Frogtend montre alors `description`. La traduction évite le jargon (« pointeur »,
  « adresse ») ; une entrée purement technique s'appelle « Réglage interne (ne pas modifier) ».
- (d ter) **`note`** : `null` dès qu'une table est servie (elle ne parle que d'une absence).
- (e) Rangement d'une table d'un jeu émulé chez Frogtend : à décider chez lui (jamais à côté d'une ROM importée).
