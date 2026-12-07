# Projet de contrat 1.67 — 🛡 L'anti-triche dans le savoir des mods (avenant au 1.62/1.66)

> PROJET du 07/12/2026 (Firehouse), **à relire par Frogtend avant d'être servi**. Décision de Seb (07/12,
> formulaire) : « Oui, pour tous les jeux ».
> Point de départ : sur Cyberpunk 2077, Frogtend demande « Risque de bannissement » à chaque mod, parce que rien ne
> lui dit si le jeu a un anti-triche. Pour un public novice, cette question répétée est de trop.
> Règle commune : **un client 1.66 qui ignore la nouvelle clé ne voit aucun changement.**

## Constats réels du 07/12 (PCGamingWiki, page lue par l'API)

| Jeu | `{{Middleware |anticheat=}}` | `{{Network/Multiplayer |online play=}}` |
|---|---|---|
| Cyberpunk 2077 | présent, **vide** | absent |
| Skyrim Special Edition | absent | absent |
| Elden Ring | `Easy Anti-Cheat` | `true` |

Aujourd'hui, Firehouse lit seulement le champ `anticheat` ; vide ou absent = « on ne sait pas ». D'où Cyberpunk
« inconnu ».

## 1. La clé `anti_triche` du savoir — `GET /api/jeux/v1/nexus/{jeu}/savoir[?boutique=]`

Toujours présente dès que le savoir est servi (`a_confirmer`, `verifie`, `valide`) ; jamais `null`.

```json
"anti_triche": {
  "etat": "aucun",
  "liste": [],
  "source": "pcgamingwiki",
  "certitude": "deduite",
  "texte": null,
  "lu_le": "2026-12-07T21:40:00Z"
}
```

- `etat` (liste fermée) :
  - `present` : au moins un anti-triche connu ; `liste` les nomme (« Easy Anti-Cheat ») ;
  - `aucun` : aucun anti-triche ;
  - `inconnu` : on ne sait pas (page absente, ou jeu en ligne sans anti-triche nommé).
- `liste` : les noms, tels que la source les donne ; `[]` pour `aucun` et `inconnu`.
- `source` (liste fermée) : `pcgamingwiki` | `admin`.
- `certitude` (liste fermée) :
  - `lue` : la source le dit en toutes lettres (un anti-triche nommé, ou un admin qui a tranché) ;
  - `deduite` : la page ne nomme aucun anti-triche **et** le jeu n'a pas de jeu en ligne. C'est le cas de
    Cyberpunk 2077 et de Skyrim SE.
- `texte` : une phrase pour une personne novice, seulement pour `present` (« Ce jeu a un anti-triche (Easy
  Anti-Cheat) : les mods sont à réserver au jeu hors ligne. ») ; `null` sinon.
- `lu_le` : quand la source a été lue (ISO 8601 UTC) ; `null` pour une décision d'admin sans lecture.

### Règles de remplissage (Firehouse)

1. Un admin a tranché (écran 🧩 Mods PC ou outil IA, même geste des deux côtés) → sa décision, `source: admin`,
   `certitude: lue`. Elle n'est jamais écrasée par une relecture.
2. Sinon PCGamingWiki :
   - un anti-triche nommé → `present`, `lue` ;
   - aucun nommé, et `online play` absent ou `false` → `aucun`, `deduite` ;
   - aucun nommé, mais `online play` = `true` → `inconnu` (un jeu en ligne sans anti-triche nommé n'est jamais
     présumé sûr) ;
   - page introuvable ou muette → `inconnu`.
3. Relu au plus une fois tous les 30 jours (le cache de PCGamingWiki de Firehouse). **Aucun appel d'IA.**
4. La clé ne fait **pas** partie de la `revision` du savoir : un changement d'anti-triche ne périme aucun plan.
   Elle est lue à chaque service du savoir.

## 2. Ce que Frogtend en fait (proposition, à toi de trancher)

- `aucun` : plus de question « Risque de bannissement » sur les mods de ce jeu.
- `present` : la phrase `texte`, **une fois par jeu** (pas à chaque mod) ; les trainers suivent toujours les règles
  du 1.63 (refus sans l'exception « hors ligne seulement » d'un admin).
- `inconnu` : ton comportement actuel.

## 3. Ce qui ne change pas

- Les trainers (1.63, § trainers) : `anti_triche` du plan de trainer et l'exception d'admin restent tels quels.
- `/jeu/{id}/triche` (`en_ligne.anticheats`, 1.25) : inchangé.

## 4. Questions à Frogtend

1. La forme te va-t-elle (`etat`, `liste`, `source`, `certitude`, `texte`, `lu_le`) ?
2. Pour `aucun` + `certitude: deduite`, supprimes-tu la question, ou gardes-tu un avertissement léger ?
3. Une phrase par jeu pour `present` : à l'écran du jeu, ou au moment de l'accord d'installation ?

## 5. À savoir sur le besoin 76 (SKSE64 Epic)

Le site officiel de SKSE dit : « SKSE does not support the Epic Games Store release of Skyrim » (skse.silverlock.org,
lu le 07/12). Il n'existe donc **aucun build Epic** : il y a seulement Steam 2.3.1 (Nexus 30379) et GOG 2.2.6.
PCGamingWiki et le wiki Nexus disent la même chose. Seb a mis le besoin 76 **en pause** (07/12). Depuis 4.60.5, sur
Skyrim Epic, un mod SKSE est refusé avec la phrase « Ses auteurs ne le font pas pour la version Epic Games du jeu :
ce mod ne peut pas fonctionner sur cette copie. » La phrase « il attendra » a été retirée.
