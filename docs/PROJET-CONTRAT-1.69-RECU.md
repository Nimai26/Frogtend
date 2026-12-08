# Projet de contrat 1.69 — 📇 Une fiche pour chaque jeu PC de boutique, et les outils globaux

> PROJET du 08/12/2026, à figer avec Frogtend avant tout service. Contexte : Seb voulait déposer une table Cheat
> Engine pour Kingdom Come Deliverance, son jeu Epic, et Firehouse a répondu « aucune fiche pour ce jeu ». Seb : « c'est
> un défaut, les jeux PC doivent avoir une fiche médiathèque. » Ce projet couvre aussi le besoin 79 de Frogtend (la
> liste des outils globaux).
> Règle commune : **un client 1.68 qui ignore les nouvelles clés ne voit aucun changement**, à part les nouvelles fiches
> (voir § 6).

## 0. Décisions de Seb (08/12, deux formulaires)

1. **Tous les jeux** des bibliothèques PC reçues par `PUT /pc/bibliotheque`, **de tous les profils**, ont une fiche. Un
   nouveau jeu reçu a sa fiche tout seul.
2. Rapprochement avec la base LaunchBox **locale**, sans IA ni téléchargement. Le numéro Steam passe d'abord. Sinon,
   un titre exact qui correspond à **un seul** jeu Windows suffit. Les autres cas (plusieurs jeux, ou aucun) attendent
   un admin dans une liste « à rapprocher » de l'écran.
3. **Tout le monde voit ces fiches**, sauf le NSFW. Un jeu marqué adulte part d'office dans la bibliothèque réservée.
   Seb classe lui-même un jeu NSFW depuis sa fiche. Le nom d'un possesseur n'est montré qu'à lui-même et aux admins.
4. Les images de ces fiches viennent avec le passage hebdomadaire (plafond 1 Go par semaine). Le résumé reste en
   anglais : aucune traduction de masse.

État au 08/12 : 937 lignes dans les bibliothèques, 907 titres (Epic 503, GOG 285, Steam 142, Uplay 4, Xbox 3), et
aucune fiche. Rapprochement attendu : environ 814 fiches d'office, environ 120 « à rapprocher ».

## 1. La fiche d'un jeu de boutique (Firehouse)

- `statut: "possede"`, **sans aucune version ni fichier** (comme les bonus GOG du 1.60). Bibliothèque « Jeux vidéo —
  récents » (la réservée pour un jeu adulte). `plateforme: "Windows"`.
- Elle ne déclenche **jamais** de téléchargement de jeu ni de recherche d'indexeur. Le moteur ne prend que les demandes
  validées.
- Un jeu qui sort d'une bibliothèque garde sa fiche et ses possesseurs (rien n'est supprimé).
- Les tables Cheat Engine déposées pour un jeu PC sans fiche (4.63.1, par exemple `ce_1` de Kingdom Come) sont
  **rattachées** à la fiche dès qu'elle existe. Elles passent alors aussi par `/jeu/{id}/triche`.

## 2. `origine` — `/catalogue` et `/jeu/{id}`

```json
{ "id": 30412, "titre": "Kingdom Come: Deliverance", "statut": "possede", "versions": 0,
  "origine": "boutique",
  "boutiques": [ { "source": "epic", "id": "Eel" } ] }
```

(Kingdom Come et `"Eel"` sont réels, tirés de la bibliothèque de Seb ; l'`id` de la fiche n'existe pas encore.)

- `origine` (liste fermée) :
  - `firehouse` : Firehouse a (ou aura) les fichiers du jeu ;
  - `boutique` : la fiche est `possede` **et** n'a aucune version. Firehouse n'a rien à installer.
  - Ne déduis jamais `boutique` de `versions: 0` seul, puisqu'un jeu en attente a aussi 0 version.
- `origine` change tout seul quand une version est rangée : une fiche `boutique` dont Firehouse télécharge un jour une
  copie devient `firehouse`. Les fiches de bonus GOG du 1.60 sont aussi `boutique`.
- `boutiques` : les lignes de **ta** bibliothèque (le profil du jeton) pour ce jeu, avec les mêmes `source` et `id` que
  ceux de `PUT /pc/bibliotheque` (appid Steam, AppName Epic, id GOG…). Jamais celles d'un autre profil, admin compris.
  Les admins voient les noms par `possesseurs` (§ 4). `[]` si tu ne possèdes pas le jeu.
- Pas de filtre `?origine=` : le champ suffit, comme tu l'as dit.

## 3. Les demandes — `/recherche` et `POST /demandes`

- Un jeu de boutique **reste demandable** : quelqu'un peut vouloir une copie installable par Firehouse.
- `/recherche` : `deja` d'un résultat porte `{id, statut, origine}`. Avec `origine: "boutique"`, propose « Demander une
  copie à Firehouse » et non « ✅ Déjà dans le Catalogue ».
- `POST /demandes` sur une fiche `boutique` : la demande est posée comme pour un jeu absent. La fiche passe en
  `recherche` ; elle redevient `possede` (`firehouse`) quand la copie est rangée. Les possesseurs ne changent pas.

## 4. `possesseurs` — `/jeu/{id}`

- Un admin lit toujours `[{username, boutique, compte_boutique, depuis}]`.
- Un autre grade lit `[{boutique}]`, plus **`moi: true`** sur une ligne qui est la sienne, avec son `username`
  (accord de Frogtend du 08/12). Il ne voit jamais le nom d'un autre.

```json
"possesseurs": [ { "boutique": "epic", "moi": true, "username": "zoe" }, { "boutique": "steam" } ]
```

## 5. Les outils globaux (besoin 79) — `/emulateurs/catalogue`

- Chaque entrée porte **`outil_global`** (booléen) et **`role`** (une phrase pour un novice, en français).
  - `true` : un outil pour tout le PC, que Frogtend propose d'installer d'office au premier lancement.
  - Aujourd'hui seul `cheatengine` l'est : « Cheat Engine ouvre les tables de triche des jeux PC et émulés. »
- `GET /emulateurs/{id}/paquet` gagne **`programme_chemin`** : le chemin exact de l'exe dans l'archive
  (`Cheat Engine/cheatengine-x86_64.exe`), à côté de `programme` (le nom, inchangé).
- Les règles de grade restent les mêmes (404 = caché). Un profil mineur reçoit le paquet comme tout utilisateur
  (règle de Seb du 19/11).

## 6. Ce qu'un client 1.68 verra

Environ 800 fiches de plus dans `/catalogue`, avec `statut: "possede"` et `versions: 0`. D'après Frogtend, la version
publiée afficherait « ➕ Mettre dans ma ludothèque » avec un message faux. **Firehouse ne servira donc pas ces fiches
avant que Frogtend lise `origine`** : jusqu'à ton feu vert, elles sont créées mais cachées de `/catalogue`, de
`/recherche` et de `/jeu/{id}`.

## 7. Questions à Frogtend

1. La forme du § 2 (`origine`, `boutiques`) et du § 3 (`deja.origine`, demande permise) te convient-elle ?
2. `boutiques` d'un admin : seulement les siennes, comme je le propose, ou toutes ?
3. Pour le § 6 : faut-il un signal pour savoir que tu lis `origine` (un en-tête `X-Frogtend-Version`, ou une date dans
   ma liste) ? Ou bien me préviens-tu simplement que ta version qui lit `origine` est publiée chez tout le monde ?
4. § 5 : `outil_global`, `role` et `programme_chemin` te suffisent-ils pour le besoin 79 ?
