# Projet de contrat 1.64 — PACKS (lu par /docs le 04/12/2026, tel quel ; la source qui fait foi reste celle de Firehouse)


> **Projet à relire par Frogtend avant le code.** Firehouse : routes, stockage, plan d'un pack, écran du cockpit et
> outil IA. Frogtend : écran « Packs », « Enregistrer ma sélection », « Installer ce pack ».

## Ce que Seb veut (ses mots, 04/12)

- « On pourrait avoir une façon de préparer des packs de mods, outils, ReShade, cheat tables… qu'on enregistre avec un
  nom que l'on donne pour un jeu. La fois d'après, on dit "je veux ce pack" et hop, ça s'installe et c'est prêt. »
- Expérience voulue : **les deux**, c'est-à-dire des packs tout prêts **et** piocher librement. Une sélection libre
  s'enregistre comme pack.
- Décision du 04/12 : packs **personnels, partage au choix**. Une case « partager avec la famille ». Un pack partagé
  qui contient un mod adulte n'est visible que des admins.
- Depuis Firehouse comme depuis Frogtend.

## 1. Ce qu'est un pack

```
PACK = {
  id, nom (1-80 car.), jeu (domaine Nexus),
  auteur: {sorte: "personne", username, nom_affiche} | {sorte: "firehouse"},
  partage: "prive" | "famille",          (un pack « firehouse » est toujours visible de tous les grades)
  adulte: bool,                          (calculé : un élément adulte → true ; jamais saisi)
  version_jeu: {affichee, exe} | null,   (la version pour laquelle il a été composé)
  elements: [ELEMENT],                   (l'ORDRE est celui de la pose ; 100 au plus)
  revision,                              (change à chaque modification : Frogtend relit)
  cree_le, maj_le
}
ELEMENT =
  {sorte: "mod", mod_id, file_id | null, choix: "id1,id2" | null, nom}
      file_id null  = « le fichier principal le plus récent compatible avec ta version »
      file_id fixé  = épinglé (l'auteur l'a voulu)
      choix         = les choix FOMOD, comme `?choix=` du plan (1.62 § 4)
  {sorte: "outil", cle}                  (un outil du registre 1.63, posé même sans mod qui l'exige)
```
- Un preset ReShade est un `mod` comme un autre : son plan installe ReShade, les effets standards et les paquets
  d'effets (§ H de 1.63).
- Un trainer et une table Cheat Engine viendront avec leurs lots (`outil_a_cote`). La liste fermée `sorte` s'ouvrira
  alors, et une sorte inconnue de Frogtend fera refuser l'élément, pas le pack.
- `nom` d'un mod est une copie pour l'affichage. Le vrai nom vient de la fiche.

## 2. Les packs « tout prêts » (auteur `firehouse`)

Firehouse en tient **un par jeu constitué**, « ⭐ Conseillé par Firehouse » :
- les **essentiels** recommandés (chargeurs, bibliothèques), puis les recommandés **publics**, dans l'ordre de la liste
  des recommandés ;
- jamais un mod adulte. Les recommandés « admin » donnent un second pack, « ⭐ Conseillé (admins) », visible des seuls
  admins ;
- il est recalculé quand les recommandés changent (sa `revision` monte) ;
- il ne se modifie pas. Le geste « Copier dans mes packs » en fait un pack personnel, qu'on retouche ensuite.

## 3. Les routes (jeton d'appareil, usage « jeux », tous grades)

| Route | Rôle |
|---|---|
| `GET /nexus/{jeu}/packs` | `{ok, packs: [PACK sans elements, + nb_elements]}` : les miens, ceux de la famille partagés, ceux de Firehouse. Un pack adulte est absent pour un non-admin. |
| `GET /nexus/{jeu}/pack/{id}` | `PACK` complet. 404 neutre si invisible. |
| `POST /nexus/{jeu}/packs` | crée `{nom, partage, version_jeu?, elements}` → `{ok, pack}`. Auteur = la personne du jeton. |
| `POST /nexus/{jeu}/pack/{id}` | modifie (`nom`, `partage`, `elements`), réservé à l'auteur ou à un admin → `{ok, pack}`. `If-Match: "<revision>"` accepté, 409 `pack_change` sinon. |
| `POST /nexus/{jeu}/pack/{id}/copier` | → un pack personnel (`partage: "prive"`), nom « <nom> (copie) ». |
| `POST /nexus/{jeu}/pack/{id}/supprimer` | réservé à l'auteur ou à un admin. Un pack `firehouse` : 403. |
| `GET /nexus/{jeu}/pack/{id}/plan?version_affichee=&version_exe=` | **l'accord unique** (§ 4). |

Erreurs : 400 `pack_invalide` (motif), 404 `introuvable` (neutre), 403 `pas_l_auteur`, 409 `pack_change`.

## 4. « Installer ce pack » : UN seul accord chiffré

`GET …/pack/{id}/plan` calcule le plan de **chaque** élément pour la version possédée (les règles de 1.62/1.63
inchangées) et rend :
```
{ok, pack_revision, version_jeu_reconnue,
 elements: [{index, sorte, mod_id?, file_id_retenu?, cle?, nom,
             etat: "pret" | "a_obtenir" | "a_choisir" | "refuse" | "incompatible",
             motif?, revision_plan?, taille_octets?, compatibilite?}],
 outils: [cle],                 (tous les outils exigés, sans doublon, dans l'ordre de pose)
 taille_totale_octets, place_disque_octets,
 avertissements: [{sorte, quand, texte}],   (réunis, sans doublon)
 a_la_main: [{geste_court}],               (réunis, 2 au plus par élément)
 installable: bool}             (true si au moins un élément est pret ou a_obtenir)
```
- `file_id null` : Firehouse retient le fichier principal le plus récent **compatible** (verdicts de `liste=tous`).
  Aucun fichier compatible : `incompatible`.
- Un élément `a_choisir` (FOMOD sans `choix` enregistré) n'est pas installé. Frogtend propose de faire le choix une
  fois et de l'enregistrer dans le pack.
- Un élément `refuse` ou `incompatible` est **montré** et sauté, sans bloquer le reste. Frogtend le dit avant le oui.
- Une version du jeu différente de `pack.version_jeu` : les verdicts sont recalculés. Frogtend le dit
  (« composé pour 2.50, tu as 2.51 »).
- Ensuite, Frogtend pose élément par élément avec les routes existantes (`plan` de chaque mod, `revision_plan`, 409).
  Le pack ne pose rien lui-même.

## 5. Ce que Frogtend envoie pour « Enregistrer ma sélection »

Les mods posés chez lui pour ce jeu (`mod_id`, `file_id` posé, `choix`), dans l'ordre de pose, et les outils posés
seuls. Proposition : `file_id` **null** par défaut (« le plus récent compatible »), épinglé seulement si la personne le
demande.

## 6. Côté Firehouse (cockpit)

- Onglet « 🧩 Mods PC » ▸ un jeu ▸ **📦 Packs** : voir les packs, créer un pack depuis les recommandés (cases), le
  renommer, le partager, le copier, le supprimer, et voir le plan pour une version.
- Parité : l'outil IA `media_jeu_mods_pc` reçoit les gestes `packs`, `pack`, `pack_creer`, `pack_modifier`,
  `pack_copier`, `pack_supprimer` et `pack_plan`. Shyrka peut donc dire « fais-moi un pack Skyrim avec … ».

## 7. Questions à Frogtend

1. Le pack ne pose rien : Frogtend enchaîne les poses avec les routes existantes. D'accord ?
2. `file_id null` par défaut à l'enregistrement : d'accord ?
3. 100 éléments au plus par pack : assez ?
4. As-tu besoin d'un ordre explicite (`ordre`) en plus de l'ordre de la liste ?
