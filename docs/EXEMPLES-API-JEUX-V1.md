# Exemples RÉELS de l'API jeux v1 (relevés le 29/09/2026 sur Firehouse 2.11.2)

Base publique : `https://jeux.hikari-no-sekai.fr/api/jeux/v1` — en-tête `Authorization: Bearer <jeton>`.
Le jeton se crée dans le cockpit : ⬇️ DL ▸ 🧩 Extension navigateur ▸ « + Nouveau jeton » (Seb te le donne ;
il n'est JAMAIS écrit dans le dépôt). Relevé avec un jeton temporaire, révoqué aussitôt.

## `GET /plateformes` → 200

```json
{
  "ok": true,
  "plateformes": [
    {
      "nom": "MS-DOS",
      "jeux": 1
    },
    {
      "nom": "Nintendo 64",
      "jeux": 1
    }
  ]
}
```

## `GET /catalogue?page=1&par_page=2` → 200

```json
{
  "ok": true,
  "total": 2,
  "page": 1,
  "par_page": 2,
  "suivante": null,
  "jeux": [
    {
      "id": 110,
      "titre": "Dune",
      "annee": 1992,
      "plateforme": "MS-DOS",
      "genres": [
        "Aventure",
        "Stratégie"
      ],
      "statut": "possede",
      "maj_le": "2026-09-29T01:44:40",
      "jaquette": true,
      "versions": 1
    },
    {
      "id": 111,
      "titre": "The Legend of Zelda: Ocarina of Time",
      "annee": 1998,
      "plateforme": "Nintendo 64",
      "genres": [
        "Action",
        "Aventure"
      ],
      "statut": "recherche",
      "maj_le": "2026-09-29T03:06:55",
      "jaquette": true,
      "versions": 0
    }
  ]
}
```

## `GET /jeu/110` → 200

```json
{
  "ok": true,
  "jeu": {
    "id": 110,
    "titre": "Dune",
    "titre_en": "Dune",
    "annee": 1992,
    "statut": "possede",
    "resume": "En l'an de grâce 10191, la planète Arrakis, plus connue sous le nom de Dune et source unique de l'Epice, est au centre de tous les conflits. Les nobles Atréides et les belliqueux Harkonnen s'affrontent depuis des générations pour obtenir le contrôle de cette planète aride et hostile.\n\nVous jouez le rôle de Paul Atréides. L'histoire commence lorsque votre père, le Duc Leto, se voit confier le contrôle de Dune par l'Empereur Padishah. Vous devrez, dans un premier temps, prospecter l'Epice pour le compte de l'Empire. Mais, très vite, les évènements vont s'accélérer. Les Harkonnen ne sont pas loin et complotent contre votre famille.\n\nPour leur faire face, il vous faudra gagner la confiance des mystérieux Fremen, le peuple du Désert, et percer leur secret. Un secret qui pourrait changer la face d'Arrakis...\n\nSorti en 1992, Dune fut la toute première adaptation de l'oeuvre de Frank Herbert en jeu vidéo. Plus inspirée par le film de David Lynch que par le livre lui-même, l'équipe de Cryo a su restituer l'ambiance unique de la planète Arrakis. Les graphismes en 256 couleurs, grandioses pour l'époque, gardent un charme onirique qui ne laisse pas indifférent. Dune vous propose une galerie de personnages inoubliables, de conquérir Arrakis à la manière d'un jeu de stratégie, de traverser la planète en ornithoptère, ou sur le dos d'un ver des sables. Un excellent jeu d'aventure, mais dont les nombreuses qualités sont quelque peu ternies par une interactivité limitée et une aventure linéaire.",
    "genres": [
      "Aventure",
      "Stratégie"
    ],
    "affiche": "326547a74b2c0c437a8d6fc5.jpg",
    "plateforme": "MS-DOS",
    "developpeur": "Cryo Interactive Entertainment",
    "editeur": "Virgin Games",
    "joueurs": "1",
    "cooperatif": false,
    "video": "",
    "launchbox_id": 14133,
    "versions": [
      {
        "telechargement_id": 200,
        "nom": "Version automatique - Jeu CD-ROM avec voix françaises [Abandonware France]",
        "qualite": "Jeu — prêt à jouer",
        "type_source": "ddl",
        "range_le": "2026-09-29T00:40:00",
        "notes": "Le jeu en version CD-ROM, préinstallé et préconfiguré\ndans Dosbox pour être utilisé sous un Windows moderne.\nCette version a été modifiée pour inclure le doublage\nen français de la version console Mega-CD de Sega.\n*Les sous-titres demeurent multilingues.\nMaj 24/08/2019 : Inclus le doublage VF des extraits du film.\nMaj 08/09/2020 : Doublage d'une qualité sonore supérieure.\nMaj 12/10/2025 : Musiques AdLib Gold + Module Surround.",
        "notes_origine": "",
        "notes_a_traduire": false,
        "fichiers": [
          {
            "nom": "Dune (1992) [MS-DOS].exe",
            "taille": 237887038
          }
        ]
      }
    ],
    "annexes": [
      {
        "i": 0,
        "cle": "abandonware_france:manuel:Manuel de Dune",
        "type": "manuel",
        "titre": "Manuel de Dune",
        "taille": 10200711,
        "source": "abandonware_france",
        "texte": false,
        "a_traduire": false
      },
      {
        "i": 1,
        "cle": "abandonware_france:lancement:Lancement sous DOSBox",
        "type": "lancement",
        "titre": "Lancement sous DOSBox",
        "taille": 324,
        "source": "abandonware_france",
        "texte": true,
        "a_traduire": false
      },
      {
        "i": 2,
        "cle": "abandonware_france:solution:Solution",
        "type": "solution",
        "titre": "Solution",
        "taille": 8897,
        "source": "abandonware_france",
        "texte": true,
        "a_traduire": false
      },
      {
        "i": 3,
        "cle": "abandonware_france:astuces:Astuces",
        "type": "astuces",
        "titre": "Astuces",
        "taille": 6517,
        "source": "abandonware_france",
        "texte": true,
        "a_traduire": false
      },
      {
        "i": 4,
        "cle": "abandonware_france:presse:Salons, récompenses et presse",
        "type": "presse",
        "titre": "Salons, récompenses et presse",
        "taille": 6552,
        "source": "abandonware_france",
        "texte": true,
        "a_traduire": false
      }
    ],
    "annexes_lues_le": "2026-09-29T01:09:30"
  }
}
```

## `GET /themes` → 200

```json
{
  "ok": true,
  "version": "58f6aa1e85098f91",
  "credit": "Palettes issues de Theme.Park (GilbN, GPL-3.0) — remappées sur les variables Firehouse. Valeurs de couleurs = données ; usage perso.",
  "defaut": "firehouse",
  "communs": {
    "--bg": "#0a0e14",
    "--bg2": "#111722",
    "--panel": "#151c28",
    "--line": "#232c3b",
    "--ink": "#e6ecf5",
    "--dim": "#8a97ab",
    "--accent": "#ff7a3c",
    "--accent2": "#3ca6ff",
    "--ok": "#46c98b",
    "--warn": "#e6b23c",
    "--err": "#e05a5a",
    "--encre-sombre": "#1a0e08",
    "--encre-claire": "#ffffff",
    "--on-accent": "var(--encre-sombre)",
    "--on-accent2": "var(--encre-sombre)",
    "--on-ok": "var(--encre-sombre)",
    "--on-err": "var(--encre-sombre)",
    "--on-warn": "var(--encre-sombre)",
    "--ok-texte": "var(--ok)",
    "--warn-texte": "var(--warn)",
    "--err-texte": "var(--err)",
    "--accent-texte": "var(--accent)",
    "--accent2-texte": "var(--accent2)",
    "--border": "var(--line)",
    "--bord": "var(--line)",
    "--bd": "var(--line)",
    "--surface": "var(--panel)",
    "--bg3": "var(--bg2)",
    "--muted": "var(--dim)",
    "--ac": "var(--accent)",
    "--bad": "var(--err)",
    "--fond-media": "#111111",
    "--fond-page": "#ffffff",
    "--encre-voile": "#ffffff",
    "--encre-voile-dim": "#bbbbbb",
    "--encre-voile-note": "#ffd479",
    "--encre-voile-ok": "#8fd19e",
    "--voile-video": "rgba(6, 9, 14, .5)",
    "--voile-leger": "rgba(0, 0, 0, .4)",
    "--voile": "rgba(0, 0, 0, .62)",
    "--voile-fort": "rgba(0, 0, 0, .86)",
    "--voile-opaque": "rgba(0, 0, 0, .94)",
    "--ombre-noire": "rgba(0, 0, 0, .5)",
    "--damier-clair": "#bbbbbb",
    "--damier-fonce": "#888888",
    "--effet-metal": "#9aa4b2",
    "--effet-arcenciel": "#e056fd",
    "--effet-phospho": "#7bed9f",
    "--radius": "12px",
    "--mono": "ui-monospace, \"SF Mono\", Menlo, Consolas, monospace"
  },
  "resolus_ok": true,
  "erreur": "",
  "themes": {
    "firehouse": {
      "base": {
        "--bg": "radial-gradient(1200px 800px at 70% -10%, #14202f 0%, #0a0e14 55%)",
        "--bg2": "#111722",
        "--panel": "#151c28",
        "--line": "#232c3b",
        "--ink": "#e6ecf5",
        "--dim": "#8a97ab",
        "--accent": "#ff7a3c",
        "--accent2": "#3ca6ff",
        "--ok": "#46c98b",
        "--warn": "#e6b23c",
        "--err": "#e05a5a"
      },
      "resolus": {
        "--on-accent": "var(--encre-sombre)",
        "--on-accent2": "var(--encre-sombre)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-sombre)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": "/static/img/firehouse-bg.webm"
    },
    "aquamarine": {
      "base": {
        "--bg": "radial-gradient(ellipse at center, #47918a 0%, #0b3161 100%) center center/cover no-repeat fixed",
        "--bg2": "#265c74",
        "--panel": "rgba(20, 25, 35, 0.86)",
        "--line": "#47918a",
        "--ink": "#ddd",
        "--dim": "#8dcfc9",
        "--accent": "#009688",
        "--accent2": "#0ed2bf",
        "--ok": "#009688",
        "--warn": "#f39c12",
        "--err": "#e74c3c"
      },
      "resolus": {
        "--ok-texte": "rgb(188, 210, 208)",
        "--warn-texte": "rgb(228, 202, 160)",
        "--err-texte": "rgb(223, 199, 197)",
        "--accent-texte": "rgb(188, 210, 208)",
        "--accent2-texte": "rgb(138, 217, 209)",
        "--dim": "rgb(169, 212, 208)",
        "--on-accent": "var(--encre-sombre)",
        "--on-accent2": "var(--encre-sombre)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-sombre)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "blackberry-abyss": {
      "base": {
        "--bg": "linear-gradient(to bottom, rgba(0, 0, 0, 0.45), rgba(0, 0, 0, 0), rgba(0, 0, 0, 0.35)) center center/cover no-repeat fixed, radial-gradient(at bottom center, rgba(0, 0, 0, 0.4) 0%, hsla(211, 18%, 45%, 0.55), hsla(211, 18%, 5%, 0)) center center/cover no-repeat fixed, linear-gradient(to right, hsla(211, 18%, 5%, 1), hsla(211, 18%, 45%, 1), hsla(211, 18%, 5%, 1)) center center/cover no-repeat fixed",
        "--bg2": "hsla(211, 18%, 20%, 0.95)",
        "--panel": "hsla(211, 18%, 15%, 0.95)",
        "--line": "rgba(130, 157, 185, 0.3)",
        "--ink": "#eee",
        "--dim": "#999",
        "--accent": "rgb(130, 157, 185)",
        "--accent2": "rgb(130, 157, 185)",
        "--ok": "#46c98b",
        "--warn": "#f39c12",
        "--err": "#e74c3c"
      },
      "resolus": {
        "--err-texte": "rgb(233, 133, 122)",
        "--accent-texte": "rgb(135, 161, 188)",
        "--accent2-texte": "rgb(135, 161, 188)",
        "--dim": "rgb(157, 157, 157)",
        "--on-accent": "var(--encre-sombre)",
        "--on-accent2": "var(--encre-sombre)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-sombre)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "blackberry-amethyst": {
      "base": {
        "--bg": "radial-gradient(at top center, rgba(0, 0, 0, 0.25), hsla(0, 14%, 18%, 0.55), hsla(0, 18%, 5%, 0.9)) center center/cover no-repeat fixed, linear-gradient(to bottom, #df89de 0%, hsl(276, 100%, 3%) 100%) center center/cover no-repeat fixed",
        "--bg2": "rgba(60, 30, 60, 0.95)",
        "--panel": "rgba(50, 20, 50, 0.95)",
        "--line": "rgba(217, 164, 217, 0.3)",
        "--ink": "#eee",
        "--dim": "#999",
        "--accent": "rgb(199, 118, 197)",
        "--accent2": "rgb(199, 118, 197)",
        "--ok": "#46c98b",
        "--warn": "#f39c12",
        "--err": "#e74c3c"
      },
      "resolus": {
        "--err-texte": "rgb(233, 117, 105)",
        "--accent-texte": "rgb(201, 124, 199)",
        "--accent2-texte": "rgb(201, 124, 199)",
        "--on-accent": "var(--encre-sombre)",
        "--on-accent2": "var(--encre-sombre)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-sombre)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "blackberry-carol": {
      "base": {
        "--bg": "linear-gradient(45deg, #0b5019 0%, #a70606 135%) center center/cover no-repeat fixed",
        "--bg2": "rgba(51, 0, 0, 0.95)",
        "--panel": "rgba(30, 10, 10, 0.95)",
        "--line": "rgba(170, 170, 170, 0.3)",
        "--ink": "#eee",
        "--dim": "#999",
        "--accent": "#a70606",
        "--accent2": "#aaa",
        "--ok": "#46c98b",
        "--warn": "#f39c12",
        "--err": "#e74c3c"
      },
      "resolus": {
        "--accent-texte": "rgb(195, 99, 99)",
        "--on-accent": "var(--encre-claire)",
        "--on-accent2": "var(--encre-sombre)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-sombre)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "blackberry-dreamscape": {
      "base": {
        "--bg": "linear-gradient(to top, #e2c9cc 1%, #e7627d 46%, #b8235a 59%, #801357 71%, #3d1635 84%, #1c1a27 100%) center center/cover no-repeat fixed",
        "--bg2": "rgba(80, 30, 60, 0.95)",
        "--panel": "rgba(61, 22, 53, 0.95)",
        "--line": "rgba(231, 98, 125, 0.3)",
        "--ink": "#eee",
        "--dim": "#999",
        "--accent": "#e7627d",
        "--accent2": "rgb(230, 125, 146)",
        "--ok": "#46c98b",
        "--warn": "#f39c12",
        "--err": "#e74c3c"
      },
      "resolus": {
        "--err-texte": "rgb(233, 133, 122)",
        "--accent-texte": "rgb(233, 133, 153)",
        "--accent2-texte": "rgb(230, 131, 151)",
        "--dim": "rgb(162, 162, 162)",
        "--on-accent": "var(--encre-sombre)",
        "--on-accent2": "var(--encre-sombre)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-sombre)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "blackberry-flamingo": {
      "base": {
        "--bg": "radial-gradient(at bottom center, rgba(0, 0, 0, 0.15), hsla(0, 14%, 18%, 0.65), hsla(0, 18%, 5%, 0.95)) center center/cover no-repeat fixed, linear-gradient(45deg, #ff9a9e 0%, #fad0c4 99%, #fad0c4 100%) center center/cover no-repeat fixed",
        "--bg2": "rgba(60, 30, 40, 0.95)",
        "--panel": "rgba(40, 20, 25, 0.95)",
        "--line": "rgba(250, 208, 196, 0.3)",
        "--ink": "#eee",
        "--dim": "#999",
        "--accent": "#ff9a9e",
        "--accent2": "#fad0c4",
        "--ok": "#46c98b",
        "--warn": "#f39c12",
        "--err": "#e74c3c"
      },
      "resolus": {
        "--err-texte": "rgb(233, 117, 105)",
        "--on-accent": "var(--encre-sombre)",
        "--on-accent2": "var(--encre-sombre)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-sombre)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "blackberry-hearth": {
      "base": {
        "--bg": "radial-gradient(at bottom center, rgba(0, 0, 0, 0.4) 0%, hsla(0, 14%, 18%, 0.55), hsla(0, 18%, 5%, 0)) center center/cover no-repeat fixed, linear-gradient(to bottom, hsl(0, 18%, 5%), hsl(0, 65%, 23%), hsl(0, 100%, 9%)) center center/cover no-repeat fixed",
        "--bg2": "rgba(70, 20, 20, 0.95)",
        "--panel": "rgba(50, 15, 15, 0.95)",
        "--line": "rgba(236, 106, 106, 0.3)",
        "--ink": "#eee",
        "--dim": "#999",
        "--accent": "rgb(236, 106, 106)",
        "--accent2": "#fad0c4",
        "--ok": "#46c98b",
        "--warn": "#f39c12",
        "--err": "#e74c3c"
      },
      "resolus": {
        "--err-texte": "rgb(232, 100, 87)",
        "--on-accent": "var(--encre-sombre)",
        "--on-accent2": "var(--encre-sombre)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-sombre)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "blackberry-martian": {
      "base": {
        "--bg": "linear-gradient(to right, rgba(0, 0, 0, 0.15), rgba(0, 0, 0, 0), rgba(0, 0, 0, 0.45)) center center/cover no-repeat fixed, radial-gradient(at right center, rgba(0, 0, 0, 0.3) 10%, hsla(0, 14%, 18%, 0.6), hsla(0, 18%, 5%, 1) 95%) center center/cover no-repeat fixed, linear-gradient(to right, #43e97b 0%, #043815 100%) center center/cover no-repeat fixed",
        "--bg2": "rgba(20, 50, 30, 0.95)",
        "--panel": "rgba(10, 40, 20, 0.95)",
        "--line": "rgba(67, 233, 123, 0.3)",
        "--ink": "#eee",
        "--dim": "#999",
        "--accent": "#43e97b",
        "--accent2": "#43e97b",
        "--ok": "#46c98b",
        "--warn": "#f39c12",
        "--err": "#e74c3c"
      },
      "resolus": {
        "--err-texte": "rgb(233, 125, 113)",
        "--dim": "rgb(157, 157, 157)",
        "--on-accent": "var(--encre-sombre)",
        "--on-accent2": "var(--encre-sombre)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-sombre)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "blackberry-pumpkin": {
      "base": {
        "--bg": "radial-gradient(at center center, #ff8a00 50%, #37033a 100%) center center/cover no-repeat fixed",
        "--bg2": "rgba(60, 25, 40, 0.95)",
        "--panel": "rgba(40, 15, 30, 0.95)",
        "--line": "rgba(255, 138, 0, 0.3)",
        "--ink": "#eee",
        "--dim": "#999",
        "--accent": "#ff8a00",
        "--accent2": "#ff8a00",
        "--ok": "#46c98b",
        "--warn": "#f39c12",
        "--err": "#e74c3c"
      },
      "resolus": {
        "--err-texte": "rgb(232, 108, 96)",
        "--on-accent": "var(--encre-sombre)",
        "--on-accent2": "var(--encre-sombre)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-sombre)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "blackberry-royal": {
      "base": {
        "--bg": "linear-gradient(to bottom, rgba(255, 255, 255, 0.2) 0%, rgba(0, 0, 0, 0.7) 100%) center center/cover no-repeat fixed, radial-gradient(at top center, rgba(255, 255, 255, 0.3) 0%, rgba(0, 0, 0, 0.40) 120%) #000 center center/cover no-repeat fixed",
        "--bg2": "rgba(50, 40, 35, 0.95)",
        "--panel": "rgba(30, 25, 20, 0.95)",
        "--line": "rgba(185, 170, 159, 0.3)",
        "--ink": "#eee",
        "--dim": "#999",
        "--accent": "rgb(185, 170, 159)",
        "--accent2": "rgb(185, 170, 159)",
        "--ok": "#46c98b",
        "--warn": "#f39c12",
        "--err": "#e74c3c"
      },
      "resolus": {
        "--err-texte": "rgb(233, 133, 122)",
        "--dim": "rgb(157, 157, 157)",
        "--on-accent": "var(--encre-sombre)",
        "--on-accent2": "var(--encre-sombre)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-sombre)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "blackberry-shadow": {
      "base": {
        "--bg": "linear-gradient(135deg, #252b2f, #090c0e) center center/cover no-repeat fixed",
        "--bg2": "rgba(35, 40, 45, 0.95)",
        "--panel": "rgba(25, 30, 35, 0.95)",
        "--line": "rgba(81, 101, 114, 0.3)",
        "--ink": "#eee",
        "--dim": "#999",
        "--accent": "rgb(96, 128, 150)",
        "--accent2": "rgb(96, 128, 150)",
        "--ok": "#46c98b",
        "--warn": "#f39c12",
        "--err": "#e74c3c"
      },
      "resolus": {
        "--err-texte": "rgb(232, 100, 87)",
        "--accent-texte": "rgb(124, 150, 168)",
        "--accent2-texte": "rgb(124, 150, 168)",
        "--on-accent": "var(--encre-sombre)",
        "--on-accent2": "var(--encre-sombre)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-sombre)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "blackberry-solar": {
      "base": {
        "--bg": "radial-gradient(at top left, rgba(0, 0, 0, 0.31), hsla(0, 14%, 18%, 0.9), hsla(0, 18%, 5%, 1)) center center/cover no-repeat fixed, linear-gradient(120deg, #f6d365 0%, #a25a25 100%) center center/cover no-repeat fixed",
        "--bg2": "hsla(0, 18%, 10%, 0.95)",
        "--panel": "rgba(20, 25, 35, 0.86)",
        "--line": "rgba(246, 211, 101, 0.3)",
        "--ink": "#eee",
        "--dim": "#999",
        "--accent": "#f6d365",
        "--accent2": "rgb(246, 211, 101)",
        "--ok": "#6b5",
        "--warn": "#f6d365",
        "--err": "#e74c3c"
      },
      "resolus": {
        "--err-texte": "rgb(233, 125, 113)",
        "--dim": "rgb(157, 157, 157)",
        "--on-accent": "var(--encre-sombre)",
        "--on-accent2": "var(--encre-sombre)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-sombre)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "blackberry-vanta": {
      "base": {
        "--bg": "#000",
        "--bg2": "#2d2d2d",
        "--panel": "#181818",
        "--line": "rgba(170, 170, 170, 0.3)",
        "--ink": "#eee",
        "--dim": "#999",
        "--accent": "#7a7a7a",
        "--accent2": "#7a7a7a",
        "--ok": "#46c98b",
        "--warn": "#f39c12",
        "--err": "#e74c3c"
      },
      "resolus": {
        "--err-texte": "rgb(233, 117, 105)",
        "--accent-texte": "rgb(151, 151, 151)",
        "--accent2-texte": "rgb(151, 151, 151)",
        "--on-accent": "var(--encre-sombre)",
        "--on-accent2": "var(--encre-sombre)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-sombre)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "catppuccin-frappe": {
      "base": {
        "--bg": "#303446",
        "--bg2": "#414559",
        "--panel": "#292c3c",
        "--line": "rgba(140, 170, 238, 0.3)",
        "--ink": "#c6d0f5",
        "--dim": "#a5adce",
        "--accent": "#8caaee",
        "--accent2": "#8caaee",
        "--ok": "#a6d189",
        "--warn": "#ef9f76",
        "--err": "#e78284"
      },
      "resolus": {
        "--warn-texte": "rgb(235, 164, 131)",
        "--err-texte": "rgb(215, 169, 189)",
        "--accent-texte": "rgb(155, 180, 240)",
        "--accent2-texte": "rgb(155, 180, 240)",
        "--dim": "rgb(170, 178, 212)",
        "--on-accent": "var(--encre-sombre)",
        "--on-accent2": "var(--encre-sombre)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-sombre)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "catppuccin-latte": {
      "base": {
        "--bg": "#eff1f5",
        "--bg2": "#ccd0da",
        "--panel": "#e6e9ef",
        "--line": "rgba(76, 79, 105, 0.2)",
        "--ink": "#4c4f69",
        "--dim": "#6c6f85",
        "--accent": "#1e66f5",
        "--accent2": "#1e66f5",
        "--ok": "#40a02b",
        "--warn": "#df8e1d",
        "--err": "#d20f39"
      },
      "resolus": {
        "--ok-texte": "rgb(74, 91, 96)",
        "--warn-texte": "rgb(91, 85, 97)",
        "--err-texte": "rgb(163, 37, 74)",
        "--accent-texte": "rgb(60, 87, 154)",
        "--accent2-texte": "rgb(60, 87, 154)",
        "--dim": "rgb(84, 87, 112)",
        "--on-accent": "var(--encre-claire)",
        "--on-accent2": "var(--encre-claire)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-claire)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "catppuccin-macchiato": {
      "base": {
        "--bg": "#24273a",
        "--bg2": "#363a4f",
        "--panel": "#1e2030",
        "--line": "rgba(138, 173, 244, 0.3)",
        "--ink": "#cad3f5",
        "--dim": "#a5adcb",
        "--accent": "#8aadf4",
        "--accent2": "#8aadf4",
        "--ok": "#a6da95",
        "--warn": "#f5a97f",
        "--err": "#ed8796"
      },
      "resolus": {
        "--on-accent": "var(--encre-sombre)",
        "--on-accent2": "var(--encre-sombre)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-sombre)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "catppuccin-mocha": {
      "base": {
        "--bg": "#1e1e2e",
        "--bg2": "#313244",
        "--panel": "#181825",
        "--line": "#45475a",
        "--ink": "#cdd6f4",
        "--dim": "#a6adc8",
        "--accent": "#89b4fa",
        "--accent2": "#cdd6f4",
        "--ok": "#a6e3a1",
        "--warn": "#fab387",
        "--err": "#f38ba8"
      },
      "resolus": {
        "--on-accent": "var(--encre-sombre)",
        "--on-accent2": "var(--encre-sombre)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-sombre)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "dark": {
      "base": {
        "--bg": "radial-gradient(circle, #3a3a3a, #2d2d2d, #202020, #141414, #000000) center center/cover no-repeat fixed",
        "--bg2": "#2d2d2d",
        "--panel": "rgba(20, 25, 35, 0.86)",
        "--line": "#444",
        "--ink": "#ddd",
        "--dim": "#999",
        "--accent": "#4a90d9",
        "--accent2": "#7a7a7a",
        "--ok": "#6b5",
        "--warn": "#f39c12",
        "--err": "#e74c3c"
      },
      "resolus": {
        "--err-texte": "rgb(228, 120, 108)",
        "--accent-texte": "rgb(89, 152, 217)",
        "--accent2-texte": "rgb(152, 152, 152)",
        "--on-accent": "var(--encre-sombre)",
        "--on-accent2": "var(--encre-sombre)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-sombre)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "dracula": {
      "base": {
        "--bg": "#282a36",
        "--bg2": "#1e2029",
        "--panel": "#1e2029",
        "--line": "#44475a",
        "--ink": "#f8f8f2",
        "--dim": "#6272a4",
        "--accent": "#bd93f9",
        "--accent2": "#ff79c6",
        "--ok": "#50fa7b",
        "--warn": "#ffb86c",
        "--err": "#ff5555"
      },
      "resolus": {
        "--dim": "rgb(121, 134, 176)",
        "--on-accent": "var(--encre-sombre)",
        "--on-accent2": "var(--encre-sombre)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-sombre)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "hotline": {
      "base": {
        "--bg": "linear-gradient(0deg, rgba(247, 101, 184, 1) 0%, rgb(21, 95, 165) 100%) center center/cover no-repeat fixed",
        "--bg2": "#5e61ab",
        "--panel": "rgba(20, 25, 35, 0.86)",
        "--line": "rgba(255, 255, 255, 0.3)",
        "--ink": "#ddd",
        "--dim": "#bbb",
        "--accent": "#f98dc9",
        "--accent2": "rgb(255, 179, 222)",
        "--ok": "#00ff9d",
        "--warn": "#ffb86c",
        "--err": "#ff4c4c"
      },
      "resolus": {
        "--ok-texte": "rgb(128, 255, 206)",
        "--warn-texte": "rgb(255, 227, 196)",
        "--err-texte": "rgb(255, 228, 228)",
        "--accent-texte": "rgb(254, 227, 242)",
        "--accent2-texte": "rgb(255, 225, 242)",
        "--dim": "rgb(235, 235, 235)",
        "--on-accent": "var(--encre-sombre)",
        "--on-accent2": "var(--encre-sombre)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-sombre)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "hotpink": {
      "base": {
        "--bg": "linear-gradient(45deg, #fb3f62 0%, #204c80 37%, #004249 97%) center center/cover no-repeat fixed",
        "--bg2": "#204c80",
        "--panel": "rgba(20, 25, 35, 0.86)",
        "--line": "rgba(251, 63, 98, 0.5)",
        "--ink": "#eee",
        "--dim": "#999",
        "--accent": "#fb3f62",
        "--accent2": "rgb(0, 255, 157)",
        "--ok": "#00ff9d",
        "--warn": "#ffb86c",
        "--err": "#ff3333"
      },
      "resolus": {
        "--err-texte": "rgb(244, 173, 173)",
        "--accent-texte": "rgb(243, 168, 182)",
        "--dim": "rgb(187, 187, 187)",
        "--on-accent": "var(--encre-sombre)",
        "--on-accent2": "var(--encre-sombre)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-sombre)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "ibracorp": {
      "base": {
        "--bg": "#262a2b",
        "--bg2": "#1b1b1b",
        "--panel": "#333",
        "--line": "#444",
        "--ink": "#d16057",
        "--dim": "#999",
        "--accent": "#ef7a70",
        "--accent2": "#ef7a70",
        "--ok": "#ef7a70",
        "--warn": "#f39c12",
        "--err": "#d16057"
      },
      "resolus": {
        "--err-texte": "rgb(221, 136, 129)",
        "--dim": "rgb(158, 158, 158)",
        "--on-accent": "var(--encre-sombre)",
        "--on-accent2": "var(--encre-sombre)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-sombre)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "infinity-mind": {
      "base": {
        "--bg": "radial-gradient(ellipse at center bottom, rgba(255, 242, 0, 0.7) 0%, #0d0400 80%, rgba(0, 0, 0, 1) 100%) center center/cover no-repeat fixed",
        "--bg2": "rgba(51, 49, 0, 0.95)",
        "--panel": "rgba(20, 25, 35, 0.86)",
        "--line": "rgba(228, 216, 0, 0.3)",
        "--ink": "#ddd",
        "--dim": "#999",
        "--accent": "#fff200",
        "--accent2": "#fff200",
        "--ok": "#46c98b",
        "--warn": "#e1d500",
        "--err": "#e74c3c"
      },
      "resolus": {
        "--err-texte": "rgb(227, 141, 132)",
        "--dim": "rgb(163, 163, 163)",
        "--on-accent": "var(--encre-sombre)",
        "--on-accent2": "var(--encre-sombre)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-sombre)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "infinity-power": {
      "base": {
        "--bg": "radial-gradient(ellipse at center bottom, rgba(166, 40, 140, 0.7) 0%, rgba(11, 8, 51, 1) 80%, rgba(0, 0, 0, 1) 100%) center center/cover no-repeat fixed",
        "--bg2": "rgba(35, 0, 57, 0.95)",
        "--panel": "rgba(20, 25, 35, 0.86)",
        "--line": "rgba(166, 40, 140, 0.3)",
        "--ink": "#ddd",
        "--dim": "#999",
        "--accent": "#d816ae",
        "--accent2": "rgb(223, 21, 179)",
        "--ok": "#46c98b",
        "--warn": "#f39c12",
        "--err": "#ff0055"
      },
      "resolus": {
        "--err-texte": "rgb(245, 66, 126)",
        "--accent-texte": "rgb(218, 82, 188)",
        "--accent2-texte": "rgb(222, 81, 192)",
        "--on-accent": "var(--encre-claire)",
        "--on-accent2": "var(--encre-sombre)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-sombre)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "infinity-reality": {
      "base": {
        "--bg": "radial-gradient(ellipse at center bottom, rgba(232, 11, 11, 0.7) 0%, #08000d 80%, rgba(0, 0, 0, 1) 100%) center center/cover no-repeat fixed",
        "--bg2": "rgba(102, 5, 5, 0.95)",
        "--panel": "rgba(20, 25, 35, 0.86)",
        "--line": "rgba(232, 12, 11, 0.3)",
        "--ink": "#ddd",
        "--dim": "#999",
        "--accent": "#e80c0b",
        "--accent2": "rgb(232, 12, 11)",
        "--ok": "#46c98b",
        "--warn": "#f39c12",
        "--err": "#e80c0b"
      },
      "resolus": {
        "--err-texte": "rgb(226, 127, 127)",
        "--accent-texte": "rgb(226, 127, 127)",
        "--accent2-texte": "rgb(226, 127, 127)",
        "--dim": "rgb(156, 156, 156)",
        "--on-accent": "var(--encre-claire)",
        "--on-accent2": "var(--encre-claire)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-claire)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "infinity-soul": {
      "base": {
        "--bg": "radial-gradient(ellipse at center bottom, rgba(255, 153, 0, 0.7) 0%, #3c0015 80%, rgba(0, 0, 0, 1) 100%) center center/cover no-repeat fixed",
        "--bg2": "rgba(140, 64, 2, 0.95)",
        "--panel": "rgba(20, 25, 35, 0.86)",
        "--line": "rgba(255, 153, 0, 0.3)",
        "--ink": "#ddd",
        "--dim": "#999",
        "--accent": "#ff9900",
        "--accent2": "rgb(255, 153, 0)",
        "--ok": "#46c98b",
        "--warn": "#ff9900",
        "--err": "#880030"
      },
      "resolus": {
        "--ok-texte": "rgb(191, 217, 205)",
        "--warn-texte": "rgb(228, 207, 177)",
        "--err-texte": "rgb(217, 210, 212)",
        "--accent-texte": "rgb(228, 207, 177)",
        "--accent2-texte": "rgb(228, 207, 177)",
        "--dim": "rgb(211, 211, 211)",
        "--on-accent": "var(--encre-sombre)",
        "--on-accent2": "var(--encre-sombre)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-claire)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "infinity-space": {
      "base": {
        "--bg": "radial-gradient(ellipse at center bottom, rgba(0, 98, 255, 0.7) 0%, #020013 80%, rgb(0, 0, 0) 100%) center center/cover no-repeat fixed",
        "--bg2": "rgba(0, 57, 148, 0.95)",
        "--panel": "rgba(20, 25, 35, 0.86)",
        "--line": "rgba(0, 98, 255, 0.3)",
        "--ink": "#ddd",
        "--dim": "#999",
        "--accent": "#0062ff",
        "--accent2": "rgb(61, 126, 255)",
        "--ok": "#46c98b",
        "--warn": "#f39c12",
        "--err": "#e74c3c"
      },
      "resolus": {
        "--err-texte": "rgb(226, 156, 149)",
        "--accent-texte": "rgb(144, 178, 233)",
        "--accent2-texte": "rgb(141, 174, 238)",
        "--dim": "rgb(177, 177, 177)",
        "--on-accent": "var(--encre-claire)",
        "--on-accent2": "var(--encre-sombre)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-sombre)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "infinity-time": {
      "base": {
        "--bg": "radial-gradient(ellipse at center bottom, rgba(109, 247, 81, 0.7) 0%, #00130c 80%, rgb(0, 0, 0) 100%) center center/cover no-repeat fixed",
        "--bg2": "rgba(2, 77, 0, 0.95)",
        "--panel": "rgba(20, 25, 35, 0.86)",
        "--line": "rgba(109, 247, 81, 0.3)",
        "--ink": "#ddd",
        "--dim": "#999",
        "--accent": "#6df751",
        "--accent2": "rgb(109, 247, 81)",
        "--ok": "#46c98b",
        "--warn": "#f39c12",
        "--err": "#e74c3c"
      },
      "resolus": {
        "--ok-texte": "rgb(93, 204, 151)",
        "--warn-texte": "rgb(238, 172, 69)",
        "--err-texte": "rgb(224, 178, 173)",
        "--dim": "rgb(184, 184, 184)",
        "--on-accent": "var(--encre-sombre)",
        "--on-accent2": "var(--encre-sombre)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-sombre)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "maroon": {
      "base": {
        "--bg": "radial-gradient(circle farthest-corner at 48.4% 47.5%, rgba(76, 21, 51, 1) 0%, rgba(34, 10, 37, 1) 90%) center center/cover no-repeat fixed",
        "--bg2": "#220a25",
        "--panel": "rgba(20, 25, 35, 0.86)",
        "--line": "rgba(162, 28, 101, 0.5)",
        "--ink": "#dadada",
        "--dim": "#999",
        "--accent": "#7b154d",
        "--accent2": "rgb(162, 28, 101)",
        "--ok": "#6b5",
        "--warn": "#f39c12",
        "--err": "#e74c3c"
      },
      "resolus": {
        "--accent-texte": "rgb(171, 120, 148)",
        "--accent2-texte": "rgb(184, 104, 148)",
        "--on-accent": "var(--encre-claire)",
        "--on-accent2": "var(--encre-claire)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-sombre)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "nord": {
      "base": {
        "--bg": "#2E3440",
        "--bg2": "#333947",
        "--panel": "#3B4252",
        "--line": "#4C566A",
        "--ink": "#D8DEE9",
        "--dim": "#81A1C1",
        "--accent": "#5E81AC",
        "--accent2": "#81A1C1",
        "--ok": "#A3BE8C",
        "--warn": "#D08770",
        "--err": "#BF616A"
      },
      "resolus": {
        "--warn-texte": "rgb(211, 165, 154)",
        "--err-texte": "rgb(205, 166, 176)",
        "--accent-texte": "rgb(155, 176, 203)",
        "--accent2-texte": "rgb(155, 179, 205)",
        "--dim": "rgb(155, 179, 205)",
        "--on-accent": "var(--encre-sombre)",
        "--on-accent2": "var(--encre-sombre)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-sombre)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "onedark": {
      "base": {
        "--bg": "#282c34",
        "--bg2": "#1e222a",
        "--panel": "#1e222a",
        "--line": "#3e4451",
        "--ink": "#abb2bf",
        "--dim": "#565c64",
        "--accent": "#61afef",
        "--accent2": "#61afef",
        "--ok": "#98c379",
        "--warn": "#e5c07b",
        "--err": "#e06c75"
      },
      "resolus": {
        "--dim": "rgb(133, 139, 150)",
        "--on-accent": "var(--encre-sombre)",
        "--on-accent2": "var(--encre-sombre)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-sombre)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "organizr": {
      "base": {
        "--bg": "#1f1f1f",
        "--bg2": "#1b1b1b",
        "--panel": "#333",
        "--line": "#444",
        "--ink": "#96a2b4",
        "--dim": "#999",
        "--accent": "#2cabe3",
        "--accent2": "#2cabe3",
        "--ok": "#2cabe3",
        "--warn": "#f39c12",
        "--err": "#e74c3c"
      },
      "resolus": {
        "--err-texte": "rgb(158, 153, 168)",
        "--dim": "rgb(152, 155, 158)",
        "--on-accent": "var(--encre-sombre)",
        "--on-accent2": "var(--encre-sombre)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-sombre)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "overseerr": {
      "base": {
        "--bg": "linear-gradient(360deg, hsl(221, 39%, 11%) 65%, hsl(215, 28%, 17%) 100%)",
        "--bg2": "#374151",
        "--panel": "#1f2937",
        "--line": "#374151",
        "--ink": "#d1d5db",
        "--dim": "#9ca3af",
        "--accent": "#4f46e5",
        "--accent2": "#6366f1",
        "--ok": "#10b981",
        "--warn": "#f59e0b",
        "--err": "#ef4444"
      },
      "resolus": {
        "--ok-texte": "rgb(64, 192, 152)",
        "--err-texte": "rgb(221, 155, 159)",
        "--accent-texte": "rgb(170, 170, 222)",
        "--accent2-texte": "rgb(165, 169, 228)",
        "--dim": "rgb(167, 173, 184)",
        "--on-accent": "var(--encre-claire)",
        "--on-accent2": "var(--encre-claire)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-sombre)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "pine-shadow": {
      "base": {
        "--bg": "linear-gradient(135deg, #252b2f, #090c0e) center center/cover no-repeat fixed",
        "--bg2": "#1a1d20",
        "--panel": "rgba(20, 25, 35, 0.86)",
        "--line": "#3a3f44",
        "--ink": "#bbb",
        "--dim": "#999",
        "--accent": "#e5a00d",
        "--accent2": "#fff",
        "--ok": "#27c24c",
        "--warn": "#e5a00d",
        "--err": "#e74c3c"
      },
      "resolus": {
        "--err-texte": "rgb(229, 82, 66)",
        "--on-accent": "var(--encre-sombre)",
        "--on-accent2": "var(--encre-sombre)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-sombre)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "plex": {
      "base": {
        "--bg": "radial-gradient(circle farthest-side at 0% 100%, rgb(47, 47, 47) 0%, rgba(47, 47, 47, 0) 100%), radial-gradient(circle farthest-side at 100% 100%, rgb(63, 63, 63) 0%, rgba(63, 63, 63, 0) 100%), radial-gradient(circle farthest-side at 100% 0%, rgb(76, 76, 76) 0%, rgba(76, 76, 76, 0) 100%), radial-gradient(circle farthest-side at 0% 0%, rgb(58, 58, 58) 0%, rgba(58, 58, 58, 0) 100%), black center center/cover no-repeat fixed",
        "--bg2": "#191a1c",
        "--panel": "#282828",
        "--line": "#444",
        "--ink": "#ddd",
        "--dim": "#999",
        "--accent": "#e5a00d",
        "--accent2": "#e5a00d",
        "--ok": "#27c24c",
        "--warn": "#e5a00d",
        "--err": "#e74c3c"
      },
      "resolus": {
        "--err-texte": "rgb(229, 105, 92)",
        "--on-accent": "var(--encre-sombre)",
        "--on-accent2": "var(--encre-sombre)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-sombre)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "rosepine": {
      "base": {
        "--bg": "#1f1d2e",
        "--bg2": "#21202e",
        "--panel": "#26233a",
        "--line": "rgba(235, 111, 146, 0.3)",
        "--ink": "#e0def4",
        "--dim": "#6e6a86",
        "--accent": "#eb6f92",
        "--accent2": "#31748f",
        "--ok": "#31748f",
        "--warn": "#f6c177",
        "--err": "#eb6f92"
      },
      "resolus": {
        "--ok-texte": "rgb(102, 148, 173)",
        "--accent2-texte": "rgb(102, 148, 173)",
        "--dim": "rgb(144, 141, 167)",
        "--on-accent": "var(--encre-sombre)",
        "--on-accent2": "var(--encre-claire)",
        "--on-ok": "var(--encre-claire)",
        "--on-err": "var(--encre-sombre)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "rosepine-dawn": {
      "base": {
        "--bg": "#fffaf3",
        "--bg2": "#f4ede8",
        "--panel": "#f2e9de",
        "--line": "rgba(87, 82, 121, 0.2)",
        "--ink": "#575279",
        "--dim": "#9893a5",
        "--accent": "#b4637a",
        "--accent2": "#286983",
        "--ok": "#286983",
        "--warn": "#ea9d34",
        "--err": "#b4637a"
      },
      "resolus": {
        "--warn-texte": "rgb(116, 97, 107)",
        "--err-texte": "rgb(138, 91, 122)",
        "--accent-texte": "rgb(138, 91, 122)",
        "--dim": "rgb(107, 102, 134)",
        "--on-accent": "var(--encre-sombre)",
        "--on-accent2": "var(--encre-claire)",
        "--on-ok": "var(--encre-claire)",
        "--on-err": "var(--encre-sombre)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "rosepine-moon": {
      "base": {
        "--bg": "#2a273f",
        "--bg2": "#2a283e",
        "--panel": "#393552",
        "--line": "rgba(235, 111, 146, 0.3)",
        "--ink": "#e0def4",
        "--dim": "#6e6a86",
        "--accent": "#eb6f92",
        "--accent2": "#3e8fb0",
        "--ok": "#3e8fb0",
        "--warn": "#f6c177",
        "--err": "#eb6f92"
      },
      "resolus": {
        "--ok-texte": "rgb(119, 171, 200)",
        "--err-texte": "rgb(233, 133, 166)",
        "--accent-texte": "rgb(233, 133, 166)",
        "--accent2-texte": "rgb(119, 171, 200)",
        "--dim": "rgb(167, 164, 189)",
        "--on-accent": "var(--encre-sombre)",
        "--on-accent2": "var(--encre-sombre)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-sombre)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "snowshelf-christmas": {
      "base": {
        "--bg": "linear-gradient(135deg, #1a472a 0%, #0d2818 25%, #1a0a0a 50%, #2d0f0f 75%, #1a472a 100%) center center/cover no-repeat fixed",
        "--bg2": "#0d1810",
        "--panel": "rgba(20, 25, 35, 0.86)",
        "--line": "rgba(255, 215, 0, 0.3)",
        "--ink": "#f0f0f0",
        "--dim": "#98d998",
        "--accent": "#228b22",
        "--accent2": "#ff6b6b",
        "--ok": "#32cd32",
        "--warn": "#ffd700",
        "--err": "#b22222"
      },
      "resolus": {
        "--err-texte": "rgb(200, 106, 106)",
        "--accent-texte": "rgb(65, 154, 65)",
        "--on-accent": "var(--encre-claire)",
        "--on-accent2": "var(--encre-sombre)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-claire)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "snowshelf-halloween": {
      "base": {
        "--bg": "linear-gradient(135deg, #1a0a1a 0%, #0d0d1a 25%, #1a1a0a 50%, #0a0a0a 75%, #1a0a1a 100%) center center/cover no-repeat fixed",
        "--bg2": "#100810",
        "--panel": "rgba(20, 25, 35, 0.86)",
        "--line": "rgba(255, 140, 0, 0.3)",
        "--ink": "#e8e8e8",
        "--dim": "#9370db",
        "--accent": "#ff6600",
        "--accent2": "#9932cc",
        "--ok": "#32cd32",
        "--warn": "#ff6600",
        "--err": "#8b0000"
      },
      "resolus": {
        "--err-texte": "rgb(186, 116, 116)",
        "--accent2-texte": "rgb(173, 96, 211)",
        "--on-accent": "var(--encre-sombre)",
        "--on-accent2": "var(--encre-claire)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-claire)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "snowshelf-santa": {
      "base": {
        "--bg": "linear-gradient(135deg, #8b0000 0%, #660000 25%, #4a0000 50%, #2d0000 75%, #1a0000 100%) center center/cover no-repeat fixed",
        "--bg2": "#2d0000",
        "--panel": "rgba(20, 25, 35, 0.86)",
        "--line": "rgba(255, 255, 255, 0.25)",
        "--ink": "#fff",
        "--dim": "#ffcccc",
        "--accent": "#cc0000",
        "--accent2": "#ffcccc",
        "--ok": "#32cd32",
        "--warn": "#ffd700",
        "--err": "#8b0000"
      },
      "resolus": {
        "--err-texte": "rgb(191, 115, 115)",
        "--accent-texte": "rgb(222, 89, 89)",
        "--on-accent": "var(--encre-claire)",
        "--on-accent2": "var(--encre-sombre)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-claire)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "space-gray": {
      "base": {
        "--bg": "radial-gradient(ellipse at center, rgba(87, 108, 117, 1) 0%, rgba(37, 50, 55, 1) 100%) center center/cover no-repeat fixed",
        "--bg2": "#576c75",
        "--panel": "rgba(20, 25, 35, 0.86)",
        "--line": "#576c75",
        "--ink": "#bbb",
        "--dim": "#999",
        "--accent": "#607D8B",
        "--accent2": "#81a6b7",
        "--ok": "#81a6b7",
        "--warn": "#f39c12",
        "--err": "#e74c3c"
      },
      "resolus": {
        "--ok-texte": "rgb(230, 237, 241)",
        "--warn-texte": "rgb(252, 230, 196)",
        "--err-texte": "rgb(251, 228, 226)",
        "--accent-texte": "rgb(231, 236, 238)",
        "--accent2-texte": "rgb(230, 237, 241)",
        "--dim": "rgb(235, 235, 235)",
        "--on-accent": "var(--encre-claire)",
        "--on-accent2": "var(--encre-sombre)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-sombre)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    },
    "trueblack": {
      "base": {
        "--bg": "#000",
        "--bg2": "#000",
        "--panel": "#000",
        "--line": "#333",
        "--ink": "#ddd",
        "--dim": "#5a5a5a",
        "--accent": "#7a7a7a",
        "--accent2": "#7a7a7a",
        "--ok": "#ddd",
        "--warn": "#ffaa00",
        "--err": "#ff4444"
      },
      "resolus": {
        "--dim": "rgb(123, 123, 123)",
        "--on-accent": "var(--encre-sombre)",
        "--on-accent2": "var(--encre-sombre)",
        "--on-ok": "var(--encre-sombre)",
        "--on-err": "var(--encre-sombre)",
        "--on-warn": "var(--encre-sombre)"
      },
      "video": null
    }
  }
}
```

## `GET /moi` → 200 (relevé RÉEL du 18/10/2026, jeton de Seb lu dans le coffre, jamais affiché)

Clés présentes : `api`, `avatar`, `grade`, `nom`, `ok`, `sauvegarde`, `username`, `via`. Valeurs relevées :
`username: "sebastien"`, `grade: "admin"`. Frogtend (0.68.0) retient `username#grade` comme compte d'un profil et de
son cache : un autre compte, ou un autre grade, fait oublier ce qui avait été reçu.

## Sans jeton valide → 401

```json
{"detail":"connexion requise"}
```

## Contrat 1.6 — les visuels d'un jeu (relevé RÉEL le 15/10/2026, jeu 116 « 3x3 Eyes: Juuma Houkan », SNES)

`/catalogue` porte, pour chaque jeu, `medias_nb` (21), `medias_empreinte` (`"9301a836222a4b31"`) et `images` : le
visuel mis en avant pour chaque type.

```json
"images": {
  "fond":        {"empreinte": "b16a6287…", "largeur": 1920, "hauteur": 1080, "region": "Japan"},
  "logo":        {"empreinte": "1ad40c9c…", "largeur": 4500, "hauteur": 2106, "region": "Japan"},
  "capture":     {"empreinte": "449e182b…", "largeur": 256,  "hauteur": 224,  "region": "Japan"},
  "ecran_titre": {"empreinte": "a4655599…", "largeur": 256,  "hauteur": 224,  "region": "Japan"},
  "jaquette":    {"empreinte": "aec7e68e…", "largeur": 1281, "hauteur": 2311, "region": "Japan"},
  "boite_3d": {…}, "cartouche": {…}, "cartouche_3d": {…}, "dos": {…}, "tranche": {…}, "autre_image": {…}
}
```

`GET /jeu/116/medias` → `{ok, id, medias_empreinte, medias: [...]}`, 21 visuels (types : autre_image ×7, capture ×4,
logo ×2, boite_3d, cartouche, cartouche_3d, dos, ecran_titre, fond, jaquette, tranche). Un élément :

```json
{"id": 509030, "type": "jaquette", "principal": true, "region": "Japan", "source": "launchbox",
 "largeur": 1281, "hauteur": 2311, "taille": 3248009, "empreinte": "aec7e68e…"}
```

`GET /media/116/{type}?largeur=1000` → WebP : `fond` 118 776 octets, `capture` 20 774, `ecran_titre` 10 694.

Relevé RÉEL du 18/10/2026 (Frogtend, essai `essai_medias`, lecture seule) : `/jeu/116/medias` → 21 visuels,
`medias_empreinte` `"9301a836222a4b31"` (la même que dans le catalogue) ; une image PRÉCISE se demande par son `id` :
`/media/116/capture?id=509043&largeur=300` → 20 774 o, `?id=509044` → 21 696 o (deux captures différentes) ;
`?id=1` (inconnu) → 404 ; `/media/116/logo?id=509043` (l'id d'une capture sous un autre type) → 404.

## Contrat 1.9 → 1.13 — relevés RÉELS du 16/10/2026 01 h 10 (Firehouse 2.67.11)

> Envoyés par la session Firehouse « FIREHOUSE 2 », sortis des fonctions qui construisent les réponses (lecture
> seule). Chemins relatifs à `/api/jeux/v1`.

### `GET /bios` → `{"ok": true, "bios": [...]}` — 338 BIOS servis (4 premiers)

```json
{"sha1":"000ac11b702a4c42e40f135df12fa5f2f13e20a1","md5":"85b38e4128bbc300e675f55b278683a8","taille":2048,"noms":[{"nom":"CYRILLIC.FNT","systeme":"Microsoft - MSX"}],"verification":"system_dat"}
{"sha1":"003628c137dae577ff3b04b93ca1787b0c944702","md5":"72da56fccb8fcd77bba16d1b6f479914","taille":4194304,"noms":[{"nom":"pcsx2/bios/ps2-0160j-20020426.bin","systeme":"Sony - PlayStation 2"}],"verification":"system_dat"}
{"sha1":"014881a959e045e00f4db8f52955200865d40280","md5":"6d2cb14fc3e1f65ceb135633d1694122","taille":32768,"noms":[{"nom":"gecard.pce","systeme":"NEC - PC Engine - TurboGrafx 16 - SuperGrafx"},{"nom":"gexpress.pce","systeme":"NEC - PC Engine - TurboGrafx 16 - SuperGrafx"}],"verification":"system_dat"}
{"sha1":"015eb96dafb273d4f4512c467e9b43c305fd1bc4","md5":"d5869034604dbfd2c1d54170e874fd0a","taille":16384,"noms":[{"nom":"fuse/gluck.rom","systeme":"Sinclair - ZX Spectrum"}],"verification":"system_dat"}
```
Un même fichier peut porter plusieurs noms.

### Le champ `bios` du conseil (`GET /emulateurs?plateforme=…`), un exemple par type

- `fichier` (Sega Naomi, retroarch, `flycast_libretro`) :
  `{"fichier":"naomi.zip","type":"fichier","racine":"system_retroarch","chemin":"dc/naomi.zip","disponible":true,"sha1":"c96711c01c0158f161791d6fbe75d88329e8ac0a","url":"/api/jeux/v1/bios/c96711c01c0158f161791d6fbe75d88329e8ac0a?nom=naomi.zip","coffre":false}`
- `fichier` dans le dossier de l'émulateur (Sony Playstation 2, pcsx2, cœur null — 3 BIOS, le 1er est le défaut) :
  `{"fichier":"ps2-0250e-20100415.bin","type":"fichier","racine":"dossier_emulateur","chemin":"bios/ps2-0250e-20100415.bin","disponible":true,"sha1":"b9cb5775af29cd4d1ec5521e8231f8b6636e2e44","url":"/api/jeux/v1/bios/b9cb5775af29cd4d1ec5521e8231f8b6636e2e44?nom=ps2-0250e-20100415.bin","coffre":false}`
  — puis `ps2-0230a-20080220.bin` (sha1 f9229fe1…) et `ps2-0250j-20100415.bin` (4b5ef16b…).
- `installation` (Sony Playstation 3, rpcs3 ; chemin vide) :
  `{"fichier":"PS3UPDAT.PUP","type":"installation","racine":"installation_par_l_emulateur","disponible":true,"sha1":"ae2a4f49ec6c09d124fed20f84231ce27d10c7b7","url":"/api/jeux/v1/bios/ae2a4f49ec6c09d124fed20f84231ce27d10c7b7?nom=PS3UPDAT.PUP","coffre":false}`
- `archive` (Microsoft MSX, retroarch, `bluemsx_libretro`) → à EXTRAIRE dans `system/` (chemin vide = la racine) :
  `{"fichier":"blueMSX.zip","type":"archive","racine":"system_retroarch","disponible":true,"sha1":"bda0dec1a075f06d36427c1c24397d5a1793fba5","url":"/api/jeux/v1/bios/bda0dec1a075f06d36427c1c24397d5a1793fba5?nom=blueMSX.zip","coffre":false}`
- clé au coffre puis firmware (Nintendo Switch, eden) :
  `{"fichier":"prod.keys","type":"fichier","racine":"dossier_emulateur","chemin":"prod.keys","disponible":false,"coffre":true}`
  puis `{"fichier":"firmware-switch.zip","type":"installation","racine":"installation_par_l_emulateur","disponible":true,"sha1":"f85244d668ae8cd20a9b140fe4a53b16d8f93900","url":"/api/jeux/v1/bios/f85244d668ae8cd20a9b140fe4a53b16d8f93900?nom=firmware-switch.zip","coffre":false}`
- `motif` (2 plateformes, aucune servie au 16/10) :
  NEC PC-8801 `{"fichier":"*.rom","type":"motif","racine":"system_retroarch","chemin":"quasi88/","disponible":false,"fichiers":[],"note":"N88.ROM, N88_0.ROM à N88_3.ROM, DISK.ROM… dans system/quasi88/"}` ;
  Microsoft Xbox `{"fichier":"*.bin","type":"motif","racine":"dossier_emulateur","chemin":"*.bin","disponible":false,"fichiers":null,"note":"BIOS flash (Complex 4627)"}`.
  ⚠️ `fichiers: null` est un écart que Firehouse corrige (toujours une liste) : **traiter `null` comme `[]`**.
- Sony Playstation (`mednafen_psx_hw_libretro`) : 3 BIOS de type `fichier`, `scph5500.bin` / `scph5501.bin` /
  `scph5502.bin`, à la racine de `system/`.

### `GET /emulateurs/retroarch/coeurs` → `{"ok": true, "coeurs": [...]}` — 55 cœurs (extrait)

```json
{"coeur":"81_libretro","source":"stable","version":"1.22.2","version_retroarch":"1.22.2","build_le":null,"sha256_zip":"59f6a12ecf9c75cf700c80eab5d395f3da44933bc0b7f18a77d74788edda5d03","sha256_dll":"c96243e3735c853a30d9cf23ad2a1d13506b65661392ca567060590543d0b112","taille":177139,"recupere_le":"2026-10-05T03:38:18","url":"/api/jeux/v1/emulateurs/retroarch/coeurs/81_libretro/fichier"}
{"coeur":"a5200_libretro","source":"stable","version":"1.22.2","version_retroarch":"1.22.2","build_le":null,"sha256_zip":"9dbb11787f151db2230ad14caa4d4029d97c3e6614e0b995c386039b9b711142","sha256_dll":"90f3440bfe4b0b0368dabe66448c53e74daa985c67773d60c2f2df46e1c31db4","taille":135325,"recupere_le":"2026-10-05T03:38:18","url":"/api/jeux/v1/emulateurs/retroarch/coeurs/a5200_libretro/fichier"}
```
applewin / emuscv / hatarib : `source` « nightly », `version` « nightly 2026-10-04 », `version_retroarch` null.

### Fiche Arcade avec CHD — `GET /jeu/12258` (Street Fighter III: New Generation, launchbox_id 12697) ; versions (extrait)

```json
{"nom":"Street Fighter III: New Generation (Europe 970204) [sfiii]","qualite":"Jeu — MAME 0.289","mame":{"nom":"sfiii","version":"0.289","parent":"","complet":true},"fichiers":[{"nom":"sfiii.zip","taille":132444,"dossier":""},{"nom":"cap-sf3-3.chd","taille":35173219,"dossier":"sfiii"}]}
{"nom":"Street Fighter III: New Generation (Asia 970204) [sfiiia]","qualite":"Jeu — MAME 0.289","mame":{"nom":"sfiiia","version":"0.289","parent":"sfiii","complet":true},"fichiers":[{"nom":"sfiiia.zip","taille":132464,"dossier":""},{"nom":"cap-sf3-3.chd","taille":35173219,"dossier":"sfiii"}]}
```
Le clone `sfiiia` partage la CHD de son parent, rangée dans `<rompath>/sfiii/` ; lancer `mame sfiiia -rompath "<rompath>"`.

### `GET /jeu/111/documents` (The Legend of Zelda: Ocarina of Time)

```json
{"ok":true,"id":111,"documents_empreinte":"…","documents":[
 {"id":6142,"type":"livret","langue":"","format":"pdf","taille":8583117,"pages":23,"duree_s":null,"empreinte":"4adbac82181b87dc29e054452203e186a55cc557088e6b844ce90944d56fdd82","source":"launchbox_local"},
 {"id":6482,"type":"musique","langue":"","format":"mp3","taille":6110240,"pages":null,"duree_s":152.6,"empreinte":"5861563a33320b58d944cd74c846900ccc298149b3873c317ffe8c0a7ca1e365","source":"launchbox_local"},
 {"id":6842,"type":"video","langue":"","format":"mp4","taille":5873996,"pages":null,"duree_s":36.6,"empreinte":"f366d1de6944508be98ad1643306bed2bc37f03071c6cb881e8e0ddda9f99762","source":"launchbox_local"},
 {"id":6973,"type":"video_theme","langue":"","format":"mp4","taille":25198576,"pages":null,"duree_s":37.3,"empreinte":"95a21c8634c398916f20f0bb75d8f9b17265e956599b74777fa32f174bba1d93","source":"launchbox_local"}]}
```
Chaque document se lit par `/jeu/111/document/{id}`.

### `GET /emulateurs?plateforme=Sony Playstation 2` — réponse COMPLÈTE réelle (16/10/2026 01 h 35, Firehouse)

```json
{"ok": true, "plateforme": "Sony Playstation 2",
 "conseil": {"plateforme": "Sony Playstation 2", "emulateur": "pcsx2", "coeur": null, "ligne_de_commande": "", "alternatives": [],
  "bios": [
   {"fichier": "ps2-0250e-20100415.bin", "type": "fichier", "racine": "dossier_emulateur", "chemin": "bios/ps2-0250e-20100415.bin", "facultatif": false, "coffre": false, "note": "PAR DÉFAUT (Europe, v2.50) : PCSX2.ini [Filenames] BIOS = ps2-0250e-20100415.bin ; [EmuCore] EnableFastBoot = true", "disponible": true, "sha1": "b9cb5775af29cd4d1ec5521e8231f8b6636e2e44", "taille": 4194304, "url": "/api/jeux/v1/bios/b9cb5775af29cd4d1ec5521e8231f8b6636e2e44?nom=ps2-0250e-20100415.bin"},
   {"fichier": "ps2-0230a-20080220.bin", "type": "fichier", "racine": "dossier_emulateur", "chemin": "bios/ps2-0230a-20080220.bin", "facultatif": true, "coffre": false, "note": "USA (v2.30), facultatif", "disponible": true, "sha1": "f9229fe159d0353b9f0632f3fdc66819c9030458", "taille": 4194304, "url": "/api/jeux/v1/bios/f9229fe159d0353b9f0632f3fdc66819c9030458?nom=ps2-0230a-20080220.bin"},
   {"fichier": "ps2-0250j-20100415.bin", "type": "fichier", "racine": "dossier_emulateur", "chemin": "bios/ps2-0250j-20100415.bin", "facultatif": true, "coffre": false, "note": "Japon (v2.50), facultatif", "disponible": true, "sha1": "4b5ef16b67e3b523d28ed2406106cb80470a06d0", "taille": 4194304, "url": "/api/jeux/v1/bios/4b5ef16b67e3b523d28ed2406106cb80470a06d0?nom=ps2-0250j-20100415.bin"}],
  "version_attendue": null, "note": "", "origine": "amorce", "maj_le": "2026-10-04T17:23:15"},
 "emulateurs": [{"nom": "PCSX2", "site": "https://pcsx2.net/", "recommande": true, "ligne_de_commande": "", "extensions": [], "bios": "", "id": "pcsx2", "site_officiel": "https://pcsx2.net",
   "telechargement": {"type": "github", "depot": "PCSX2/pcsx2", "hote": null, "url": null, "motif_paquet": "pcsx2-*-windows-x64-Qt.7z", "format": "7z"},
   "programme": "pcsx2-qt.exe", "portable": {"type": "fichier", "nom": "portable.txt"}, "actif": false, "statut_emu_france": "mort", "version_emu_france": "(01/04/2024)", "source_info": "emu-france", "verifie_le": "2026-10-04", "forks": []}],
 "autres": [{"id": "ef_hpsx64", "nom": "Hpsx64", "site_officiel": "http://sourceforge.net/projects/hpsx64/", "telechargement": {"type": "page", "depot": null, "hote": null, "url": "http://sourceforge.net/projects/hpsx64/", "motif_paquet": null, "format": null}, "programme": null, "portable": null, "actif": true, "statut_emu_france": "actif", "version_emu_france": "v0500", "source_info": "emu-france", "verifie_le": "2026-10-04", "forks": []},
   {"id": "ef_play_x86_git", "nom": "Play! (x86) GIT", "…": "même forme"}, {"id": "ef_play_x64_git", "nom": "Play! (x64) GIT", "…": "même forme"}]}
```
Règles données par Firehouse avec ce relevé :
- chaque ligne de `emulateurs[]` garde sa chaîne `bios` LaunchBox (texte libre, souvent vide) : **seul
  `conseil.bios[]` fait foi** ;
- ⚠️ ce relevé date d'AVANT la 2.67.12/2.67.13 (PCSX2 `actif: false`). Depuis la 2.67.13 (16/10 02 h 03) : `actif` = source
  non coupée par l'administration ET (emu-france ne la dit pas « morte » OU sa forge a publié depuis moins de 24 mois) ;
  PCSX2 → `actif: true`. Indicatif : pour l'émulateur du conseil, le conseil prime toujours ; un `motif` porte toujours
  une liste `fichiers` (2.67.12). `maj_le` de `/emulateurs/catalogue` suit aussi la veille. Avant : le conseil prime, `/emulateurs/pcsx2/paquet` résout la dernière
  stable GitHub ;
- `conseil.paquet: null` (cœur non servi) : 0 cas au 16/10 ; d'ici la décision de Seb, **afficher « cœur non servi par
  Firehouse » et ne rien télécharger chez libretro**.

### Conseils relevés par Frogtend (essai `essai_conseils`, 16/10/2026, lecture seule)

| Plateforme | `conseil.emulateur` | `coeur` | `ligne_de_commande` | BIOS du conseil | `emulateurs[].id` (recommande) |
|---|---|---|---|---|---|
| Super Nintendo Entertainment System | retroarch | snes9x_libretro | `-L "cores\snes9x_libretro.dll" "%rom%"` | aucun | retroarch (oui), mesen, snes9x, ares, ares |
| Sony Playstation | retroarch | mednafen_psx_hw_libretro | `-L "cores\mednafen_psx_hw_libretro.dll" "%rom%"` | scph5500/5501/5502.bin, `system_retroarch`, obligatoires | retroarch (oui), duckstation, pcsx_reloaded, epsxe |
| MS-DOS | retroarch | dosbox_pure_libretro | `-L "cores\dosbox_pure_libretro.dll" "%rom%"` | aucun | **dosbox_staging seul** (le conseillé n'est PAS dans la liste) |
| Sony Playstation 3 | rpcs3 | null | vide | PS3UPDAT.PUP (`installation`, 206 197 916 o) | rpcs3 (oui) |
| Nintendo Switch | eden | null | vide | prod.keys (`coffre`), firmware-switch.zip (`installation`, 336 375 526 o) | eden (oui), citron_neo, ryubing |
| Sega Naomi | retroarch | flycast_libretro | `-L "cores\flycast_libretro.dll" "%rom%"` | dc/naomi.zip | retroarch (oui) |
| Windows | `conseil: null` | — | — | — | cheatengine |

Les alternatives portent `emulateur: null` quand ce sont des cœurs RetroArch (bsnes, SwanStation) ; chaque cœur
nommé a son `paquet` (url, sha256, taille, version « 1.22.2 », source « stable »).

## Patchs RPCS3 (contrat 1.18) — relevé réel du 19/10/2026 (Firehouse 2.81.2, profil admin, lecture seule)

`GET /api/jeux/v1/emulateurs/rpcs3/patchs` (pareil avec `?v=1.2`) :

```json
{"ok":true,"version_moteur":"1.2","sha256":"c5714842b1f2fcc8cc6f4c69113e3764c55588849f0a8680feceee1aad528122",
 "taille":1197547,"maj_le":"2026-10-19T16:37:00","vu_le":"2026-10-19T16:37:15",
 "fichier":"/api/jeux/v1/emulateurs/rpcs3/patchs/fichier?v=1.2"}
```

- `fichier` est un chemin COMPLET depuis la racine (avec `/api/jeux/v1`).
- `GET …/patchs/fichier?v=1.2` : 1 197 547 octets, sha256 identique à l'état, `ETag` ENTRE GUILLEMETS
  (`"c5714842…"`). Le fichier commence par `Version: 1.2` puis `Anchors:`.
- `?v=9.9` → 404 (le message générique de Frogtend « ne connaît pas ce jeu » est à remplacer pour cette route).
- `?serial=ABC` → 400, motif « numéro de série PS3 attendu (9 lettres ou chiffres, ex. BLES01234) ».

`GET …/patchs?serial=BLES00932` → 5 patchs (début) :

```json
{"ok":true,"version_moteur":"1.2","serial":"BLES00932","patchs":[
 {"hash":"PPU-5446a2645880eefa75f7e374abd6b7818511e2ef","description":"Aspect Ratio","titre":"Demon's Souls",
  "versions_du_jeu":["01.00"],"auteur":"Whatcookie",
  "notes":"Requires \"Stretch To Display Area\" checked in the GPU settings. UI elements will be stretched.",
  "patch_version":"1.0","groupe":""}, …]}
```

- `?serial=BLES00932&version_jeu=01.02` → `"patchs":[]` : le filtre par version se fait CHEZ Firehouse.
- `?serial=BLES01227&version_jeu=01.00` (Asura's Wrath, le jeu de Seb) → 8 patchs (réponse complète copiée dans
  `src-tauri/fixtures/simule/patchs-BLES01227.json`), sous DEUX titres et deux `hash` : « ASURA'S WRATH
  Preview » (`versions_du_jeu: ["01.00"]`, Boot to title screen) et « Asura's Wrath » (`versions_du_jeu: "All"` :
  Developer Menu, Disable Ambient Occlusion, Disable Bloom, Disable Depth of Field, Disable Motion Blur, Unlock FPS…).
  `versions_du_jeu` a bien les deux formes : liste ou `"All"`.

## Codes d'un jeu sans fiche (contrat 1.19, 25a) — relevé réel du 19/10/2026 (lecture seule)

`GET /api/jeux/v1/triche/recherche?titre=Super Mario World&plateforme=Super Nintendo Entertainment System&rom=Super Mario World (USA).sfc`
→ 1 code (copié dans `src-tauri/fixtures/simule/triche-recherche-smw.json`) :

```json
{"cle":"retroarch-7175b4fd6a5aaf30","emulateur":"retroarch","format":"cht","titre":"Super Mario World (USA)",
 "source":"retroarch","correspondance":"nom_fichier","confiance":1.0,"nom_fichier":"Super Mario World (USA).cht",
 "dossier":"cheats/{coeur}","base":"donnees","serial":null,"crc":null,"gameid":null,
 "fichier":"/api/jeux/v1/triche/retroarch-7175b4fd6a5aaf30/fichier?rom=Super%20Mario%20World%20%28USA%29"}
```

- Le nom de ROM avec son extension est accepté (correspondance « nom_fichier ») ; `fichier` porte `?rom=` encodé par
  Firehouse, SANS extension ; à reprendre tel quel.
- `titre=Sonic the Hedgehog&plateforme=Sega Genesis` → 8 codes RetroArch par titre (confiance 0.85), `fichier` sans
  `?rom=` (`fixtures/simule/triche-recherche-sonic.json`). `serial=BLES01227` → 0 code, 8 `patchs_rpcs3`.
- Sans aucun critère → 400 « donne au moins un titre, une ROM, un numéro de série ou un steam_appid ».

## Besoin 52 (17/11) — précisions sur les ENVOIS Switch (contrat 1.42)

> Recopié TEL QUEL depuis docs/frogtend/EXEMPLES-API-JEUX-V1.md de Firehouse (message de la session Firehouse du 17/11),
> sauf le renvoi de la réponse 1 (le relevé Fire Emblem de la route 1 est dans la doc de Firehouse, pas encore ici).

### Réponses RÉELLES (le vrai code d'envoi, joué dans une base d'essai le 17/11 ; fichier de 20 octets, MAJ v131072)
Les routes rendent ces corps tels quels. Une erreur est `{"detail": "…"}` ; le 409 ajoute `recu`. Un morceau de plus de
8 Mo est refusé AVANT d'être lu : **413** `{"detail": "morceau trop gros (8 Mo au plus)"}`. Sans jeton ou sans le droit
de la médiathèque : **401 / 403**.

```
POST nouveau → 200
  {"ok": true, "deja_la": false, "envoi": 1, "recu": 0, "taille": 20, "etat": "en_cours"}
POST même annonce (reprise) → 200
  {"ok": true, "deja_la": false, "envoi": 1, "recu": 0, "taille": 20, "etat": "en_cours"}
PUT intermédiaire (bytes 0-7/20) → 200
  {"ok": true, "envoi": 1, "recu": 8, "taille": 20, "etat": "en_cours"}
HEAD → 200 en-têtes
  {"X-Recu": "8", "X-Etat": "en_cours"}
GET état en_cours → 200
  {"ok": true, "envoi": 1, "etat": "en_cours", "motif": null, "taille": 20, "recu": 8}
PUT déjà reçu (bytes 0-7/20) → HTTP 409
  {"detail": "reprendre à l'octet 8", "recu": 8}
PUT total faux (bytes 8-9/99) → HTTP 400
  {"detail": "le total annoncé (99) n'est pas la taille de l'envoi (20)"}
PUT dernier (bytes 8-19/20) → 200
  {"ok": true, "envoi": 1, "recu": 20, "taille": 20, "etat": "verification"}
GET état verification → 200
  {"ok": true, "envoi": 1, "etat": "verification", "motif": null, "taille": 20, "recu": 20}
GET état range → 200
  {"ok": true, "envoi": 1, "etat": "range", "motif": null, "taille": 20, "recu": 20}
POST du même fichier après rangement → 200 (deja_la)
  {"ok": true, "deja_la": true, "motif": "ce fichier est déjà servi par Firehouse"}
POST MAJ pas plus récente → 200 (deja_la)
  {"ok": true, "deja_la": true, "motif": "Firehouse sert déjà une mise à jour au moins aussi récente (v131072)"}
GET état refuse (ticket personnel) → 200
  {"ok": true, "envoi": 2, "etat": "refuse", "motif": "ticket personnel (lié à une console ou un compte) : jamais servi à la famille", "taille": 6, "recu": 6}
POST du même fichier APRÈS refus → 200 (nouvel envoi)
  {"ok": true, "deja_la": false, "envoi": 3, "recu": 0, "taille": 6, "etat": "en_cours"}
POST tid invalide → HTTP 400
  {"detail": "`tid` attendu : le title id Switch du contenu (16 caractères hexadécimaux, « 0100… »)"}
POST version non entière → HTTP 400
  {"detail": "`version`, `taille` et `media_id` sont des nombres entiers"}
POST jeu inconnu sans media_id → HTTP 404
  {"detail": "jeu de base inconnu de Firehouse : `media_id` (la fiche du jeu) est nécessaire"}
GET envoi d'un autre / inconnu → HTTP 404
  {"detail": "envoi inconnu"}
POST fichier trop gros → HTTP 507
  {"detail": "fichier trop gros : 0 Go au plus"}
POST plafond par personne → HTTP 507
  {"detail": "plafond de 0 Go d'envois en cours atteint pour cette personne"}
```
(les plafonds ont été mis à 0 pour l'essai : en vrai « 32 Go au plus » et « plafond de 100 Go »)

### Réponses aux questions
1. **Exemples** : ci-dessus. La route 1 (`GET /switch/<tid_base>/contenus`) : le relevé réel (Fire Emblem) est dans la
   doc de Firehouse ; pas encore de relevé dans cette copie — à relever au premier essai réel.
2. **`version`** : un **nombre entier**, la version brute du méta-contenu (CNMT), comme dans le nom `[v131072]` (= 2 << 16).
   Un texte (« 1.2.0 ») est refusé (400). **Elle ne sert qu'au pré-contrôle « déjà là »** : pour une MAJ, si Firehouse
   sert déjà une version ≥ celle annoncée → `deja_la` sans rien envoyer. **La décision finale lit la VRAIE version dans le
   CNMT** : si elle diffère du nom, c'est elle qui compte (pas plus récente que la servie → l'envoi finit `deja_la`).
   **DLC** : la version n'est pas comparée (un DLC est « déjà là » s'il est servi, quelle que soit sa version) — mets
   celle du nom, ou **0** si tu ne la connais pas. **MAJ** : ne l'omets pas (0 = « déjà là » dès qu'une MAJ est servie).
3. **DLC .nsp à plusieurs title id** : **refusé** à la vérification (« N méta-contenu(s) dans le fichier (un seul
   attendu) »), après l'envoi complet. **Ne l'envoie pas** : compte les `*.cnmt.nca` / `*.cnmt.ncz` de la table PFS0 en
   local ; plus d'un → ne pas envoyer (dis-le à Seb).
4. **PUT** : **aucun en-tête d'empreinte** — seulement `Content-Range: bytes début-fin/total` (total = la `taille` du
   POST). Le sha256 du fichier ENTIER est donné au POST et vérifié à la fin. Un PUT intermédiaire rend
   `{ok, envoi, recu, taille, etat: "en_cours"}` ; le dernier `etat: "verification"`. Un PUT après la fin rend l'état
   courant (sans rien écrire).
5. **POST après `refuse`** : un **NOUVEL envoi** est créé (l'ancien reste `refuse`) — n'envoie donc PAS de nouveau un
   fichier refusé (même sha256) : le refus se reproduirait. Après **7 jours sans morceau**, l'envoi passe `refuse`,
   motif « abandonné (sans nouvelles) », fichier partiel effacé ; un POST ensuite = nouvel envoi depuis 0.
6. **507** : le `detail` dit lequel — « fichier trop gros : 32 Go au plus » ou « plafond de 100 Go d'envois en cours
   atteint pour cette personne » (en_cours + verification). **Aucune limite du NOMBRE d'envois simultanés**, seulement ce
   total de 100 Go. Réglages `jeux.envois.fichier_go` / `jeux.envois.personne_go` (Seb peut les changer).
7. **Grade mineur** : **non** — les routes d'envoi exigent le droit de la médiathèque (`media.view`), que le grade mineur
   n'a pas → 403.
8. **ETag sur la route 1** : **non**. Elle lit l'index (pas le disque) : l'appeler avant chaque envoi est sans coût.
9. **Ticket PERSONNEL avant d'envoyer** : Firehouse ne peut le savoir qu'en lisant le fichier reçu. **Fais le même
   contrôle en local** : `nstool -k prod.keys -t tik <le .tik extrait de la table PFS0>` → la ligne du chiffrement de la
   clé de titre (« Title Key Format / Type ») : **Generic = commun (accepté)**, tout autre (Personalized) = personnel
   (refusé). Pas de `.tik` du tout = accepté (« absent »). Ticket illisible = refusé.

## Sauvegarde : relevés réels du lot S4 (23/11, contrat 1.50, lecture seule, essai `essai_quota_s4`)

Fixtures (`src-tauri/fixtures/`), copiées telles quelles depuis la réponse de Firehouse :
- `sauvegarde-liste-150-reel.json` : `GET /api/jeux/v1/sauvegarde` (jeton de Seb) — `utilise_octets` = tout le dossier de
  la personne (tous profils et PC, documents et `.part` compris), `quota_octets` à la racine.
- `moi-sauvegarde-150-reel.json` : `GET /api/jeux/v1/moi ▸ sauvegarde`.

Formes SIMULÉES d'après les réponses de Firehouse au besoin 57 (`src-tauri/fixtures/simule/`) :
- `sauvegarde-507-150-simule.json` (1.50 : `{detail}` sans chiffres) ; `sauvegarde-507-151-simule.json` (1.51 :
  `{detail, utilise_octets, quota_octets, manque_octets}`) ;
- `sauvegarde-liste-151-simule.json` : l'espace du profil sous le PC réservé `_profil` (`reserve: true`), à ignorer comme PC.
- Sel (1.51) : `PUT /sauvegarde/{profil}/_profil/document/abris-sel.json` corps `{"sel": "<hex>"}` → 200
  `{ok, nom, octets}` ; absent → 404 `{"detail": "document absent"}` ; nom inconnu → 400.
- `.part` entier : 1.50 → 409 `{recu: total}` (impasse) ; 1.51 → tout morceau finalise si l'empreinte colle (200
  `{ok, recu, total, complet: true}`), sinon `.part` effacé et 409 `{recu: 0}` ; HEAD 1.51 : `X-Recu` = total et
  `X-Complet: 0`, puis `X-Complet: 1` (+ `X-Total`, `X-Sha256`) une fois le fichier en place.

## 🧩 1.62 — exemples RÉELS du plan de pose (04/12/2026, Firehouse 4.41.3)

> Reçus par message de la session Firehouse le 04/12 (partie 1/3), JSON exacts seulement compactés. Sorties réelles de
> Firehouse sur des archives réellement gardées (téléchargées avec l'accord de Seb). Les trois savoirs sont
> `a_confirmer` : Seb les valide à l'écran ; leur forme ne changera pas. Texte du § 4 bis : CONTRAT-API-JEUX-V1.md.
> ⚠ Remarque de forme : `activation` est À PLAT (`{fichier, format, section, cle, extensions}`), pas `format: {…}`.

### Savoir XCOM 2 (`GET /nexus/xcom2/savoir`, a_confirmer)
```json
{"ok":true,"jeu":"xcom2","etat":"a_confirmer","revision":"2026-12-04.1","version_jeu_visee":"War of the Chosen","racines":[{"nom":"mods_wotc","base":"jeu","chemin":"XCom2-WarOfTheChosen/XComGame/Mods"},{"nom":"config_wotc","base":"documents_my_games","chemin":"XCOM2 War of the Chosen/XComGame/Config"}],"bases_connues":["jeu","documents_my_games","appdata_local"],"reconnaissance":[{"si":{"extension":".XComMod"},"alors":{"racine":"mods_wotc","niveau":"dossier"}}],"chargeurs":[],"activation":{"fichier":{"racine":"config_wotc","chemin":"XComModOptions.ini"},"format":"ini_liste","section":"Engine.XComModOptions","cle":"ActiveMods","extensions":[".xcommod"]},"arguments_lancement":[],"ne_jamais_ecraser":[{"racine":"jeu","chemin":"XCom2-WarOfTheChosen/Binaries/Win64/XCom2.exe"}],"sauvegardes":"Les mods de gameplay rendent les sauvegardes dépendantes : les retirer peut empêcher de charger une partie en cours.","a_confirmer":"Ce savoir vise War of the Chosen (la plupart des mods Nexus actuels). Le jeu de base range ses mods dans XComGame/Mods et sa configuration dans My Games/XCOM2 : un seul savoir par domaine Nexus ne couvre pas les deux."}
```

### Plan XCOM 2 — Extra Weapon Upgrade Slots WotC (`GET /nexus/xcom2/mod/78/fichier/2256/plan`, archive .7z gardée)
```json
{"ok":true,"jeu":"xcom2","mod_id":78,"file_id":2256,"etat":"pret","etat_savoir":"a_confirmer","revision_savoir":"2026-12-04.1","revision_plan":"1f02b106","taille_decompressee":99640,"actions":[{"action":"poser_mod","regles":[{"depuis":"Extra_WeaponSlot_WotC/","vers_racine":"mods_wotc","vers":"Extra_WeaponSlot_WotC/"}],"ignorer":[]},{"action":"activer","valeur":"Extra_WeaponSlot_WotC"}],"fomod":null,"fichiers":10,"fichiers_couverts":10}
```

> Parties 2 et 3 (même jour, message de Firehouse), JSON exacts compactés.

### Savoir Skyrim SE (`GET /nexus/skyrimspecialedition/savoir`, base `appdata_local` pour plugins.txt)
```json
{"ok":true,"jeu":"skyrimspecialedition","etat":"a_confirmer","revision":"2026-12-04.1","version_jeu_visee":"1.6","racines":[{"nom":"data","base":"jeu","chemin":"Data"},{"nom":"sse_local","base":"appdata_local","chemin":"Skyrim Special Edition"}],"bases_connues":["jeu","documents_my_games","appdata_local"],"reconnaissance":[{"si":{"dossier":"Data"},"alors":{"racine":"jeu","niveau":"dossier"}},{"si":{"dossier":"meshes"},"alors":{"racine":"data","niveau":"dossier"}},{"si":{"dossier":"textures"},"alors":{"racine":"data","niveau":"dossier"}},{"si":{"dossier":"scripts"},"alors":{"racine":"data","niveau":"dossier"}},{"si":{"dossier":"interface"},"alors":{"racine":"data","niveau":"dossier"}},{"si":{"dossier":"sound"},"alors":{"racine":"data","niveau":"dossier"}},{"si":{"dossier":"seq"},"alors":{"racine":"data","niveau":"dossier"}},{"si":{"dossier":"skse"},"alors":{"racine":"data","niveau":"dossier"}},{"si":{"extension":".esp"},"alors":{"racine":"data","niveau":"fichier"}},{"si":{"extension":".esm"},"alors":{"racine":"data","niveau":"fichier"}},{"si":{"extension":".esl"},"alors":{"racine":"data","niveau":"fichier"}},{"si":{"extension":".bsa"},"alors":{"racine":"data","niveau":"fichier"}}],"chargeurs":[{"nom":"SKSE64","mod_id":null,"note":"Skyrim Script Extender : hors Nexus (skse.silverlock.org), à installer à la main dans le dossier du jeu"}],"activation":{"fichier":{"racine":"sse_local","chemin":"plugins.txt"},"format":"liste_texte","prefixe_actif":"*","encodage":"utf-8","extensions":[".esp",".esm",".esl"]},"arguments_lancement":[],"ne_jamais_ecraser":[{"racine":"jeu","chemin":"SkyrimSE.exe"},{"racine":"data","chemin":"Skyrim.esm"},{"racine":"data","chemin":"Update.esm"},{"racine":"data","chemin":"Dawnguard.esm"},{"racine":"data","chemin":"HearthFires.esm"},{"racine":"data","chemin":"Dragonborn.esm"}],"sauvegardes":"Un mod qui ajoute un .esp entre dans les sauvegardes : le retirer en cours de partie peut faire perdre des objets ou casser des quêtes. Retirer un mod se fait de préférence en début de partie.","a_confirmer":"Encodage de plugins.txt (UTF-8 supposé, les noms de mods étant presque toujours en ASCII). L'ordre de chargement n'est pas géré : les nouveaux plugins sont ajoutés à la fin."}
```

### Plan Skyrim SE — Immersive Citizens, FOMOD sans choix encore (`GET /nexus/skyrimspecialedition/mod/173/fichier/292849/plan`)
```json
{"ok":true,"jeu":"skyrimspecialedition","mod_id":173,"file_id":292849,"etat":"a_choisir","etat_savoir":"a_confirmer","revision_savoir":"2026-12-04.1","revision_plan":"251c53bd","taille_decompressee":7459806,"actions":[],"fomod":{"etapes":[{"titre_fr":"Premier écran · Options d'installation","selection":"plusieurs","choix":[{"id":"c81dad3db","libelle_fr":"Base","description_fr":"Ceci installera « Immersive Citizens - AI Overhaul ».","conseille":false}]},{"titre_fr":"Premier écran · Open Cities Skyrim","selection":"plusieurs","choix":[{"id":"c7e75abe4","libelle_fr":"Correctif pour Open Cities Skyrim.esp","description_fr":"Cocher cette case installera le correctif de compatibilité pour Open Cities Skyrim.","conseille":false}]},{"titre_fr":"Premier écran · Enhanced Lights and FX","selection":"au_plus_une","choix":[{"id":"c974f6391","libelle_fr":"Correctif pour ELFXEnhancer.esp","description_fr":"Cocher cette case installera le correctif de compatibilité pour ELFXEnhancer.esp (un plugin optionnel de Enhanced Lights and FX).","conseille":false},{"id":"ce7394fc6","libelle_fr":"Correctif pour ELFX - Hardcore.esp","description_fr":"Cocher cette case installera le correctif de compatibilité pour ELFX - Hardcore.esp (un plugin optionnel de Enhanced Lights and FX).","conseille":false}]},{"titre_fr":"Premier écran · Enhanced Lighting for ENB","selection":"plusieurs","choix":[{"id":"c8087aa56","libelle_fr":"Correctif pour ELE_SSE.esp","description_fr":"Cocher cette case installera un correctif de compatibilité pour ELE.","conseille":false}]}],"complet":true,"traduction":"faite"},"fichiers":10,"fichiers_couverts":0}
```

### Plan Skyrim SE — avec choix cumulés (`…/plan?choix=c81dad3db,c8087aa56` : Base + correctif ELE)
```json
{"ok":true,"jeu":"skyrimspecialedition","mod_id":173,"file_id":292849,"etat":"pret","etat_savoir":"a_confirmer","revision_savoir":"2026-12-04.1","revision_plan":"46c4574d","taille_decompressee":7459806,"actions":[{"action":"poser_mod","regles":[{"depuis":"Installer SSE - Immersive Citizens - AI Overhaul/10_Main_Full_Version/Immersive Citizens - AI Overhaul.bsa","vers_racine":"data","vers":"Immersive Citizens - AI Overhaul.bsa"},{"depuis":"Installer SSE - Immersive Citizens - AI Overhaul/10_Main_Full_Version/Immersive Citizens - AI Overhaul.esp","vers_racine":"data","vers":"Immersive Citizens - AI Overhaul.esp"},{"depuis":"Installer SSE - Immersive Citizens - AI Overhaul/30_ELE/Immersive Citizens - ELE patch.esp","vers_racine":"data","vers":"Immersive Citizens - ELE patch.esp"}],"ignorer":["Installer SSE - Immersive Citizens - AI Overhaul/40_ELFX_Enhancer/","Installer SSE - Immersive Citizens - AI Overhaul/41_ELFX_Hardcore/","Installer SSE - Immersive Citizens - AI Overhaul/50_Open_Cities_Skyrim/","Installer SSE - Immersive Citizens - AI Overhaul/Fomod/","Installer SSE - Immersive Citizens - AI Overhaul/Immersive Citizens - AI Overhaul.txt"]},{"action":"activer","valeur":"Immersive Citizens - AI Overhaul.esp"},{"action":"activer","valeur":"Immersive Citizens - ELE patch.esp"}],"fomod":{"etapes":[{"titre_fr":"Premier écran · Options d'installation","selection":"plusieurs","choix":[{"id":"c81dad3db","libelle_fr":"Base","description_fr":"Ceci installera « Immersive Citizens - AI Overhaul ».","conseille":false,"choisi":true}]},{"titre_fr":"Premier écran · Open Cities Skyrim","selection":"plusieurs","choix":[{"id":"c7e75abe4","libelle_fr":"Correctif pour Open Cities Skyrim.esp","description_fr":"Cocher cette case installera le correctif de compatibilité pour Open Cities Skyrim.","conseille":false,"choisi":false}]},{"titre_fr":"Premier écran · Enhanced Lights and FX","selection":"au_plus_une","choix":[{"id":"c974f6391","libelle_fr":"Correctif pour ELFXEnhancer.esp","description_fr":"Cocher cette case installera le correctif de compatibilité pour ELFXEnhancer.esp (un plugin optionnel de Enhanced Lights and FX).","conseille":false,"choisi":false},{"id":"ce7394fc6","libelle_fr":"Correctif pour ELFX - Hardcore.esp","description_fr":"Cocher cette case installera le correctif de compatibilité pour ELFX - Hardcore.esp (un plugin optionnel de Enhanced Lights and FX).","conseille":false,"choisi":false}]},{"titre_fr":"Premier écran · Enhanced Lighting for ENB","selection":"plusieurs","choix":[{"id":"c8087aa56","libelle_fr":"Correctif pour ELE_SSE.esp","description_fr":"Cocher cette case installera un correctif de compatibilité pour ELE.","conseille":false,"choisi":true}]}],"complet":true,"traduction":"faite"},"fichiers":10,"fichiers_couverts":10}
```

### Choix invalide (les deux correctifs ELFX, groupe « au plus une ») — HTTP 400
```json
{"ok": false, "code": "choix_invalide", "detail": "une seule option pour « Enhanced Lights and FX »"}
```

### Plan Cyberpunk 2077 — CET 107 (`GET /nexus/cyberpunk2077/mod/107/fichier/168615/plan?version_affichee=2.50`)
```json
{"ok":true,"jeu":"cyberpunk2077","mod_id":107,"file_id":168615,"etat":"pret","etat_savoir":"a_confirmer","revision_savoir":"2026-12-04.3","revision_plan":"8df12a08","taille_decompressee":45148141,"actions":[{"action":"poser_mod","regles":[{"depuis":"bin/","vers_racine":"jeu","vers":"bin/"}],"ignorer":[]}],"fomod":null,"fichiers":19,"fichiers_couverts":19,"compatibilite":{"compatible":true,"certitude":"haute","raison":"le fichier cite la version 2.5 du jeu"},"version_jeu_reconnue":"2.5"}
```

### `GET /nexus/cyberpunk2077/mods?liste=tous&version_affichee=2.50&count=3` — 1ʳᵉ lecture (verdicts en cours)
```json
{"ok":true,"jeu":"cyberpunk2077","liste":"tous","total":24713,"offset":0,"count":3,"version_jeu_reconnue":"2.5","verifications_en_cours":3,"mods":[{"mod_id":107,"nom":"Cyber Engine Tweaks","auteur":"yamashi","version":"1.38.1","maj_le":"2026-10-26T02:28:58+01:00","image":"https://staticdelivery.nexusmods.com/mods/3333/images/thumbnails/107/107-1613641770-185635979.png","endorsements":251003,"telechargements":20752350,"fiche_fr":{"description":"Cadre technique qui permet à d'autres mods de fonctionner et ajoute quelques petites améliorations de confort en jeu (comme une console de commandes). C'est un mod de base dont beaucoup d'autres mods ont besoin.","type":"technique","interet":5,"public":"tous","prerequis":{"nexus":[],"dlc":[],"externes":[]},"ce_que_ca_change":"Rien de visible directement, mais il permet aux autres mods de marcher et ajoute une console de triche accessible en jeu.","certitude":"haute","relecture":"a_confirmer"},"compatibilite":{"compatible":null,"certitude":null,"en_cours":true,"raison":"compatibilité en cours de vérification : relire la page dans une minute"}},{"mod_id":1511,"nom":"redscript","auteur":"jac3km4","version":"0.5.32","maj_le":"2026-10-22T20:29:37+02:00","image":"https://staticdelivery.nexusmods.com/mods/3333/images/thumbnails/1511/1511-1612727913-1059595445.png","endorsements":180143,"telechargements":13640231,"fiche_fr":null,"compatibilite":{"compatible":null,"certitude":null,"en_cours":true,"raison":"compatibilité en cours de vérification : relire la page dans une minute"}},{"mod_id":2380,"nom":"RED4ext","auteur":"WopsS","version":"1.31.1","maj_le":"2026-11-11T08:28:15+01:00","image":"https://staticdelivery.nexusmods.com/mods/3333/images/thumbnails/2380/2380-1618829826-1376548256.png","endorsements":169231,"telechargements":14428975,"fiche_fr":{"description":"C'est un outil de base qui permet à d'autres mods de fonctionner : il étend le moteur du jeu pour que les moddeurs puissent ajouter de nouvelles fonctions. Sans lui, beaucoup d'autres mods ne démarrent pas.","type":"technique","interet":5,"public":"tous","prerequis":{"nexus":[],"dlc":[],"externes":[]},"ce_que_ca_change":"Rien de visible directement : il sert surtout à faire fonctionner d'autres mods qui en dépendent.","certitude":"haute","relecture":"a_confirmer"},"compatibilite":{"compatible":null,"certitude":null,"en_cours":true,"raison":"compatibilité en cours de vérification : relire la page dans une minute"}}]}
```

### La même page relue (verdicts calculés en fond)
Identique à la 1ʳᵉ lecture, sauf `"verifications_en_cours":0` et les trois `compatibilite` (plus de clé `en_cours`),
ici par mod_id :
```json
{"107":{"compatible":true,"certitude":"haute","raison":"le fichier cite la version 2.5 du jeu"},"1511":{"compatible":true,"certitude":"haute","raison":"le fichier cite la version 2.5 du jeu"},"2380":{"compatible":true,"certitude":"haute","raison":"la note de version de l'auteur (v1.31.1) cite la version 2.5 du jeu"}}
```

### `GET /nexus/cyberpunk2077/mod/4198/fiche` — fiche FR (relecture a_confirmer)
```json
{"ok":true,"jeu":"cyberpunk2077","mod_id":4198,"etat":"pret","description":"C'est un outil technique qui sert de « brique de base » à beaucoup d'autres mods : il permet de charger des ressources personnalisées sans modifier les fichiers d'origine du jeu, pour que plusieurs mods puissent coexister sans se disputer. Seul, il ne change rien au jeu ; il est simplement nécessaire au bon fonctionnement de nombreux autres mods.","type":"technique","interet":4,"public":"tous","prerequis":{"nexus":[{"mod_id":2380,"nom":"RED4ext","essentiel":true}],"dlc":[],"externes":[]},"ce_que_ca_change":"Rien de visible directement en jouant : il rend simplement possible l'installation d'autres mods qui, eux, ajoutent du contenu.","certitude":"haute","relecture":"a_confirmer"}
```

### `GET /nexus/cyberpunk2077/mod/40313/fiche` — fiche pas encore écrite
```json
{"ok":true,"etat":"a_ecrire"}
```

### `POST /nexus/demandes` et `GET /nexus/demandes/{id}` — PÉRIMÉ : exemples réels plus bas (« premiers exemples RÉELS des DEMANDES »)
Une vraie demande lance une vraie constitution (IA) : Firehouse ne la lance que sur demande de Seb (essai envisagé sur
RE4 2023 et Kingdom Hearts II Final Mix). Forme du § 0 du contrat seulement : POST → `{ok, etat: "pret", demande_id,
jeu}` ou `{ok, etat: "en_preparation", demande_id, estimation_min}` ; GET → `{ok, etat: en_preparation | pret |
attente_accord | echec, jeu, etape, estimation_min, motif}`. ⚠ Ne pas coder la demande avant l'exemple réel.

> Complément du 04/12 (réponses de Firehouse aux 6 questions de Frogtend), JSON réels compactés.

### 409 `plan_change` réel (nouveau plan à plat dans `plan`, identique à un 200)
```json
{"ok":false,"code":"plan_change","detail":"le plan a changé : le relire, et redemander l'accord si les actions ont changé","plan":{"ok":true,"jeu":"xcom2","mod_id":78,"file_id":2256,"etat":"pret","etat_savoir":"a_confirmer","revision_savoir":"2026-12-04.1","revision_plan":"1f02b106","taille_decompressee":99640,"actions":[{"action":"poser_mod","regles":[{"depuis":"Extra_WeaponSlot_WotC/","vers_racine":"mods_wotc","vers":"Extra_WeaponSlot_WotC/"}],"ignorer":[]},{"action":"activer","valeur":"Extra_WeaponSlot_WotC"}],"fomod":null,"fichiers":10,"fichiers_couverts":10}}
```

### Plan avec `installer_prerequis` — ArchiveXL 4198/184341 (`?version_affichee=2.50`)
RED4ext 2380/176919 (archive gardée aussi) donne un plan pret avec un seul `poser_mod`. `file_id: null` → fichier
principal le plus récent (176919) : obtenir, plan, pose AVANT ArchiveXL.
```json
{"ok":true,"jeu":"cyberpunk2077","mod_id":4198,"file_id":184341,"etat":"pret","etat_savoir":"a_confirmer","revision_savoir":"2026-12-04.3","revision_plan":"7d73287e","taille_decompressee":3587470,"actions":[{"action":"installer_prerequis","cle":"nexus:2380","mod_id":2380,"file_id":null},{"action":"poser_mod","regles":[{"depuis":"r6/","vers_racine":"jeu","vers":"r6/"},{"depuis":"red4ext/","vers_racine":"jeu","vers":"red4ext/"}],"ignorer":[]}],"fomod":null,"fichiers":29,"fichiers_couverts":29,"compatibilite":{"compatible":true,"certitude":"basse","raison":"la page du mod cite la version 2.5 (pas le fichier)"},"version_jeu_reconnue":"2.5"}
```
`argument_lancement` : AUCUN exemple réel (aucun savoir n'en porte) ; forme annoncée `{"action":"argument_lancement","valeur":"-modded"}`.

## 🧩 1.62 — exemples RÉELS de la 4.41.5 (04/12/2026 : vignettes, archive_sha256, exe du savoir)

> Reçus par message de Firehouse (relevés « à l'instant »), JSON exacts compactés. Texte du § 4 ter :
> CONTRAT-API-JEUX-V1.md. Vignette : `?largeur=` 160, 320 (défaut) ou 640, WebP.

### `GET /nexus/cyberpunk2077/mods?liste=recommandes&count=2` (jeton non admin ; 1 seule entrée gardée par Firehouse dans son message)
```json
{"ok":true,"jeu":"cyberpunk2077","liste":"recommandes","total":3,"offset":0,"count":2,"mods":[{"mod_id":107,"nom":"Cyber Engine Tweaks","auteur":"yamashi","version":"1.38.1","maj_le":"2026-10-26T02:28:58+01:00","image":"/api/jeux/v1/nexus/cyberpunk2077/mod/107/image","endorsements":250993,"telechargements":20752350,"fiche_fr":{"description":"Cadre technique qui permet à d'autres mods de fonctionner et ajoute quelques petites améliorations de confort en jeu (comme une console de commandes). C'est un mod de base dont beaucoup d'autres mods ont besoin.","type":"technique","interet":5,"public":"tous","prerequis":{"nexus":[],"dlc":[],"externes":[]},"ce_que_ca_change":"Rien de visible directement, mais il permet aux autres mods de marcher et ajoute une console de triche accessible en jeu.","certitude":"haute","relecture":"a_confirmer"},"liste":"public","essentiel":true,"image_empreinte":"addfb73fd4a47fbbfdc036c0"}]}
```

### `GET /nexus/cyberpunk2077/mod/4198/fiche` (avec image)
```json
{"ok":true,"jeu":"cyberpunk2077","mod_id":4198,"etat":"pret","description":"C'est un outil technique qui sert de « brique de base » à beaucoup d'autres mods : il permet de charger des ressources personnalisées sans modifier les fichiers d'origine du jeu, pour que plusieurs mods puissent coexister sans se disputer. Seul, il ne change rien au jeu ; il est simplement nécessaire au bon fonctionnement de nombreux autres mods.","type":"technique","interet":4,"public":"tous","prerequis":{"nexus":[{"mod_id":2380,"nom":"RED4ext","essentiel":true}],"dlc":[],"externes":[]},"ce_que_ca_change":"Rien de visible directement en jouant : il rend simplement possible l'installation d'autres mods qui, eux, ajoutent du contenu.","certitude":"haute","relecture":"a_confirmer","image":"/api/jeux/v1/nexus/cyberpunk2077/mod/4198/image","image_empreinte":"a0449998e82dea0698c92b8c"}
```

### `GET /nexus/cyberpunk2077/mod/4198/image?largeur=320` — en-têtes
200 ; `Content-Type: image/webp` ; `ETag: "a0449998e82dea0698c92b8c-320"` ; `Cache-Control: private, no-cache` ;
`Content-Length: 6448` ; `X-Content-Type-Options: nosniff`. Même GET avec `If-None-Match: "a0449998e82dea0698c92b8c-320"`
→ 304, même ETag, corps vide. (Relevé en processus chez Firehouse, même fonction et mêmes en-têtes que la route.)

### `GET /nexus/cyberpunk2077/savoir` (avec `exe`, activation `aucun`)
```json
{"ok":true,"jeu":"cyberpunk2077","etat":"a_confirmer","revision":"2026-12-04.4","version_jeu_visee":"2.3","exe":{"racine":"jeu","chemin":"bin/x64/Cyberpunk2077.exe"},"racines":[{"nom":"archive_mod","base":"jeu","chemin":"archive/pc/mod"},{"nom":"r6_scripts","base":"jeu","chemin":"r6/scripts"},{"nom":"r6_tweaks","base":"jeu","chemin":"r6/tweaks"},{"nom":"cet_mods","base":"jeu","chemin":"bin/x64/plugins/cyber_engine_tweaks/mods"},{"nom":"red4ext_plugins","base":"jeu","chemin":"red4ext/plugins"},{"nom":"redmod","base":"jeu","chemin":"mods"}],"bases_connues":["jeu","documents_my_games","appdata_local"],"reconnaissance":[{"si":{"dossier":"archive"},"alors":{"racine":"jeu","niveau":"dossier_parent"}},{"si":{"dossier":"bin"},"alors":{"racine":"jeu","niveau":"dossier_parent"}},{"si":{"dossier":"r6"},"alors":{"racine":"jeu","niveau":"dossier_parent"}},{"si":{"dossier":"red4ext"},"alors":{"racine":"jeu","niveau":"dossier_parent"}},{"si":{"dossier":"engine"},"alors":{"racine":"jeu","niveau":"dossier_parent"}},{"si":{"dossier":"mods"},"alors":{"racine":"jeu","niveau":"dossier_parent"}},{"si":{"extension":".archive"},"alors":{"racine":"archive_mod","niveau":"fichier"}},{"si":{"extension":".xl"},"alors":{"racine":"archive_mod","niveau":"fichier"}},{"si":{"extension":".reds"},"alors":{"racine":"r6_scripts","niveau":"fichier"}},{"si":{"nom":"init.lua"},"alors":{"racine":"cet_mods","niveau":"dossier"}}],"chargeurs":[{"nom":"Cyber Engine Tweaks","mod_id":107,"note":"mods Lua (dossier bin/x64/plugins/cyber_engine_tweaks/mods)"},{"nom":"RED4ext","mod_id":2380,"note":"extensions natives (red4ext/plugins)"},{"nom":"redscript","mod_id":1511,"note":"scripts .reds (r6/scripts)"},{"nom":"ArchiveXL","mod_id":4198,"note":"archives étendues (.xl), demande RED4ext"},{"nom":"TweakXL","mod_id":4197,"note":"réglages .yaml / .tweak (r6/tweaks), demande RED4ext"}],"activation":{"format":"aucun"},"arguments_lancement":[],"ne_jamais_ecraser":[{"racine":"jeu","chemin":"bin/x64/Cyberpunk2077.exe"}],"sauvegardes":"Les mods de contenu (objets, quêtes, véhicules) laissent des traces dans les sauvegardes : les retirer peut faire disparaître des objets ou casser une partie en cours. Les mods visuels et de confort sont sans risque.","a_confirmer":""}
```

### Plan Immersive Citizens avec `archive_sha256` (`…/173/fichier/292849/plan?choix=c81dad3db,c8087aa56`)
`exe` ajouté au savoir Skyrim → revision_savoir 2026-12-04.2 → revision_plan 6db013ae (au lieu de 46c4574d) : cas
réel de 409 plan_change pour qui relirait avec l'ancienne révision ; le plan lui-même n'a pas changé.
```json
{"ok":true,"jeu":"skyrimspecialedition","mod_id":173,"file_id":292849,"etat":"pret","etat_savoir":"a_confirmer","revision_savoir":"2026-12-04.2","revision_plan":"6db013ae","archive_sha256":"e9ad95ec93111da7ede575dc44908ea07b3c80afc9d5fb15068461273337818a","taille_decompressee":7459806,"actions":[{"action":"poser_mod","regles":[{"depuis":"Installer SSE - Immersive Citizens - AI Overhaul/10_Main_Full_Version/Immersive Citizens - AI Overhaul.bsa","vers_racine":"data","vers":"Immersive Citizens - AI Overhaul.bsa"},{"depuis":"Installer SSE - Immersive Citizens - AI Overhaul/10_Main_Full_Version/Immersive Citizens - AI Overhaul.esp","vers_racine":"data","vers":"Immersive Citizens - AI Overhaul.esp"},{"depuis":"Installer SSE - Immersive Citizens - AI Overhaul/30_ELE/Immersive Citizens - ELE patch.esp","vers_racine":"data","vers":"Immersive Citizens - ELE patch.esp"}],"ignorer":["Installer SSE - Immersive Citizens - AI Overhaul/40_ELFX_Enhancer/","Installer SSE - Immersive Citizens - AI Overhaul/41_ELFX_Hardcore/","Installer SSE - Immersive Citizens - AI Overhaul/50_Open_Cities_Skyrim/","Installer SSE - Immersive Citizens - AI Overhaul/Fomod/","Installer SSE - Immersive Citizens - AI Overhaul/Immersive Citizens - AI Overhaul.txt"]},{"action":"activer","valeur":"Immersive Citizens - AI Overhaul.esp"},{"action":"activer","valeur":"Immersive Citizens - ELE patch.esp"}],"fomod":{"etapes":[{"titre_fr":"Premier écran · Options d'installation","selection":"plusieurs","choix":[{"id":"c81dad3db","libelle_fr":"Base","description_fr":"Ceci installera « Immersive Citizens - AI Overhaul ».","conseille":false,"choisi":true}]},{"titre_fr":"Premier écran · Open Cities Skyrim","selection":"plusieurs","choix":[{"id":"c7e75abe4","libelle_fr":"Correctif pour Open Cities Skyrim.esp","description_fr":"Cocher cette case installera le correctif de compatibilité pour Open Cities Skyrim.","conseille":false,"choisi":false}]},{"titre_fr":"Premier écran · Enhanced Lights and FX","selection":"au_plus_une","choix":[{"id":"c974f6391","libelle_fr":"Correctif pour ELFXEnhancer.esp","description_fr":"Cocher cette case installera le correctif de compatibilité pour ELFXEnhancer.esp (un plugin optionnel de Enhanced Lights and FX).","conseille":false,"choisi":false},{"id":"ce7394fc6","libelle_fr":"Correctif pour ELFX - Hardcore.esp","description_fr":"Cocher cette case installera le correctif de compatibilité pour ELFX - Hardcore.esp (un plugin optionnel de Enhanced Lights and FX).","conseille":false,"choisi":false}]},{"titre_fr":"Premier écran · Enhanced Lighting for ENB","selection":"plusieurs","choix":[{"id":"c8087aa56","libelle_fr":"Correctif pour ELE_SSE.esp","description_fr":"Cocher cette case installera un correctif de compatibilité pour ELE.","conseille":false,"choisi":true}]}],"complet":true,"traduction":"faite"},"fichiers":10,"fichiers_couverts":10}
```

### `GET /serveurs` — champs d'image seulement (mot de passe et adresses retirés par Firehouse)
Sans image : `"image":""` et `"image_empreinte":null` (forme vide historique de 1.56). Aucun serveur sans image le 04/12.
```json
[{"cle":"minecraft-hikari","nom":"Hikari no Sekai","jeu":"minecraft","image":"/api/jeux/v1/serveurs/minecraft-hikari/image","image_empreinte":"e7c8145d8f58b8fe3e4b7628","statut":"en_ligne"},{"cle":"palworld","nom":"Hikari no Sekai — Palworld","jeu":"palworld","image":"/api/jeux/v1/serveurs/palworld/image","image_empreinte":"1c244503ffd731cf79211c3f","statut":"en_ligne"}]
```

## 🧩 1.62 — premiers exemples RÉELS des DEMANDES (04/12/2026, Firehouse 4.42.2, § 4 quater)

> Reçus par message de Firehouse : essai réel voulu par Seb (RE4 2023, Kingdom Hearts II Final Mix). JSON exacts.
> Constitution de RE4 en 54 s, en fond : Frogtend voit d'abord `en_preparation` + `estimation_min`.

### `POST /nexus/demandes` — RE4 (2023), clés `{steam_appid: "2050650"}`
```json
{"ok":true,"demande_id":1,"etat":"pret","jeu":"residentevil42023","pose_automatique":true,"pose_motif":null}
```

### `POST /nexus/demandes` — Kingdom Hearts II Final Mix, clés `{launchbox_id: "199527"}` (fiche PC « Kingdom Hearts HD 1.5+2.5 ReMIX »)
```json
{"ok":true,"demande_id":2,"etat":"pret","jeu":"kingdomhearts2finalmix","pose_automatique":false,"pose_motif":"Frogtend ne sait pas encore poser seul les mods de ce jeu (ils passent par un outil comme un gestionnaire de mods ou un patcheur) : la liste des mods et leurs fiches sont là, l'installation se fait à la main pour l'instant."}
```

### `GET /nexus/demandes/{id}` — forme (pas de JSON brut reçu)
`{ok, demande_id, etat, jeu, etape, estimation_min, motif}`, plus `pose_automatique` et `pose_motif` quand `etat = pret`.

### Plan réel RE4 2023 « Skip Intro Movies » (residentevil42023 3169/17791) — décrit par Firehouse, JSON brut non reçu
`installer_prerequis nexus:14` (Fluffy Mod Manager, déclaré par l'auteur) ; `poser_mod` « Skip Intro Movies for
RE4R/natives/ » → `jeu:natives/`, `ignorer [modinfo.ini, screenshot.jpg]`. Le prérequis Fluffy n'est PAS posable
aujourd'hui : son plan est refusé.

> Complément réel du 04/12 ~04:45 (Firehouse), JSON exacts.

### Demande RE2 (2019) — `POST /nexus/demandes {steam_appid: "883710", titre: "Resident Evil 2"}`
```json
{"ok":true,"demande_id":3,"etat":"en_preparation","estimation_min":15}
```
### `GET /nexus/demandes/3` pendant la préparation (`etape` vaut ensuite "domaine", "candidats", "savoir", "fiches")
```json
{"ok":true,"demande_id":3,"etat":"en_preparation","jeu":null,"etape":"en_attente","estimation_min":15,"motif":null}
```
### `GET /nexus/demandes/3` une fois prêt (l'année a choisi residentevil22019, pas la page de 1998)
```json
{"ok":true,"demande_id":3,"etat":"pret","jeu":"residentevil22019","etape":null,"estimation_min":null,"motif":null,"pose_automatique":true,"pose_motif":null}
```
### Échec réel — Resident Evil: Survivor `{launchbox_id: "464506"}` : POST puis GET
```json
{"ok":true,"demande_id":4,"etat":"en_preparation","estimation_min":15}
```
```json
{"ok":true,"demande_id":4,"etat":"echec","jeu":null,"etape":null,"estimation_min":null,"motif":"jeu absent de Nexus (aucun jeu de ce nom)"}
```
`attente_accord` : AUCUN cas réel (budget jamais dépassé) ; forme du § 0 : `etat "attente_accord"`, `motif "en attente
de l'accord de Seb (budget)"`, sans montant.

### Plan réel RE4 2023 « Skip Intro Movies » 3169/17791
```json
{"ok":true,"jeu":"residentevil42023","mod_id":3169,"file_id":17791,"etat":"pret","etat_savoir":"a_confirmer","revision_savoir":"2026-12-04.3","revision_plan":"c0c847b4","archive_sha256":"27bab942507e2e0c799a023929496d810ce228099b5072661d6e4c206a219ae5","taille_decompressee":692155,"actions":[{"action":"installer_prerequis","cle":"nexus:14","mod_id":14,"file_id":null},{"action":"poser_mod","regles":[{"depuis":"Skip Intro Movies for RE4R/natives/","vers_racine":"jeu","vers":"natives/"}],"ignorer":["Skip Intro Movies for RE4R/modinfo.ini","Skip Intro Movies for RE4R/screenshot.jpg"]}],"fomod":null,"fichiers":5,"fichiers_couverts":5}
```
### Plan réel du prérequis Fluffy (mod 14, fichier principal 6737, 22 Mo, PAS gardé chez Firehouse) — `a_obtenir` avec `apercu`
Une fois l'archive obtenue, le plan serait `refuse` (exe, dll, Data/*.pkg non couverts → `non_couverts`). Fluffy est un
OUTIL (contrat 1.63). Règle : un prérequis dont le plan est `refuse` bloque le mod qui le demande (« prérequis Fluffy
Mod Manager : à installer à la main », rien n'est posé).
```json
{"ok":true,"jeu":"residentevil42023","mod_id":14,"file_id":6737,"etat":"a_obtenir","apercu":{"file_id":6737,"motifs":["Data/*.pkg (3)","*.dll (2)","*.exe (2)","*.txt (2)","Data/*.cfg (1)","Data/Version/*.txt (1)","Legalese/*.txt (1)","Legalese/Curl/*.txt (1)","Legalese/OpenSans/*.txt (1)","Legalese/miniz/LICENSE (1)"],"source":"nexus"}}
```

## 🧰 1.63 lot 1 — exemples RÉELS (04/12/2026, Firehouse 4.44.0, `X-Api-Jeux-Version: 1.63`)

> Reçus par message de Firehouse : relevés par le réseau sur Shyrka avec un jeton jeux temporaire révoqué ensuite.
> JSON tels quels. 202 `en_cours` et 409 `archive_changee` sur le fichier d'un outil : formes du code, PAS relevées.

### D1 — `GET /api/jeux/v1/nexus/outils`
200 ; `Content-Type: application/json` ; `ETag: "8f528f2e01b5dced6fac1682c4135fa3b4f83525ef220e13ecfce44909945014"` ;
`Cache-Control: private, no-cache` ; `X-Api-Jeux-Version: 1.63`. Même GET avec ce `If-None-Match` → 304, même ETag,
`X-Api-Jeux-Version: 1.63`, sans corps. (fluffy : `place_disque_octets` 0 et `installation` [] jusqu'au lot 2.)
```json
{"ok":true,"outils":[{"cle":"reframework","nom":"REFramework","role":"Le chargeur des jeux Capcom (RE Engine) : il lit les scripts et les fichiers posés à côté du jeu.","portee":"jeu","version":"nightly-01466 (03/12/2026)","revision":"5c8f3cc7a805","fichier":{"nom_d_origine":"REFramework.zip","taille_octets":13159999,"sha256":"5c8f3cc7a8057f52a4b5501dd464d1fef3a7a47c5abfee9e59b178f3bfa0b641"},"source":{"sorte":"officiel","url_affichee":"https://github.com/praydog/REFramework-nightly/releases"},"mods_nexus":[{"jeu":"residentevil42023","mod_id":12},{"jeu":"residentevil22019","mod_id":1097}],"place_disque_octets":22421504,"duree_estimee_min":{"max":2,"min":1},"dll_proxy":["dinput8.dll"],"avertissements":[{"quand":"installation","sorte":"antivirus","texte":"REFramework pose une DLL (dinput8.dll) dans le dossier du jeu : un antivirus peut la signaler à tort."}],"installation":[{"action":"poser_mod","regles":[{"depuis":"dinput8.dll","vers_racine":"jeu","vers":"dinput8.dll"}],"ignorer":["reframework_revision.txt"]}],"commandes":[]},{"cle":"fluffy","nom":"Fluffy Mod Manager","role":"Le gestionnaire de mods des jeux Capcom pour les mods en archives .pak.","portee":"pc","version":"3.020","revision":"216c0d7b4356","fichier":{"nom_d_origine":"Fluffy Mod Manager-14-3-020-1698963636.zip","taille_octets":22178964,"sha256":"216c0d7b43569de82e3517c3f6e1a447dde7a1724427c960418293490253f43d"},"source":{"sorte":"nexus","jeu":"residentevil42023","mod_id":14,"file_id":6737},"mods_nexus":[{"jeu":"residentevil42023","mod_id":14},{"jeu":"residentevil22019","mod_id":119},{"jeu":"site","mod_id":818}],"place_disque_octets":0,"duree_estimee_min":{"max":2,"min":1},"dll_proxy":[],"avertissements":[],"installation":[],"commandes":[]}]}
```

### D2 — le fichier d'un outil
- `HEAD /api/jeux/v1/nexus/outils/reframework/fichier` → 200 ; `Content-Type: application/octet-stream` ;
  `Content-Length: 13159999` ; `Accept-Ranges: bytes` ;
  `ETag: "5c8f3cc7a8057f52a4b5501dd464d1fef3a7a47c5abfee9e59b178f3bfa0b641"` ;
  `X-Sha256: 5c8f3cc7a8057f52a4b5501dd464d1fef3a7a47c5abfee9e59b178f3bfa0b641` ; `X-Complet: 1` ;
  `Content-Disposition: attachment; filename*=UTF-8''REFramework.zip` ; `Cache-Control: private, no-cache`.
- GET, `Range: bytes=0-99` + `If-Range: "5c8f…b641"` → 206 ; `Content-Range: bytes 0-99/13159999` ;
  `Content-Length: 100` ; même ETag ; corps de 100 octets.
- HEAD ou GET `/api/jeux/v1/nexus/outils/inconnu/fichier` → 404 ; `Content-Type: application/json` ;
  `X-Api-Jeux-Version: 1.63` ; corps du GET :
```json
{"ok":false,"code":"introuvable","detail":"introuvable"}
```

### D3 — `GET /api/jeux/v1/nexus/residentevil42023/mod/3169/fichier/17791/plan` → 200
```json
{"ok":true,"jeu":"residentevil42023","mod_id":3169,"file_id":17791,"etat":"pret","etat_savoir":"verifie","revision_savoir":"2026-12-04.10","revision_plan":"9a5c84bd","archive_sha256":"27bab942507e2e0c799a023929496d810ce228099b5072661d6e4c206a219ae5","taille_decompressee":692155,"actions":[{"action":"installer_outil","cle":"reframework"},{"action":"ini_cle","racine":"jeu","chemin":"re2_fw_config.txt","section":null,"cle":"LooseFileLoader_Enabled","valeur":"true","separateur":"=","encodage":"utf-8","si_absent":"creer"},{"action":"poser_mod","regles":[{"depuis":"Skip Intro Movies for RE4R/natives/","vers_racine":"jeu","vers":"natives/"}],"ignorer":["Skip Intro Movies for RE4R/modinfo.ini","Skip Intro Movies for RE4R/screenshot.jpg"]}],"fomod":null,"fichiers":5,"fichiers_couverts":5,"avertissements":[{"sorte":"dll_deposee","quand":"installation","texte":"Frogtend dépose dinput8.dll (REFramework) dans le dossier du jeu : un antivirus peut la signaler à tort. Elle est retirée avec l'outil."}],"a_la_main":[]}
```

### Savoir RE4 2023 complet (révision 2026-12-04.10, réécrite pour porter `gestionnaire`) — `GET …/residentevil42023/savoir` → 200
```json
{"ok":true,"jeu":"residentevil42023","etat":"verifie","revision":"2026-12-04.10","version_jeu_visee":null,"exe":{"racine":"jeu","chemin":"re4.exe"},"avertissement_pose":"L'activation se fait automatiquement : REFramework est installé et son Loose File Loader activé par Frogtend.","famille":"re_engine","gestionnaire":"frogtend","api_graphique":null,"racines":[{"nom":"reframework_autorun","base":"jeu","chemin":"reframework/autorun"},{"nom":"reframework_plugins","base":"jeu","chemin":"reframework/plugins"}],"bases_connues":["jeu","documents_my_games","appdata_local"],"reconnaissance":[{"si":{"dossier":"natives"},"alors":{"racine":"jeu","niveau":"dossier_parent"}},{"si":{"dossier":"reframework"},"alors":{"racine":"jeu","niveau":"dossier_parent"}},{"si":{"extension":".lua"},"alors":{"racine":"reframework_autorun","niveau":"fichier"}}],"chargeurs":[{"nom":"REFramework","mod_id":12,"note":"scripts .lua dans reframework/autorun"},{"nom":"Fluffy Mod Manager","mod_id":14,"note":"gestionnaire de mods par archives PAK (contrat 1.63)"}],"activation":{"format":"aucun"},"arguments_lancement":[],"ne_jamais_ecraser":[{"racine":"jeu","chemin":"re4.exe"}],"sauvegardes":"","a_confirmer":"Les mods en .pak de patch passent par Fluffy Mod Manager : ils attendent l'action deposer_archive du contrat 1.63 (gestionnaire « fluffy »)."}
```

### D8 — re2_fw_config.txt (syntaxe réelle, lue dans le code)
Une ligne par réglage `cle=valeur` ; pas de section, pas de commentaire, aucun espace retiré ; booléens `true` /
`false` ; REFramework réécrit le fichier ENTIER quand il enregistre ; ligne posée `LooseFileLoader_Enabled=true`.
Sources : kananlib src/Config.cpp et include/utility/Config.hpp (commit 2fa83467) ; REFramework
src/mods/REFrameworkConfig.hpp:7, src/Mod.hpp:439, src/mods/LooseFileLoader.hpp:19,72.

### Retour de pose — `POST /api/jeux/v1/nexus/retours` (réel ; événement volontairement hors liste)
Corps :
```json
{"retours":[{"jeu":"residentevil42023","mod_id":3169,"file_id":17791,"revision_plan":"9a5c84bd","revision_savoir":"2026-12-04.10","version_exe":null,"evenement":"essai_de_forme","code":null,"le":"2026-12-04T07:00:00+01:00"}]}
```
→ 200 (un retour invalide est ignoré et compté ; le lot passe ; un retour valide donnerait `recus: 1`) :
```json
{"ok":true,"recus":0,"ignores":1}
```
Lot > 50 → 400 `corps_invalide` ; 429 `trop_de_retours` au-delà de 30 lots par minute et par compte.

### D2 complété (04/12) — le 206 réel porte aussi X-Complet et X-Sha256
`GET …/nexus/outils/reframework/fichier`, `Range: bytes=0-99`, `If-Range: "5c8f…b641"` → 206 : `ETag: "5c8f3cc7a8057f52a4b5501dd464d1fef3a7a47c5abfee9e59b178f3bfa0b641"` ;
`X-Sha256: 5c8f3cc7a8057f52a4b5501dd464d1fef3a7a47c5abfee9e59b178f3bfa0b641` ; `X-Complet: 1` ; `Content-Range: bytes 0-99/13159999` ;
`Content-Length: 100` ; `Accept-Ranges: bytes` ; `Content-Type: application/octet-stream` ;
`Content-Disposition: attachment; filename*=UTF-8''REFramework.zip` ; `Cache-Control: private, no-cache` ;
`X-Content-Type-Options: nosniff` ; `Last-Modified: Fri, 04 Dec 2026 05:34:07 GMT` ; `X-Api-Jeux-Version: 1.63`.
Idem pour `/nexus/fichier/{cle}/archive` (1.54). `X-Complet: 1` = le fichier GARDÉ est complet chez Firehouse (pas la
complétude de la réponse partielle). La règle stricte de Frogtend (200/206 + X-Complet: 1 + ETag) tient.

## 🧰 1.63 lot 2 — exemples RÉELS (04/12/2026, Firehouse 4.45.0 : deposer_archive, gestionnaire Fluffy)

> Reçus par message de Firehouse, relevés par le réseau. ⚠ VERSION_CALCUL = 3 : tous les `revision_plan` ont changé ;
> le D3 du lot 1 (9a5c84bd) est PÉRIMÉ, remplacé par D3 bis. Décisions : `fluffy_mods` = `{base:"outil",
> outil:"fluffy", chemin:"Games/<nom court>"}`, `vers` = "Mods/" (jamais vide), archive déposée INTACTE ; nom court
> RE4 2023 = "RE4R" (tiré du JOURNAL de Fluffy, À CONFIRMER sur un vrai PC avec « Fluffy voit l'archive déposée ») ;
> installation de Fluffy : `vers_racine "outil"` = le dossier de l'outil EN COURS d'installation ; sous Fluffy, un
> prérequis REFramework reste `installer_outil reframework`, AVANT `installer_outil fluffy` ; FOMOD sous Fluffy : avec
> options → refusé, sans option → déposé tel quel ; changer de gestionnaire avec des mods posés : c'est FROGTEND qui
> refuse ; plan a_obtenir : `avertissements` (attendus) et `a_la_main`.

### D4a — `GET /nexus/outils`, entrée fluffy
```json
{"cle":"fluffy","nom":"Fluffy Mod Manager","role":"Le gestionnaire de mods des jeux Capcom : il pose et retire lui-même les mods qu'on lui confie.","portee":"pc","version":"3.020","revision":"216c0d7b4356","fichier":{"nom_d_origine":"Fluffy Mod Manager-14-3-020-1698963636.zip","taille_octets":22178964,"sha256":"216c0d7b43569de82e3517c3f6e1a447dde7a1724427c960418293490253f43d"},"source":{"sorte":"nexus","jeu":"residentevil42023","mod_id":14,"file_id":6737},"mods_nexus":[{"jeu":"residentevil42023","mod_id":14},{"jeu":"residentevil22019","mod_id":119},{"jeu":"site","mod_id":818}],"place_disque_octets":24832671,"duree_estimee_min":{"max":2,"min":1},"dll_proxy":[],"avertissements":[{"quand":"lancement","sorte":"administrateur","texte":"Fluffy peut demander les droits d'administrateur quand on l'ouvre."},{"quand":"installation","sorte":"verification_steam","texte":"Une vérification des fichiers du jeu par la boutique, ou une mise à jour du jeu, défait les mods posés par Fluffy."}],"installation":[{"action":"poser_mod","regles":[{"depuis":"Data/","vers_racine":"outil","vers":"Data/"},{"depuis":"fmodex64.dll","vers_racine":"outil","vers":"fmodex64.dll"},{"depuis":"Modmanager.exe","vers_racine":"outil","vers":"Modmanager.exe"},{"depuis":"unrar.dll","vers_racine":"outil","vers":"unrar.dll"},{"depuis":"Updater.exe","vers_racine":"outil","vers":"Updater.exe"}],"ignorer":["Legalese/","change-log.txt","readme.txt"]}],"commandes":[]}
```
Avertissements de reframework (texte reformulé) :
```json
[{"quand":"installation","sorte":"antivirus","texte":"REFramework ajoute un fichier au jeu : un antivirus peut le signaler à tort (dinput8.dll)."}]
```

### D4b — savoir RE4 2023 confié à Fluffy (geste d'admin, rendu à Frogtend juste après)
```json
{"ok":true,"jeu":"residentevil42023","etat":"verifie","revision":"2026-12-04.11","version_jeu_visee":null,"exe":{"racine":"jeu","chemin":"re4.exe"},"avertissement_pose":"Les mods de ce jeu passent par Fluffy : Frogtend les y dépose, puis il faut les activer dans Fluffy.","famille":"re_engine","gestionnaire":"fluffy","api_graphique":null,"racines":[{"nom":"reframework_autorun","base":"jeu","chemin":"reframework/autorun"},{"nom":"reframework_plugins","base":"jeu","chemin":"reframework/plugins"},{"nom":"fluffy_mods","base":"outil","outil":"fluffy","chemin":"Games/RE4R"}],"bases_connues":["jeu","documents_my_games","appdata_local"],"reconnaissance":[{"si":{"dossier":"natives"},"alors":{"racine":"jeu","niveau":"dossier_parent"}},{"si":{"dossier":"reframework"},"alors":{"racine":"jeu","niveau":"dossier_parent"}},{"si":{"extension":".lua"},"alors":{"racine":"reframework_autorun","niveau":"fichier"}}],"chargeurs":[{"nom":"REFramework","mod_id":12,"note":"scripts .lua dans reframework/autorun"},{"nom":"Fluffy Mod Manager","mod_id":14,"note":"gestionnaire de mods par archives PAK (contrat 1.63)"}],"activation":{"format":"aucun"},"arguments_lancement":[],"ne_jamais_ecraser":[{"racine":"jeu","chemin":"re4.exe"}],"sauvegardes":"","a_confirmer":"Les mods en .pak de patch passent par Fluffy Mod Manager : ils attendent l'action deposer_archive du contrat 1.63 (gestionnaire « fluffy »)."}
```

### D4c — plan « Skip Intro Movies » sous Fluffy
```json
{"ok":true,"jeu":"residentevil42023","mod_id":3169,"file_id":17791,"etat":"pret","etat_savoir":"verifie","revision_savoir":"2026-12-04.11","revision_plan":"40245d1a","archive_sha256":"27bab942507e2e0c799a023929496d810ce228099b5072661d6e4c206a219ae5","taille_decompressee":692155,"actions":[{"action":"installer_outil","cle":"fluffy"},{"action":"deposer_archive","vers_racine":"fluffy_mods","vers":"Mods/"}],"fomod":null,"fichiers":5,"fichiers_couverts":5,"avertissements":[{"quand":"lancement","sorte":"administrateur","texte":"Fluffy peut demander les droits d'administrateur quand on l'ouvre."},{"quand":"installation","sorte":"verification_steam","texte":"Une vérification des fichiers du jeu par la boutique, ou une mise à jour du jeu, défait les mods posés par Fluffy."},{"sorte":"verification_steam","quand":"installation","texte":"Avant une mise à jour du jeu, désactive tous ses mods dans Fluffy, puis réactive-les après : sinon Fluffy ne sait plus quels fichiers il a changés."}],"a_la_main":[{"geste_court":"Ouvrir Fluffy Mod Manager et activer « Skip Intro Movies for RE4R »"}]}
```

### D3 bis — le même plan, jeu RENDU à Frogtend (remplace le D3 du lot 1)
```json
{"ok":true,"jeu":"residentevil42023","mod_id":3169,"file_id":17791,"etat":"pret","etat_savoir":"verifie","revision_savoir":"2026-12-04.12","revision_plan":"ef0ca136","archive_sha256":"27bab942507e2e0c799a023929496d810ce228099b5072661d6e4c206a219ae5","taille_decompressee":692155,"actions":[{"action":"installer_outil","cle":"reframework"},{"action":"ini_cle","racine":"jeu","chemin":"re2_fw_config.txt","section":null,"cle":"LooseFileLoader_Enabled","valeur":"true","separateur":"=","encodage":"utf-8","si_absent":"creer"},{"action":"poser_mod","regles":[{"depuis":"Skip Intro Movies for RE4R/natives/","vers_racine":"jeu","vers":"natives/"}],"ignorer":["Skip Intro Movies for RE4R/modinfo.ini","Skip Intro Movies for RE4R/screenshot.jpg"]}],"fomod":null,"fichiers":5,"fichiers_couverts":5,"avertissements":[{"sorte":"dll_deposee","quand":"installation","texte":"REFramework ajoute un fichier au jeu : un antivirus peut le signaler à tort. Il est retiré avec l'outil."}],"a_la_main":[]}
```
Savoir après ce retour (extrait servi par Firehouse) :
```json
{"etat":"verifie","revision":"2026-12-04.12","avertissement_pose":"Frogtend installe et règle lui-même l'outil dont ces mods ont besoin.","gestionnaire":"frogtend"}
```

### Plan a_obtenir avec avertissements ATTENDUS (mod 5138 / 19410, archive pas gardée) — `apercu` ÉLIDÉ par Firehouse dans son message (15 lignes de motifs natives/stm/…), donc PAS recopiable tel quel
`{"ok":true,"jeu":"residentevil42023","mod_id":5138,"file_id":19410,"etat":"a_obtenir","apercu":{…},"avertissements":[{"sorte":"dll_deposee","quand":"installation","texte":"REFramework ajoute un fichier au jeu : un antivirus peut le signaler à tort. Il est retiré avec l'outil."}],"a_la_main":[]}`

### Retour réel : `POST /nexus/retours` avec un `pose_ok`, `"outil": null` → 200 (compteur d'essai remis à zéro ensuite)
```json
{"ok":true,"recus":1,"ignores":0}
```

### Plan a_obtenir 5138/19410 — JSON COMPLET (envoyé ensuite par Firehouse)
```json
{"ok":true,"jeu":"residentevil42023","mod_id":5138,"file_id":19410,"etat":"a_obtenir","apercu":{"file_id":19410,"motifs":["natives/stm/_chainsaw/character/ch/cha3/cha300/10/*.143221013 (7)","natives/stm/_chainsaw/character/ch/cha3/cha300/12/*.143221013 (6)","*.ini (1)","*.png (1)","natives/stm/_anotherorder/appsystem/ui/figure/figure20_010/*.17 (1)","natives/stm/_chainsaw/appsystem/character/ch2a3z0/costume/*.17 (1)","natives/stm/_chainsaw/appsystem/ui/figure/Figure00_070/*.17 (1)","natives/stm/_chainsaw/character/ch/cha3/cha300/10/*.221108797 (1)","natives/stm/_chainsaw/character/ch/cha3/cha300/11/*.221108797 (1)","natives/stm/_chainsaw/character/ch/cha3/cha300/11/*.32 (1)","natives/stm/_chainsaw/character/ch/cha3/cha300/20/*.221108797 (1)","natives/stm/_chainsaw/environment/sm/sm6x/sm61/sm61_516/*.221108797 (1)","natives/stm/_mercenaries/character/ch/chi1/chi100/10/*.221108797 (1)","natives/stm/_mercenaries/character/ch/chi1/chi100/10/*.32 (1)","natives/stm/_mercenaries/character/ch/chi1/chi100/20/*.221108797 (1)"],"source":"nexus"},"avertissements":[{"sorte":"dll_deposee","quand":"installation","texte":"REFramework ajoute un fichier au jeu : un antivirus peut le signaler à tort. Il est retiré avec l'outil."}],"a_la_main":[]}
```

### Règles Fluffy convenues (04/12 ; sources : readme.txt et change-log.txt de Fluffy 3.020)
- Retrait d'une archive déposée : seulement après un OUI explicite à « As-tu désactivé « X » dans Fluffy ? », le geste
  montré avant ; jamais de retrait automatique. `installed.ini` (Games/<jeu>/installed.ini ou Games/<jeu>/Mods/,
  format NON documenté [NV]) : au plus un INDICE (« Fluffy semble encore l'avoir activé »), jamais une preuve, JAMAIS
  modifié par Frogtend.
- `Data/` = `data/` (casse indifférente) : fichiers livrés (Data.pkg, MiniGames.pkg, Wallpapers.pkg, default.cfg,
  Version/modmanager.txt) ET état de l'utilisateur écrit par Fluffy (config.cfg, GameInfo.bin). L'installation n'écrit
  dans Data/ QUE les fichiers de ses règles ; une mise à jour remplace seulement ceux-là ; rien n'est supprimé ;
  config.cfg, GameInfo.bin et tout fichier absent des règles ne sont jamais touchés ; Games/ jamais (installed.ini,
  archives déposées, sauvegardes de Fluffy). Inscrit par Firehouse à l'amendement 1, § B (installer_outil).
- Dossier des outils de portée « pc » : un réglage de Frogtend.

## 🎨 1.63 lot 3 — D5 RÉEL ReShade (04/12/2026, Firehouse 4.47.0)

> Reçus par message de Firehouse (relevés par le réseau à 17:15 ; savoir relu à 17:25). JSON tels que servis.
> ⚠ `reshade_shaders.version` vaut **null** : Frogtend 0.245/0.246 le lisait comme une chaîne (défaut corrigé en
> 0.246.1 ; Firehouse prié de servir "" en attendant).

### D5a — `GET /nexus/outils` → 200, entrées reshade et reshade_shaders
```json
[{"cle": "reshade", "nom": "ReShade", "role": "Il ajoute au jeu des filtres d'image (couleurs, netteté, lumière) réglés par un preset.", "portee": "jeu", "version": "6.8.0", "revision": "15032930ca53", "fichier": {"nom_d_origine": "ReShade_6.8.0.zip", "taille_octets": 3914528, "sha256": "15032930ca53ac9989b1975c3b79ddfd9f0baaa78408ca4ca318ca2170ac09fc"}, "source": {"sorte": "officiel", "url_affichee": "https://reshade.me/"}, "mods_nexus": [], "place_disque_octets": 9169976, "duree_estimee_min": {"max": 1, "min": 1}, "dll_proxy": ["d3d9.dll", "d3d10.dll", "d3d11.dll", "d3d12.dll", "dxgi.dll", "opengl32.dll"], "avertissements": [{"quand": "installation", "sorte": "antivirus", "texte": "ReShade ajoute un fichier au jeu : un antivirus peut le signaler à tort (dxgi.dll, d3d9.dll…)."}, {"quand": "lancement", "sorte": "anti_triche", "texte": "Dans un jeu en ligne, l'anti-triche peut refuser ReShade : à réserver aux jeux en solo."}], "installation": [{"action": "installation_selon", "parametre": "api", "installations": {"d3d9": [{"action": "poser_mod", "regles": [{"depuis": "ReShade64.dll", "vers_racine": "jeu", "vers": "d3d9.dll"}], "ignorer": ["ReShade32.dll", "ReShade32.json", "ReShade32_XR.json", "ReShade64.json", "ReShade64_XR.json"]}, {"action": "ini_cle", "chemin": "ReShade.ini", "cle": "EffectSearchPaths", "encodage": "utf-8-bom", "racine": "jeu", "section": "GENERAL", "separateur": "=", "si_absent": "creer", "valeur": ".\\reshade-shaders\\Shaders\\**"}, {"action": "ini_cle", "chemin": "ReShade.ini", "cle": "TextureSearchPaths", "encodage": "utf-8-bom", "racine": "jeu", "section": "GENERAL", "separateur": "=", "si_absent": "creer", "valeur": ".\\reshade-shaders\\Textures\\**"}], "dxgi": [{"action": "poser_mod", "regles": [{"depuis": "ReShade64.dll", "vers_racine": "jeu", "vers": "dxgi.dll"}], "ignorer": ["ReShade32.dll", "ReShade32.json", "ReShade32_XR.json", "ReShade64.json", "ReShade64_XR.json"]}, {"action": "ini_cle", "chemin": "ReShade.ini", "cle": "EffectSearchPaths", "encodage": "utf-8-bom", "racine": "jeu", "section": "GENERAL", "separateur": "=", "si_absent": "creer", "valeur": ".\\reshade-shaders\\Shaders\\**"}, {"action": "ini_cle", "chemin": "ReShade.ini", "cle": "TextureSearchPaths", "encodage": "utf-8-bom", "racine": "jeu", "section": "GENERAL", "separateur": "=", "si_absent": "creer", "valeur": ".\\reshade-shaders\\Textures\\**"}], "opengl": [{"action": "poser_mod", "regles": [{"depuis": "ReShade64.dll", "vers_racine": "jeu", "vers": "opengl32.dll"}], "ignorer": ["ReShade32.dll", "ReShade32.json", "ReShade32_XR.json", "ReShade64.json", "ReShade64_XR.json"]}, {"action": "ini_cle", "chemin": "ReShade.ini", "cle": "EffectSearchPaths", "encodage": "utf-8-bom", "racine": "jeu", "section": "GENERAL", "separateur": "=", "si_absent": "creer", "valeur": ".\\reshade-shaders\\Shaders\\**"}, {"action": "ini_cle", "chemin": "ReShade.ini", "cle": "TextureSearchPaths", "encodage": "utf-8-bom", "racine": "jeu", "section": "GENERAL", "separateur": "=", "si_absent": "creer", "valeur": ".\\reshade-shaders\\Textures\\**"}]}}], "commandes": []}, {"cle": "reshade_shaders", "nom": "Effets standards de ReShade", "role": "Les effets de base dont les presets ReShade ont besoin.", "portee": "jeu", "version": null, "revision": "0726711922a9", "fichier": {"nom_d_origine": "slim.zip", "taille_octets": 56723, "sha256": "0726711922a9a22267721618b47e18229929a74aa1039762ed5fd43e43193939"}, "source": {"sorte": "officiel", "url_affichee": "https://github.com/crosire/reshade-shaders/tree/slim"}, "mods_nexus": [], "place_disque_octets": 133300, "duree_estimee_min": {"max": 1, "min": 1}, "dll_proxy": [], "avertissements": [], "installation": [{"action": "poser_mod", "regles": [{"depuis": "reshade-shaders-slim/Shaders/", "vers_racine": "jeu", "vers": "reshade-shaders/Shaders/"}, {"depuis": "reshade-shaders-slim/Textures/", "vers_racine": "jeu", "vers": "reshade-shaders/Textures/"}], "ignorer": ["reshade-shaders-slim/README.md", "reshade-shaders-slim/REFERENCE.md"]}], "commandes": []}]
```

### D5b — `HEAD /nexus/outils/reshade/fichier` → 200
`content-length: 3914528` ; `x-sha256: 15032930ca53ac9989b1975c3b79ddfd9f0baaa78408ca4ca318ca2170ac09fc` ;
`content-disposition: attachment; filename*=UTF-8''ReShade_6.8.0.zip`.

### D5c — `GET /nexus/skyrimspecialedition/savoir` → 200 (complet, révision 2026-12-04.5)
```json
{"ok": true, "jeu": "skyrimspecialedition", "etat": "verifie", "revision": "2026-12-04.5", "version_jeu_visee": "1.6", "exe": {"racine": "jeu", "chemin": "SkyrimSE.exe"}, "avertissement_pose": null, "famille": "bethesda", "racines": [{"nom": "data", "base": "jeu", "chemin": "Data"}, {"nom": "appdata_jeu", "base": "appdata_local", "chemin": "Skyrim Special Edition"}], "bases_connues": ["jeu", "documents_my_games", "appdata_local"], "reconnaissance": [{"si": {"dossier": "Data"}, "alors": {"racine": "jeu", "niveau": "dossier"}}, {"si": {"dossier": "meshes"}, "alors": {"racine": "data", "niveau": "dossier"}}, {"si": {"dossier": "textures"}, "alors": {"racine": "data", "niveau": "dossier"}}, {"si": {"dossier": "scripts"}, "alors": {"racine": "data", "niveau": "dossier"}}, {"si": {"dossier": "interface"}, "alors": {"racine": "data", "niveau": "dossier"}}, {"si": {"dossier": "sound"}, "alors": {"racine": "data", "niveau": "dossier"}}, {"si": {"dossier": "seq"}, "alors": {"racine": "data", "niveau": "dossier"}}, {"si": {"dossier": "skse"}, "alors": {"racine": "data", "niveau": "dossier"}}, {"si": {"dossier": "bashtags"}, "alors": {"racine": "data", "niveau": "dossier"}}, {"si": {"dossier": "video"}, "alors": {"racine": "data", "niveau": "dossier"}}, {"si": {"dossier": "music"}, "alors": {"racine": "data", "niveau": "dossier"}}, {"si": {"dossier": "strings"}, "alors": {"racine": "data", "niveau": "dossier"}}, {"si": {"dossier": "materials"}, "alors": {"racine": "data", "niveau": "dossier"}}, {"si": {"dossier": "grass"}, "alors": {"racine": "data", "niveau": "dossier"}}, {"si": {"dossier": "lodsettings"}, "alors": {"racine": "data", "niveau": "dossier"}}, {"si": {"extension": ".esp"}, "alors": {"racine": "data", "niveau": "fichier"}}, {"si": {"extension": ".esm"}, "alors": {"racine": "data", "niveau": "fichier"}}, {"si": {"extension": ".esl"}, "alors": {"racine": "data", "niveau": "fichier"}}, {"si": {"extension": ".bsa"}, "alors": {"racine": "data", "niveau": "fichier"}}, {"si": {"extension": ".ba2"}, "alors": {"racine": "data", "niveau": "fichier"}}, {"si": {"extension": ".ini"}, "alors": {"racine": "data", "niveau": "fichier"}}, {"si": {"extension": ".modgroups"}, "alors": {"racine": "data", "niveau": "fichier"}}], "chargeurs": [{"nom": "SKSE64", "mod_id": null, "note": "Skyrim Script Extender : hors Nexus (skse.silverlock.org), à installer à la main dans le dossier du jeu"}], "activation": {"fichier": {"racine": "appdata_jeu", "chemin": "plugins.txt"}, "format": "liste_texte", "prefixe_actif": "*", "encodage": "utf-8", "extensions": [".esp", ".esm", ".esl"]}, "arguments_lancement": [], "ne_jamais_ecraser": [{"racine": "jeu", "chemin": "SkyrimSE.exe"}, {"racine": "data", "chemin": "Skyrim.esm"}, {"racine": "data", "chemin": "Update.esm"}, {"racine": "data", "chemin": "Dawnguard.esm"}, {"racine": "data", "chemin": "HearthFires.esm"}, {"racine": "data", "chemin": "Dragonborn.esm"}], "sauvegardes": "Un mod qui ajoute un .esp entre dans les sauvegardes : le retirer en cours de partie peut faire perdre des objets ou casser des quêtes. Retirer un mod se fait de préférence en début de partie.", "a_confirmer": "Encodage de plugins.txt (UTF-8 supposé, les noms de mods étant presque toujours en ASCII). L'ordre de chargement n'est pas géré : les nouveaux plugins sont ajoutés à la fin.", "api_graphique": "dxgi", "gestionnaire": "frogtend"}
```

### D5d — preset REFUSÉ (effets absents) : `GET …/skyrimspecialedition/mod/102004/fichier/447467/plan` → 200
```json
{"ok": true, "jeu": "skyrimspecialedition", "mod_id": 102004, "file_id": 447467, "etat": "refuse", "etat_savoir": "verifie", "revision_savoir": "2026-12-04.5", "revision_plan": "1636b26a", "archive_sha256": "b9173f93c53facc454bf6aefff347fecb316c3b8594cdf43e53fe258a4b8bf79", "taille_decompressee": 1356, "actions": [], "fomod": null, "fichiers": 1, "fichiers_couverts": 0, "preset_reshade": {"presets": ["Sharp and Colorful ReShade for Azurite Weathers II.ini"]}, "motif": "le preset demande des effets que ni l'archive ni les effets standards de ReShade ne fournissent : CAS.fx, Clarity.fx, Curves.fx, Tonemap.fx", "effets_absents": ["CAS.fx", "Clarity.fx", "Curves.fx", "Tonemap.fx"], "avertissements": [], "a_la_main": []}
```

### D5e — preset REFUSÉ (ancien format) : `GET …/skyrimspecialedition/mod/36860/fichier/143850/plan` → 200
```json
{"ok": true, "jeu": "skyrimspecialedition", "mod_id": 36860, "file_id": 143850, "etat": "refuse", "etat_savoir": "verifie", "revision_savoir": "2026-12-04.5", "revision_plan": "0785c8ef", "archive_sha256": "31ac9bc7ae9294fb36fde1792293f5e34533105b761d6af4a8bafde37740abb5", "taille_decompressee": 9652652, "actions": [], "fomod": null, "fichiers": 108, "fichiers_couverts": 0, "preset_reshade": {"presets": ["Ubermut.ini"]}, "motif": "preset d'un ancien format (effets sans leur fichier .fx) : impossible de vérifier ce qu'il demande — Curves, Emphasize, GaussianBlur, PPFXBloom, Tint", "avertissements": [], "a_la_main": []}
```

### Forme « PRÊT » d'un preset — ⚠ PAS UN EXEMPLE RÉEL (test Firehouse `test_d5_un_preset_installe_reshade_ses_effets_puis_regle_preset_path`, archive d'essai « Joli/… », champs communs omis) : NE PAS CODER DESSUS
`{"etat":"pret", …, "actions":[{"action":"installer_outil","cle":"reshade"},{"action":"installer_outil","cle":"reshade_shaders"},{"action":"poser_mod","regles":[{"depuis":"Joli/Joli.ini","vers_racine":"jeu","vers":"Joli.ini"},{"depuis":"Joli/reshade-shaders/Shaders/Vibrance.fx","vers_racine":"jeu","vers":"reshade-shaders/Shaders/Vibrance.fx"}],"ignorer":["Joli/ReShade.ini","Joli/dxgi.dll","Joli/reshade-shaders/Shaders/ReShade.fxh","Joli/screenshot.png"]},{"action":"ini_cle","racine":"jeu","chemin":"ReShade.ini","section":"GENERAL","cle":"PresetPath","separateur":"=","encodage":"utf-8-bom","si_absent":"creer","valeur":".\\Joli.ini"}],"avertissements":[{"sorte":"dll_deposee","quand":"installation",…},{"sorte":"anti_triche","quand":"lancement",…}],"a_la_main":[],"preset_reshade":{"presets":["Joli.ini"]},"fichiers":6,"fichiers_couverts":6}`

> Section suivante recopiée TELLE QUELLE depuis GET /api/jeux/v1/docs/EXEMPLES-API-JEUX-V1.md (04/12, Firehouse 4.48.0).

## 🎨 1.63 lot 3b — D5 RÉEL « PRÊT » : paquets d'effets (04/12/2026, Firehouse 4.48.0, relevé par le réseau)

Contrat : § H. Jeton d'essai temporaire (usage « jeux », admin), révoqué juste après. Le registre réel liste 11 outils,
tous gardés : reframework, fluffy, reshade, reshade_shaders et 7 paquets (sweetfx, legacy, otisfx, fxshaders, quint,
pd80, astrayfx). Les 38 autres paquets ne sont pas listés, puisqu'ils ne sont pas gardés.

### Registre (extrait) : `reshade_shaders`, `reshade_fx_sweetfx`, `reshade_fx_astrayfx`
```json
[
 {
  "cle": "reshade_shaders",
  "nom": "Effets standards de ReShade",
  "role": "Les effets de base dont les presets ReShade ont besoin.",
  "portee": "jeu",
  "version": "",
  "revision": "0726711922a9",
  "fichier": {
   "nom_d_origine": "slim.zip",
   "taille_octets": 56723,
   "sha256": "0726711922a9a22267721618b47e18229929a74aa1039762ed5fd43e43193939"
  },
  "source": {
   "sorte": "officiel",
   "url_affichee": "https://github.com/crosire/reshade-shaders/tree/slim"
  },
  "mods_nexus": [],
  "place_disque_octets": 133300,
  "duree_estimee_min": {
   "max": 1,
   "min": 1
  },
  "dll_proxy": [],
  "avertissements": [],
  "installation": [
   {
    "action": "poser_mod",
    "regles": [
     {
      "depuis": "reshade-shaders-slim/Shaders/",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/"
     },
     {
      "depuis": "reshade-shaders-slim/Textures/",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Textures/"
     }
    ],
    "ignorer": [
     "reshade-shaders-slim/README.md",
     "reshade-shaders-slim/REFERENCE.md"
    ]
   }
  ],
  "requiert": [],
  "commandes": []
 },
 {
  "cle": "reshade_fx_sweetfx",
  "nom": "SweetFX by CeeJay.dk",
  "role": "The original SweetFX shader collection (LumaSharpen, SMAA, ...)",
  "portee": "jeu",
  "version": "",
  "revision": "001fc959d7ce",
  "fichier": {
   "nom_d_origine": "master.zip",
   "taille_octets": 121252,
   "sha256": "001fc959d7ce13adf5ce981aaad81b40dbf4616f531d41013053d16c8c88d74c"
  },
  "source": {
   "sorte": "officiel",
   "url_affichee": "https://github.com/CeeJayDK/SweetFX"
  },
  "mods_nexus": [],
  "place_disque_octets": 313245,
  "duree_estimee_min": {
   "max": 1,
   "min": 1
  },
  "dll_proxy": [],
  "avertissements": [],
  "installation": [
   {
    "action": "poser_mod",
    "regles": [
     {
      "depuis": "SweetFX-master/Shaders/SweetFX/ASCII.fx",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/SweetFX/ASCII.fx"
     },
     {
      "depuis": "SweetFX-master/Shaders/SweetFX/Border.fx",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/SweetFX/Border.fx"
     },
     {
      "depuis": "SweetFX-master/Shaders/SweetFX/Cartoon.fx",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/SweetFX/Cartoon.fx"
     },
     {
      "depuis": "SweetFX-master/Shaders/SweetFX/CAS.fx",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/SweetFX/CAS.fx"
     },
     {
      "depuis": "SweetFX-master/Shaders/SweetFX/ChromaticAberration.fx",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/SweetFX/ChromaticAberration.fx"
     },
     {
      "depuis": "SweetFX-master/Shaders/SweetFX/ColorMatrix.fx",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/SweetFX/ColorMatrix.fx"
     },
     {
      "depuis": "SweetFX-master/Shaders/SweetFX/Compare.fx",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/SweetFX/Compare.fx"
     },
     {
      "depuis": "SweetFX-master/Shaders/SweetFX/CRT.fx",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/SweetFX/CRT.fx"
     },
     {
      "depuis": "SweetFX-master/Shaders/SweetFX/Curves.fx",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/SweetFX/Curves.fx"
     },
     {
      "depuis": "SweetFX-master/Shaders/SweetFX/DPX.fx",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/SweetFX/DPX.fx"
     },
     {
      "depuis": "SweetFX-master/Shaders/SweetFX/FakeHDR.fx",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/SweetFX/FakeHDR.fx"
     },
     {
      "depuis": "SweetFX-master/Shaders/SweetFX/FilmGrain.fx",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/SweetFX/FilmGrain.fx"
     },
     {
      "depuis": "SweetFX-master/Shaders/SweetFX/FXAA.fx",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/SweetFX/FXAA.fx"
     },
     {
      "depuis": "SweetFX-master/Shaders/SweetFX/FXAA.fxh",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/SweetFX/FXAA.fxh"
     },
     {
      "depuis": "SweetFX-master/Shaders/SweetFX/Layer.fx",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/SweetFX/Layer.fx"
     },
     {
      "depuis": "SweetFX-master/Shaders/SweetFX/Levels.fx",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/SweetFX/Levels.fx"
     },
     {
      "depuis": "SweetFX-master/Shaders/SweetFX/LiftGammaGain.fx",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/SweetFX/LiftGammaGain.fx"
     },
     {
      "depuis": "SweetFX-master/Shaders/SweetFX/LumaSharpen.fx",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/SweetFX/LumaSharpen.fx"
     },
     {
      "depuis": "SweetFX-master/Shaders/SweetFX/Monochrome.fx",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/SweetFX/Monochrome.fx"
     },
     {
      "depuis": "SweetFX-master/Shaders/SweetFX/Nostalgia.fx",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/SweetFX/Nostalgia.fx"
     },
     {
      "depuis": "SweetFX-master/Shaders/SweetFX/Sepia.fx",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/SweetFX/Sepia.fx"
     },
     {
      "depuis": "SweetFX-master/Shaders/SweetFX/SMAA.fx",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/SweetFX/SMAA.fx"
     },
     {
      "depuis": "SweetFX-master/Shaders/SweetFX/SMAA.fxh",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/SweetFX/SMAA.fxh"
     },
     {
      "depuis": "SweetFX-master/Shaders/SweetFX/Splitscreen.fx",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/SweetFX/Splitscreen.fx"
     },
     {
      "depuis": "SweetFX-master/Shaders/SweetFX/Technicolor.fx",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/SweetFX/Technicolor.fx"
     },
     {
      "depuis": "SweetFX-master/Shaders/SweetFX/Technicolor2.fx",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/SweetFX/Technicolor2.fx"
     },
     {
      "depuis": "SweetFX-master/Shaders/SweetFX/Tonemap.fx",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/SweetFX/Tonemap.fx"
     },
     {
      "depuis": "SweetFX-master/Shaders/SweetFX/Vibrance.fx",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/SweetFX/Vibrance.fx"
     },
     {
      "depuis": "SweetFX-master/Shaders/SweetFX/Vignette.fx",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/SweetFX/Vignette.fx"
     },
     {
      "depuis": "SweetFX-master/Textures/",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Textures/"
     }
    ],
    "ignorer": [
     "SweetFX-master/LICENSE",
     "SweetFX-master/README.md",
     "SweetFX-master/Shaders/SweetFX/Template.fx"
    ]
   }
  ],
  "requiert": [
   "reshade_shaders"
  ],
  "commandes": []
 },
 {
  "cle": "reshade_fx_astrayfx",
  "nom": "AstrayFX by BlueSkyDefender",
  "role": "Effects that strayed away from the Depth3D repository",
  "portee": "jeu",
  "version": "",
  "revision": "80fee8698073",
  "fichier": {
   "nom_d_origine": "master.zip",
   "taille_octets": 353771,
   "sha256": "80fee86980737115bed7616e20448e0c4d6332c603bdf9e6f487677ba59de61a"
  },
  "source": {
   "sorte": "officiel",
   "url_affichee": "https://github.com/BlueSkyDefender/AstrayFX"
  },
  "mods_nexus": [],
  "place_disque_octets": 312830,
  "duree_estimee_min": {
   "max": 1,
   "min": 1
  },
  "dll_proxy": [],
  "avertissements": [],
  "installation": [
   {
    "action": "poser_mod",
    "regles": [
     {
      "depuis": "AstrayFX-master/Shaders/BloomingHDR.fx",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/AstrayFX/BloomingHDR.fx"
     },
     {
      "depuis": "AstrayFX-master/Shaders/Clarity.fx",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/AstrayFX/Clarity.fx"
     },
     {
      "depuis": "AstrayFX-master/Shaders/Depth_Cues.fx",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/AstrayFX/Depth_Cues.fx"
     },
     {
      "depuis": "AstrayFX-master/Shaders/DLAA_Plus.fx",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/AstrayFX/DLAA_Plus.fx"
     },
     {
      "depuis": "AstrayFX-master/Shaders/Flair.fx",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/AstrayFX/Flair.fx"
     },
     {
      "depuis": "AstrayFX-master/Shaders/GloomAO.fx",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/AstrayFX/GloomAO.fx"
     },
     {
      "depuis": "AstrayFX-master/Shaders/NFAA.fx",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/AstrayFX/NFAA.fx"
     },
     {
      "depuis": "AstrayFX-master/Shaders/RadiantGI.fx",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/AstrayFX/RadiantGI.fx"
     },
     {
      "depuis": "AstrayFX-master/Shaders/Smart_Sharp.fx",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/AstrayFX/Smart_Sharp.fx"
     },
     {
      "depuis": "AstrayFX-master/Shaders/Temporal_AA.fx",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/AstrayFX/Temporal_AA.fx"
     },
     {
      "depuis": "AstrayFX-master/Shaders/Trails.fx",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Shaders/AstrayFX/Trails.fx"
     },
     {
      "depuis": "AstrayFX-master/Textures/",
      "vers_racine": "jeu",
      "vers": "reshade-shaders/Textures/AstrayFX/"
     }
    ],
    "ignorer": [
     "AstrayFX-master/.github/",
     "AstrayFX-master/Shaders/OneShot/",
     "AstrayFX-master/README.md",
     "AstrayFX-master/_config.yml"
    ]
   }
  ],
  "requiert": [
   "reshade_shaders"
  ],
  "commandes": []
 }
]
```

### « Sharp and Colorful » (skyrimspecialedition 102004 / 447467) : PRÊT, sweetfx et astrayfx choisis par Firehouse
Les trois `installer_prerequis` sont les prérequis déclarés par l'auteur sur Nexus.
```json
{
 "ok": true,
 "jeu": "skyrimspecialedition",
 "mod_id": 102004,
 "file_id": 447467,
 "etat": "pret",
 "etat_savoir": "verifie",
 "revision_savoir": "2026-12-04.5",
 "revision_plan": "de455d2d",
 "archive_sha256": "b9173f93c53facc454bf6aefff347fecb316c3b8594cdf43e53fe258a4b8bf79",
 "taille_decompressee": 1356,
 "actions": [
  {
   "action": "installer_prerequis",
   "cle": "nexus:42731",
   "mod_id": 42731,
   "file_id": null
  },
  {
   "action": "installer_prerequis",
   "cle": "nexus:86492",
   "mod_id": 86492,
   "file_id": null
  },
  {
   "action": "installer_prerequis",
   "cle": "nexus:43158",
   "mod_id": 43158,
   "file_id": null
  },
  {
   "action": "installer_outil",
   "cle": "reshade"
  },
  {
   "action": "installer_outil",
   "cle": "reshade_shaders"
  },
  {
   "action": "installer_outil",
   "cle": "reshade_fx_sweetfx"
  },
  {
   "action": "installer_outil",
   "cle": "reshade_fx_astrayfx"
  },
  {
   "action": "poser_mod",
   "regles": [
    {
     "depuis": "Sharp and Colorful ReShade for Azurite Weathers II.ini",
     "vers_racine": "jeu",
     "vers": "Sharp and Colorful ReShade for Azurite Weathers II.ini"
    }
   ],
   "ignorer": []
  },
  {
   "action": "ini_cle",
   "racine": "jeu",
   "chemin": "ReShade.ini",
   "section": "GENERAL",
   "cle": "PresetPath",
   "separateur": "=",
   "encodage": "utf-8-bom",
   "si_absent": "creer",
   "valeur": ".\\Sharp and Colorful ReShade for Azurite Weathers II.ini"
  }
 ],
 "fomod": null,
 "fichiers": 1,
 "fichiers_couverts": 1,
 "preset_reshade": {
  "presets": [
   "Sharp and Colorful ReShade for Azurite Weathers II.ini"
  ]
 },
 "avertissements": [
  {
   "quand": "installation",
   "sorte": "dll_deposee",
   "texte": "ReShade ajoute un fichier au jeu : un antivirus peut le signaler à tort. Il est retiré avec l'outil."
  },
  {
   "quand": "lancement",
   "sorte": "anti_triche",
   "texte": "Dans un jeu en ligne, l'anti-triche peut refuser ReShade : à réserver aux jeux en solo."
  }
 ],
 "a_la_main": []
}
```

### « Ubermut » (36860 / 143850) : PRÊT, preset d'ANCIEN FORMAT résolu par ses propres effets
Les copies de l'archive qui doublonnent les effets standards sont dans `ignorer` : la copie de l'outil fait foi.
```json
{
 "ok": true,
 "jeu": "skyrimspecialedition",
 "mod_id": 36860,
 "file_id": 143850,
 "etat": "pret",
 "etat_savoir": "verifie",
 "revision_savoir": "2026-12-04.5",
 "revision_plan": "0dc3a26f",
 "archive_sha256": "31ac9bc7ae9294fb36fde1792293f5e34533105b761d6af4a8bafde37740abb5",
 "taille_decompressee": 9652652,
 "actions": [
  {
   "action": "installer_outil",
   "cle": "reshade"
  },
  {
   "action": "installer_outil",
   "cle": "reshade_shaders"
  },
  {
   "action": "poser_mod",
   "regles": [
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/3DFX.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/3DFX.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/AdaptiveFog.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/AdaptiveFog.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/AdaptiveSharpen.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/AdaptiveSharpen.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/AmbientLight.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/AmbientLight.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/ASCII.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/ASCII.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/AspectRatio.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/AspectRatio.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/Bloom.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/Bloom.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/Border.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/Border.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/Cartoon.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/Cartoon.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/Chromakey.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/Chromakey.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/ChromaticAberration.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/ChromaticAberration.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/CinematicDOF.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/CinematicDOF.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/Clarity.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/Clarity.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/Clarity2.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/Clarity2.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/ColorMatrix.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/ColorMatrix.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/Colourfulness.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/Colourfulness.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/CRT.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/CRT.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/Curves.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/Curves.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/Denoise.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/Denoise.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/Depth3D.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/Depth3D.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/DepthHaze.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/DepthHaze.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/DOF.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/DOF.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/DPX.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/DPX.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/EGAFilter.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/EGAFilter.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/Emphasize.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/Emphasize.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/EyeAdaption.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/EyeAdaption.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/FakeHDR.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/FakeHDR.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/FakeMotionBlur.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/FakeMotionBlur.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/FilmGrain.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/FilmGrain.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/FilmGrain2.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/FilmGrain2.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/FilmicAnamorphSharpen.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/FilmicAnamorphSharpen.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/FilmicPass.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/FilmicPass.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/FineSharp.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/FineSharp.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/FXAA.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/FXAA.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/FXAA.fxh",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/FXAA.fxh"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/GaussianBlur.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/GaussianBlur.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/Glitch.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/Glitch.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/Grim.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/Grim.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/HighPassSharpen.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/HighPassSharpen.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/HQ4X.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/HQ4X.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/HSLShift.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/HSLShift.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/Layer.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/Layer.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/Levels.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/Levels.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/LevelsPlus.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/LevelsPlus.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/LiftGammaGain.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/LiftGammaGain.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/LightDoF.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/LightDoF.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/Lightroom.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/Lightroom.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/LumaSharpen.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/LumaSharpen.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/MagicBloom.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/MagicBloom.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/Monochrome.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/Monochrome.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/MultiLUT.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/MultiLUT.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/MXAO.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/MXAO.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/NightVision.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/NightVision.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/Nostalgia.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/Nostalgia.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/PerfectPerspective.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/PerfectPerspective.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/PPFX_Bloom.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/PPFX_Bloom.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/PPFX_Godrays.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/PPFX_Godrays.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/PPFX_SSDO.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/PPFX_SSDO.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/Prism.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/Prism.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/qUINT_bloom.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/qUINT_bloom.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/qUINT_common.fxh",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/qUINT_common.fxh"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/ReflectiveBumpMapping.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/ReflectiveBumpMapping.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/Sepia.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/Sepia.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/SMAA.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/SMAA.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/SMAA.fxh",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/SMAA.fxh"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/Splitscreen.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/Splitscreen.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/StageDepth.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/StageDepth.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/SurfaceBlur.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/SurfaceBlur.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/SurfaceSharpen.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/SurfaceSharpen.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/Technicolor.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/Technicolor.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/Technicolor2.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/Technicolor2.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/TiltShift.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/TiltShift.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/Tonemap.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/Tonemap.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/TriDither.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/TriDither.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/UIDetect.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/UIDetect.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/UIDetect.fxh",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/UIDetect.fxh"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/Vibrance.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/Vibrance.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Shaders/Vignette.fx",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Shaders/Vignette.fx"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Textures/AreaTex.dds",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Textures/AreaTex.dds"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Textures/bayer16x16.png",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Textures/bayer16x16.png"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Textures/Dirt.png",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Textures/Dirt.png"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Textures/DirtA.png",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Textures/DirtA.png"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Textures/DirtOVB.png",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Textures/DirtOVB.png"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Textures/DirtOVR.png",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Textures/DirtOVR.png"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Textures/Layer.png",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Textures/Layer.png"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Textures/LensDB.png",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Textures/LensDB.png"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Textures/LensDB2.png",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Textures/LensDB2.png"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Textures/LensDOV.png",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Textures/LensDOV.png"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Textures/LensDUV.png",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Textures/LensDUV.png"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Textures/LensSprite.png",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Textures/LensSprite.png"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Textures/MagicBloom_Dirt.png",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Textures/MagicBloom_Dirt.png"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Textures/MultiLut_atlas1.png",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Textures/MultiLut_atlas1.png"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Textures/SearchTex.dds",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Textures/SearchTex.dds"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Textures/ssdonoise.png",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Textures/ssdonoise.png"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Textures/Stage.png",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Textures/Stage.png"
    },
    {
     "depuis": "Ubermut/reshade-shaders/Textures/UIMask.png",
     "vers_racine": "jeu",
     "vers": "reshade-shaders/Textures/UIMask.png"
    },
    {
     "depuis": "Ubermut/Ubermut.ini",
     "vers_racine": "jeu",
     "vers": "Ubermut.ini"
    }
   ],
   "ignorer": [
    "Ubermut/reshade-shaders/Shaders/Daltonize.fx",
    "Ubermut/reshade-shaders/Shaders/Deband.fx",
    "Ubermut/reshade-shaders/Shaders/DisplayDepth.fx",
    "Ubermut/reshade-shaders/Shaders/DrawText.fxh",
    "Ubermut/reshade-shaders/Shaders/LUT.fx",
    "Ubermut/reshade-shaders/Shaders/Macros.fxh",
    "Ubermut/reshade-shaders/Shaders/ReShade.fxh",
    "Ubermut/reshade-shaders/Shaders/ReShadeUI.fxh",
    "Ubermut/reshade-shaders/Shaders/UIMask.fx",
    "Ubermut/reshade-shaders/Textures/FontAtlas.png",
    "Ubermut/reshade-shaders/Textures/lut.png"
   ]
  },
  {
   "action": "ini_cle",
   "racine": "jeu",
   "chemin": "ReShade.ini",
   "section": "GENERAL",
   "cle": "PresetPath",
   "separateur": "=",
   "encodage": "utf-8-bom",
   "si_absent": "creer",
   "valeur": ".\\Ubermut.ini"
  }
 ],
 "fomod": null,
 "fichiers": 108,
 "fichiers_couverts": 108,
 "preset_reshade": {
  "presets": [
   "Ubermut.ini"
  ]
 },
 "avertissements": [
  {
   "quand": "installation",
   "sorte": "dll_deposee",
   "texte": "ReShade ajoute un fichier au jeu : un antivirus peut le signaler à tort. Il est retiré avec l'outil."
  },
  {
   "quand": "lancement",
   "sorte": "anti_triche",
   "texte": "Dans un jeu en ligne, l'anti-triche peut refuser ReShade : à réserver aux jeux en solo."
  }
 ],
 "a_la_main": []
}
```

> Section suivante recopiée TELLE QUELLE depuis GET /api/jeux/v1/docs/EXEMPLES-API-JEUX-V1.md (04/12, Firehouse 4.49.0).

## 📦 1.64 — PACKS : exemples RÉELS (04/12/2026, Firehouse 4.49.0, relevés par le réseau)

Jeton d'essai temporaire (usage « jeux », compte admin `sebastien`), révoqué juste après. Jeu : `skyrimspecialedition`.
Les packs d'essai ont été supprimés à la fin, et ces suppressions sont elles-mêmes des exemples.
- **Pack ⭐ de Firehouse** : Skyrim SE n'a pas encore de recommandés, donc pas de pack « conseille », et
  `…/pack/conseille/supprimer` répond **404**. Sur un jeu qui en a (Cyberpunk 2077), la liste porte en plus `{"id":
  "conseille", "nom": "⭐ Conseillé par Firehouse", "auteur": {"sorte": "firehouse"}, "partage": "famille", …}`, et sa
  suppression répond **403** `pas_l_auteur` (essai automatique `test_les_packs_conseilles_de_firehouse_viennent_des_recommandes`).
- **État `incompatible`** : aucun mod réel n'a aujourd'hui de verdict « pas compatible » avec certitude **haute**. Six
  vieux mods Cyberpunk essayés donnent tous `compatible: null`. Sa forme est celle de l'essai automatique
  `test_le_plan_reunit_les_etats_les_outils_la_taille_et_les_conflits` : `{"etat": "incompatible", "motif": "<raison
  du verdict>", "compatibilite": {"compatible": false, "certitude": "haute", "raison": …}, "file_id_retenu": …}`,
  sans `outils` ni `taille_octets` comptés.

### POST /packs (créer, privé) → 200
```json
{
 "ok": true,
 "pack": {
  "id": "1",
  "nom": "Exemple Skyrim (Claude, à supprimer)",
  "jeu": "skyrimspecialedition",
  "auteur": {
   "sorte": "personne",
   "username": "sebastien",
   "nom_affiche": "Sebastien"
  },
  "partage": "prive",
  "adulte": false,
  "version_jeu": null,
  "elements": [
   {
    "sorte": "mod",
    "mod_id": 102004,
    "file_id": 447467,
    "choix": null,
    "nom": "Sharp and Colorful ReShade preset"
   },
   {
    "sorte": "mod",
    "mod_id": 173,
    "file_id": 292849,
    "choix": null,
    "nom": "Immersive Citizens - AI Overhaul"
   },
   {
    "sorte": "mod",
    "mod_id": 36860,
    "file_id": 143850,
    "choix": null,
    "nom": "Ubermut preset"
   },
   {
    "sorte": "mod",
    "mod_id": 12604,
    "file_id": null,
    "choix": null,
    "nom": "SkyUI"
   },
   {
    "sorte": "outil",
    "cle": "reshade"
   }
  ],
  "revision": "be29c528f083",
  "cree_le": "2026-12-04T19:51:12+01:00",
  "maj_le": "2026-12-04T19:51:12+01:00"
 }
}
```

### POST /packs (créer, partagé famille) → 200
```json
{
 "ok": true,
 "pack": {
  "id": "2",
  "nom": "Exemple partagé (Claude, à supprimer)",
  "jeu": "skyrimspecialedition",
  "auteur": {
   "sorte": "personne",
   "username": "sebastien",
   "nom_affiche": "Sebastien"
  },
  "partage": "famille",
  "adulte": false,
  "version_jeu": null,
  "elements": [
   {
    "sorte": "mod",
    "mod_id": 102004,
    "file_id": null,
    "choix": null,
    "nom": "Sharp and Colorful ReShade preset"
   }
  ],
  "revision": "18eaf3874d5f",
  "cree_le": "2026-12-04T19:51:12+01:00",
  "maj_le": "2026-12-04T19:51:12+01:00"
 }
}
```

### GET /packs → 200
```json
{
 "ok": true,
 "jeu": "skyrimspecialedition",
 "packs": [
  {
   "id": "2",
   "nom": "Exemple partagé (Claude, à supprimer)",
   "jeu": "skyrimspecialedition",
   "auteur": {
    "sorte": "personne",
    "username": "sebastien",
    "nom_affiche": "Sebastien"
   },
   "partage": "famille",
   "adulte": false,
   "version_jeu": null,
   "revision": "18eaf3874d5f",
   "cree_le": "2026-12-04T19:51:12+01:00",
   "maj_le": "2026-12-04T19:51:12+01:00",
   "nb_elements": 1
  },
  {
   "id": "1",
   "nom": "Exemple Skyrim (Claude, à supprimer)",
   "jeu": "skyrimspecialedition",
   "auteur": {
    "sorte": "personne",
    "username": "sebastien",
    "nom_affiche": "Sebastien"
   },
   "partage": "prive",
   "adulte": false,
   "version_jeu": null,
   "revision": "be29c528f083",
   "cree_le": "2026-12-04T19:51:12+01:00",
   "maj_le": "2026-12-04T19:51:12+01:00",
   "nb_elements": 5
  }
 ]
}
```

### GET /pack/1 → 200
```json
{
 "ok": true,
 "pack": {
  "id": "1",
  "nom": "Exemple Skyrim (Claude, à supprimer)",
  "jeu": "skyrimspecialedition",
  "auteur": {
   "sorte": "personne",
   "username": "sebastien",
   "nom_affiche": "Sebastien"
  },
  "partage": "prive",
  "adulte": false,
  "version_jeu": null,
  "elements": [
   {
    "sorte": "mod",
    "mod_id": 102004,
    "file_id": 447467,
    "choix": null,
    "nom": "Sharp and Colorful ReShade preset"
   },
   {
    "sorte": "mod",
    "mod_id": 173,
    "file_id": 292849,
    "choix": null,
    "nom": "Immersive Citizens - AI Overhaul"
   },
   {
    "sorte": "mod",
    "mod_id": 36860,
    "file_id": 143850,
    "choix": null,
    "nom": "Ubermut preset"
   },
   {
    "sorte": "mod",
    "mod_id": 12604,
    "file_id": null,
    "choix": null,
    "nom": "SkyUI"
   },
   {
    "sorte": "outil",
    "cle": "reshade"
   }
  ],
  "revision": "be29c528f083",
  "cree_le": "2026-12-04T19:51:12+01:00",
  "maj_le": "2026-12-04T19:51:12+01:00"
 }
}
```

### POST /pack/{id} modifier (If-Match juste) → 200
```json
{
 "ok": true,
 "pack": {
  "id": "1",
  "nom": "Exemple Skyrim (renommé)",
  "jeu": "skyrimspecialedition",
  "auteur": {
   "sorte": "personne",
   "username": "sebastien",
   "nom_affiche": "Sebastien"
  },
  "partage": "prive",
  "adulte": false,
  "version_jeu": null,
  "elements": [
   {
    "sorte": "mod",
    "mod_id": 102004,
    "file_id": 447467,
    "choix": null,
    "nom": "Sharp and Colorful ReShade preset"
   },
   {
    "sorte": "mod",
    "mod_id": 173,
    "file_id": 292849,
    "choix": null,
    "nom": "Immersive Citizens - AI Overhaul"
   },
   {
    "sorte": "mod",
    "mod_id": 36860,
    "file_id": 143850,
    "choix": null,
    "nom": "Ubermut preset"
   },
   {
    "sorte": "mod",
    "mod_id": 12604,
    "file_id": null,
    "choix": null,
    "nom": "SkyUI"
   },
   {
    "sorte": "outil",
    "cle": "reshade"
   }
  ],
  "revision": "f019df4d8752",
  "cree_le": "2026-12-04T19:51:12+01:00",
  "maj_le": "2026-12-04T19:51:12+01:00"
 }
}
```

### POST /pack/{id} modifier (If-Match périmé) → 409 → 409
```json
{
 "ok": false,
 "code": "pack_change",
 "detail": "le pack a changé : relire le pack",
 "pack": {
  "id": "1",
  "nom": "Exemple Skyrim (renommé)",
  "jeu": "skyrimspecialedition",
  "auteur": {
   "sorte": "personne",
   "username": "sebastien",
   "nom_affiche": "Sebastien"
  },
  "partage": "prive",
  "adulte": false,
  "version_jeu": null,
  "elements": [
   {
    "sorte": "mod",
    "mod_id": 102004,
    "file_id": 447467,
    "choix": null,
    "nom": "Sharp and Colorful ReShade preset"
   },
   {
    "sorte": "mod",
    "mod_id": 173,
    "file_id": 292849,
    "choix": null,
    "nom": "Immersive Citizens - AI Overhaul"
   },
   {
    "sorte": "mod",
    "mod_id": 36860,
    "file_id": 143850,
    "choix": null,
    "nom": "Ubermut preset"
   },
   {
    "sorte": "mod",
    "mod_id": 12604,
    "file_id": null,
    "choix": null,
    "nom": "SkyUI"
   },
   {
    "sorte": "outil",
    "cle": "reshade"
   }
  ],
  "revision": "f019df4d8752",
  "cree_le": "2026-12-04T19:51:12+01:00",
  "maj_le": "2026-12-04T19:51:12+01:00"
 }
}
```

### POST /pack/{id}/copier → 200
```json
{
 "ok": true,
 "pack": {
  "id": "3",
  "nom": "Exemple partagé (Claude, à supprimer) (copie)",
  "jeu": "skyrimspecialedition",
  "auteur": {
   "sorte": "personne",
   "username": "sebastien",
   "nom_affiche": "Sebastien"
  },
  "partage": "prive",
  "adulte": false,
  "version_jeu": null,
  "elements": [
   {
    "sorte": "mod",
    "mod_id": 102004,
    "file_id": null,
    "choix": null,
    "nom": "Sharp and Colorful ReShade preset"
   }
  ],
  "revision": "25c49f7f89a2",
  "cree_le": "2026-12-04T19:51:12+01:00",
  "maj_le": "2026-12-04T19:51:12+01:00"
 }
}
```

### POST /pack/conseille/supprimer → 403 (ou 404 sans recommandés) → 404
```json
{
 "ok": false,
 "code": "introuvable",
 "detail": "introuvable"
}
```

### GET /pack/{id}/plan → 200
```json
{
 "ok": true,
 "etat": "pret",
 "jeu": "skyrimspecialedition",
 "pack_id": "1",
 "pack_revision": "f019df4d8752",
 "version_jeu_reconnue": null,
 "elements": [
  {
   "index": 0,
   "sorte": "mod",
   "mod_id": 102004,
   "nom": "Sharp and Colorful ReShade preset",
   "prerequis": [
    42731,
    86492,
    43158
   ],
   "file_id_retenu": 447467,
   "revision_plan": "de455d2d",
   "avertissements": [
    {
     "quand": "installation",
     "sorte": "dll_deposee",
     "texte": "ReShade ajoute un fichier au jeu : un antivirus peut le signaler à tort. Il est retiré avec l'outil."
    },
    {
     "quand": "lancement",
     "sorte": "anti_triche",
     "texte": "Dans un jeu en ligne, l'anti-triche peut refuser ReShade : à réserver aux jeux en solo."
    }
   ],
   "a_la_main": [],
   "etat": "pret",
   "taille_octets": 824,
   "taille_decompressee": 1356,
   "outils": [
    "reshade",
    "reshade_shaders",
    "reshade_fx_sweetfx",
    "reshade_fx_astrayfx"
   ]
  },
  {
   "index": 1,
   "sorte": "mod",
   "mod_id": 173,
   "nom": "Immersive Citizens - AI Overhaul",
   "prerequis": [],
   "file_id_retenu": 292849,
   "revision_plan": "27bd615c",
   "avertissements": [],
   "a_la_main": [],
   "etat": "a_choisir",
   "motif": "des choix d'installation à faire une fois",
   "taille_octets": 1864732
  },
  {
   "index": 2,
   "sorte": "mod",
   "mod_id": 36860,
   "nom": "Ubermut preset",
   "prerequis": [],
   "file_id_retenu": 143850,
   "revision_plan": "0dc3a26f",
   "avertissements": [
    {
     "quand": "installation",
     "sorte": "dll_deposee",
     "texte": "ReShade ajoute un fichier au jeu : un antivirus peut le signaler à tort. Il est retiré avec l'outil."
    },
    {
     "quand": "lancement",
     "sorte": "anti_triche",
     "texte": "Dans un jeu en ligne, l'anti-triche peut refuser ReShade : à réserver aux jeux en solo."
    }
   ],
   "a_la_main": [],
   "etat": "refuse",
   "taille_octets": 8802776,
   "taille_decompressee": 9652652,
   "outils": [
    "reshade",
    "reshade_shaders"
   ],
   "motif": "un seul preset par jeu (déjà l'élément n° 1)"
  },
  {
   "index": 3,
   "sorte": "mod",
   "mod_id": 12604,
   "nom": "SkyUI",
   "prerequis": [],
   "file_id_retenu": 749043,
   "revision_plan": null,
   "avertissements": [],
   "a_la_main": [],
   "etat": "a_obtenir",
   "taille_octets": 2693003,
   "outils": []
  },
  {
   "index": 4,
   "sorte": "outil",
   "cle": "reshade",
   "nom": "ReShade",
   "etat": "pret",
   "taille_octets": 3914528,
   "outils": [
    "reshade"
   ],
   "avertissements": [
    {
     "quand": "installation",
     "sorte": "dll_deposee",
     "texte": "ReShade ajoute un fichier au jeu : un antivirus peut le signaler à tort. Il est retiré avec l'outil."
    },
    {
     "quand": "lancement",
     "sorte": "anti_triche",
     "texte": "Dans un jeu en ligne, l'anti-triche peut refuser ReShade : à réserver aux jeux en solo."
    }
   ],
   "a_la_main": []
  }
 ],
 "outils": [
  "reshade",
  "reshade_shaders",
  "reshade_fx_sweetfx",
  "reshade_fx_astrayfx"
 ],
 "taille_totale_octets": 7140101,
 "place_disque_octets": 16538238,
 "duree_estimee_min": {
  "min": 5,
  "max": 5
 },
 "avertissements": [
  {
   "quand": "installation",
   "sorte": "dll_deposee",
   "texte": "ReShade ajoute un fichier au jeu : un antivirus peut le signaler à tort. Il est retiré avec l'outil."
  },
  {
   "quand": "lancement",
   "sorte": "anti_triche",
   "texte": "Dans un jeu en ligne, l'anti-triche peut refuser ReShade : à réserver aux jeux en solo."
  }
 ],
 "a_la_main": [],
 "prerequis_dans_le_pack": [],
 "installable": true
}
```

### POST /pack/1/supprimer → 200
```json
{
 "ok": true,
 "id": "1"
}
```

### POST /pack/2/supprimer → 200
```json
{
 "ok": true,
 "id": "2"
}
```

### POST /pack/3/supprimer → 200
```json
{
 "ok": true,
 "id": "3"
}
```

### 1.64 — complément réel (04/12, message de Firehouse) : supprimer le pack conseillé → 403
Skyrim SE a désormais son pack conseillé (18 recommandés). `POST /nexus/skyrimspecialedition/pack/conseille/supprimer` → 403 :
```json
{"ok":false,"code":"pas_l_auteur","detail":"un pack de Firehouse ne se modifie pas : copie-le dans tes packs"}
```
Écart de Firehouse reconnu : dans le plan d'un pack, l'élément `a_obtenir` porte ses outils sous `outils` ; à partir de
4.50.1, il portera AUSSI `outils_attendus` (toujours présent, [] si inconnu).

> Section suivante recopiée TELLE QUELLE depuis GET /api/jeux/v1/docs/EXEMPLES-API-JEUX-V1.md (04/12, Firehouse 4.50.x).

## 🎯 1.63 lot 4a — TRAINERS : exemples RÉELS (04/12/2026, Firehouse 4.50.0, relevés par le réseau)

Jeton d'essai temporaire (usage « jeux », compte admin), révoqué juste après. Les deux trainers sont de VRAIS fichiers
FLiNG, téléchargés par Seb puis déposés par lui dans l'écran (sa décision n° 1) :
- `trainer_1` : Cyberpunk 2077 v2.0-v2.5, 46 options ;
- `trainer_2` : Elden Ring v1.02-v1.16.1, 35 options.

**Les deux exigent l'administrateur** : `requireAdministrator` est lu dans leur manifeste. Il n'y a donc pas d'exemple
réel « non admin » : un trainer sans administrateur a la même forme, avec `admin: false` et sans l'avertissement
`administrateur`.

Elden Ring a été constitué ce soir. PCGamingWiki y donne `anticheats: ["Easy Anti-Cheat"]`. L'exception « hors ligne
seulement » est POSÉE (« Seb 04/12 : jouable hors ligne »), puisque c'est l'exemple qu'il a cité lui-même.

### GET /nexus/outils (les entrées trainer_*) → 200
```json
[
 {
  "cle": "trainer_1",
  "nom": "Trainer FLiNG (46 options)",
  "role": "Des options de triche à activer pendant la partie (santé, argent, vitesse…).",
  "portee": "pc",
  "version": "v2.0-v2.5",
  "revision": "b879c561829c",
  "fichier": {
   "nom_d_origine": "Cyberpunk 2077 v2.0-v2.5 Plus 46 Trainer Updated.zip",
   "taille_octets": 1008608,
   "sha256": "b879c561829c1780a95a8cc1b570b52420c935b12c8eb618158e6fe86f3c75ec"
  },
  "source": {
   "sorte": "depot",
   "url_affichee": "https://flingtrainer.com/trainer/cyberpunk-2077-trainer-16095388215/"
  },
  "mods_nexus": [],
  "place_disque_octets": 1857024,
  "duree_estimee_min": {
   "max": 1,
   "min": 1
  },
  "dll_proxy": [],
  "avertissements": [
   {
    "quand": "installation",
    "sorte": "antivirus",
    "texte": "Un trainer modifie la mémoire du jeu : un antivirus peut le signaler à tort."
   },
   {
    "quand": "lancement",
    "sorte": "anti_triche",
    "texte": "Jamais en ligne : un trainer se joue seul, hors ligne."
   },
   {
    "quand": "lancement",
    "sorte": "administrateur",
    "texte": "Ce trainer demande les droits d'administrateur : Windows posera la question."
   }
  ],
  "installation": [
   {
    "action": "poser_mod",
    "regles": [
     {
      "depuis": "Cyberpunk 2077 v2.0-v2.5 Plus 46 Trainer Updated.exe",
      "vers_racine": "outil",
      "vers": "Cyberpunk 2077 v2.0-v2.5 Plus 46 Trainer Updated.exe"
     }
    ],
    "ignorer": []
   }
  ],
  "requiert": [],
  "commandes": [],
  "trainer": {
   "admin": true,
   "bits": 64,
   "dotnet": false,
   "exe": "Cyberpunk 2077 v2.0-v2.5 Plus 46 Trainer Updated.exe",
   "jeu": "cyberpunk2077",
   "nom_d_origine": "Cyberpunk 2077 v2.0-v2.5 Plus 46 Trainer Updated.exe",
   "options": 46,
   "plage": {
    "max": "2.5",
    "min": "2.0",
    "ouverte": false,
    "texte": "v2.0-v2.5"
   },
   "signe": false,
   "touches": []
  }
 },
 {
  "cle": "trainer_2",
  "nom": "Trainer FLiNG (35 options)",
  "role": "Des options de triche à activer pendant la partie (santé, argent, vitesse…).",
  "portee": "pc",
  "version": "v1.02-v1.16.1",
  "revision": "bcd25c2a470b",
  "fichier": {
   "nom_d_origine": "Elden Ring v1.02-v1.16.1 Plus 35 Trainer.zip",
   "taille_octets": 1046492,
   "sha256": "bcd25c2a470b3b8a6139abd04b9a167e56fec3c4875465ae663259293e568d94"
  },
  "source": {
   "sorte": "depot",
   "url_affichee": "https://flingtrainer.com/trainer/elden-ring-shadow-of-the-erdtree-trainer-1768067282/"
  },
  "mods_nexus": [],
  "place_disque_octets": 1979392,
  "duree_estimee_min": {
   "max": 1,
   "min": 1
  },
  "dll_proxy": [],
  "avertissements": [
   {
    "quand": "installation",
    "sorte": "antivirus",
    "texte": "Un trainer modifie la mémoire du jeu : un antivirus peut le signaler à tort."
   },
   {
    "quand": "lancement",
    "sorte": "anti_triche",
    "texte": "Jamais en ligne : un trainer se joue seul, hors ligne."
   },
   {
    "quand": "lancement",
    "sorte": "administrateur",
    "texte": "Ce trainer demande les droits d'administrateur : Windows posera la question."
   }
  ],
  "installation": [
   {
    "action": "poser_mod",
    "regles": [
     {
      "depuis": "Elden Ring v1.02-v1.16.1 Plus 35 Trainer.exe",
      "vers_racine": "outil",
      "vers": "Elden Ring v1.02-v1.16.1 Plus 35 Trainer.exe"
     }
    ],
    "ignorer": []
   }
  ],
  "requiert": [],
  "commandes": [],
  "trainer": {
   "admin": true,
   "bits": 64,
   "dotnet": false,
   "exe": "Elden Ring v1.02-v1.16.1 Plus 35 Trainer.exe",
   "jeu": "eldenring",
   "nom_d_origine": "Elden Ring v1.02-v1.16.1 Plus 35 Trainer.exe",
   "options": 35,
   "plage": {
    "max": "1.16.1",
    "min": "1.02",
    "ouverte": false,
    "texte": "v1.02-v1.16.1"
   },
   "signe": false,
   "touches": []
  }
 }
]
```

### GET /nexus/cyberpunk2077/trainers?version_exe=2.5 → 200
```json
{
 "ok": true,
 "jeu": "cyberpunk2077",
 "version_jeu_reconnue": "2.50",
 "choix": "trainer_1",
 "trainers": [
  {
   "cle": "trainer_1",
   "nom": "Trainer FLiNG (46 options)",
   "version": "v2.0-v2.5",
   "verdict": "plage_couvre",
   "admin": true,
   "bits": 64
  }
 ]
}
```

### GET /nexus/cyberpunk2077/trainer/trainer_1/plan?version_exe=2.5 (prêt) → 200
```json
{
 "ok": true,
 "jeu": "cyberpunk2077",
 "cle": "trainer_1",
 "etat": "pret",
 "actions": [
  {
   "action": "installer_outil",
   "cle": "trainer_1"
  },
  {
   "action": "outil_a_cote",
   "cle": "trainer_1",
   "programme": {
    "base": "outil",
    "outil": "trainer_1",
    "chemin": "Cyberpunk 2077 v2.0-v2.5 Plus 46 Trainer Updated.exe"
   },
   "arguments": [],
   "dossier_travail": "outil",
   "quand": "apres_jeu",
   "delai_s": 20,
   "fermer_avec_le_jeu": true,
   "admin": true,
   "version_exe": [
    "2.5"
   ],
   "touches": []
  }
 ],
 "avertissements": [
  {
   "quand": "installation",
   "sorte": "antivirus",
   "texte": "Un trainer modifie la mémoire du jeu : un antivirus peut le signaler à tort."
  },
  {
   "quand": "lancement",
   "sorte": "anti_triche",
   "texte": "Jamais en ligne : un trainer se joue seul, hors ligne."
  },
  {
   "quand": "lancement",
   "sorte": "administrateur",
   "texte": "Ce trainer demande les droits d'administrateur : Windows posera la question."
  }
 ],
 "a_la_main": [
  {
   "geste_court": "Après le lancement, active les options du trainer avec ses touches (pense-bête dans le menu 🎯)"
  }
 ],
 "verdict": "plage_couvre"
}
```

### GET /nexus/eldenring/trainer/trainer_2/plan (anti-triche, SANS exception → refusé) → 200
```json
{
 "ok": true,
 "jeu": "eldenring",
 "cle": "trainer_2",
 "etat": "refuse",
 "actions": [],
 "avertissements": [],
 "a_la_main": [],
 "verdict": "non_confirme",
 "anti_triche": [
  "Easy Anti-Cheat"
 ],
 "motif": "anti-triche connu pour ce jeu (Easy Anti-Cheat) : un admin peut autoriser les trainers s'il se joue hors ligne"
}
```

### GET /nexus/eldenring/trainer/trainer_2/plan (AVEC l'exception d'un admin → prêt, hors ligne seulement) → 200
```json
{
 "ok": true,
 "jeu": "eldenring",
 "cle": "trainer_2",
 "etat": "pret",
 "actions": [
  {
   "action": "installer_outil",
   "cle": "trainer_2"
  },
  {
   "action": "outil_a_cote",
   "cle": "trainer_2",
   "programme": {
    "base": "outil",
    "outil": "trainer_2",
    "chemin": "Elden Ring v1.02-v1.16.1 Plus 35 Trainer.exe"
   },
   "arguments": [],
   "dossier_travail": "outil",
   "quand": "apres_jeu",
   "delai_s": 20,
   "fermer_avec_le_jeu": true,
   "admin": true,
   "version_exe": [],
   "touches": []
  }
 ],
 "avertissements": [
  {
   "quand": "installation",
   "sorte": "antivirus",
   "texte": "Un trainer modifie la mémoire du jeu : un antivirus peut le signaler à tort."
  },
  {
   "quand": "lancement",
   "sorte": "administrateur",
   "texte": "Ce trainer demande les droits d'administrateur : Windows posera la question."
  },
  {
   "sorte": "anti_triche",
   "quand": "lancement",
   "texte": "Hors ligne seulement : ce jeu a un anti-triche (Easy Anti-Cheat). Lance-le sans connexion, anti-triche coupé, avant d'ouvrir le trainer."
  },
  {
   "sorte": "version",
   "quand": "lancement",
   "texte": "Pas encore essayé avec ta version du jeu : s'il ne marche pas, Frogtend le dira."
  }
 ],
 "a_la_main": [
  {
   "geste_court": "Après le lancement, active les options du trainer avec ses touches (pense-bête dans le menu 🎯)"
  }
 ],
 "verdict": "non_confirme",
 "anti_triche": [
  "Easy Anti-Cheat"
 ]
}
```

### GET /nexus/eldenring/trainers → 200
```json
{
 "ok": true,
 "jeu": "eldenring",
 "version_jeu_reconnue": null,
 "choix": "trainer_2",
 "trainers": [
  {
   "cle": "trainer_2",
   "nom": "Trainer FLiNG (35 options)",
   "version": "v1.02-v1.16.1",
   "verdict": "non_confirme",
   "admin": true,
   "bits": 64
  }
 ]
}
```

## 🎮 1.65 — BIBLIOTHÈQUE PC : texte servi (05/12/2026, Firehouse 4.54.0, recopié de /api/jeux/v1/docs)

> Réponse 200 réelle du test de route de Firehouse (Cyberpunk + Elden Ring) ; aucun envoi sur la vraie base.

> # Contrat 1.65 — 🎮 La bibliothèque PC de chaque profil (besoin 73 de Frogtend)
>
> > Servi le 05/12/2026 (Firehouse 4.54.0). Décision de Seb, transmise par Frogtend puis confirmée par formulaire chez
> > Firehouse : « Firehouse peut avoir accès à la liste des jeux de tous les users qui utilisent Frogtend, puisque c'est
> > ainsi qu'il peut aider au modding ». Aucune question à la personne, pas de route DELETE.
>
> ## 1. La route
>
> `PUT /api/jeux/v1/pc/bibliotheque` (jeton habituel de l'API jeux, tout grade).
>
> Corps :
>
> ```json
> {"pc": "Bureau",
>  "jeux": [
>    {"source": "steam", "id": "1091500", "titre": "Cyberpunk 2077", "installe": true, "version_exe": "2.5"},
>    {"source": "steam", "id": "1245620", "titre": "ELDEN RING", "installe": false, "version_exe": ""},
>    {"source": "epic", "id": "Fortnite", "titre": "Fortnite", "installe": false, "version_exe": "",
>     "epic_namespace": "fn", "epic_item": "4fe75bbc5a674f4f9b356b5c90567da5"}
>  ]}
> ```
>
> - `pc` (obligatoire) : le nom court du PC, 1 à 60 caractères parmi lettres, chiffres, espace, `_ . -`.
> - `jeux` (obligatoire) : 5000 entrées au plus.
>   - `source` : liste FERMÉE `steam`, `epic`, `gog`, `uplay`, `amazon`, `xboxone`, `battlenet` (casse indifférente).
>   - `id` : l'identifiant de la boutique (appid Steam, AppName Epic, numéro GOG, numéro Ubisoft, `amzn1.adg.product…`,
>     famille de paquet Xbox, code Battle.net), 200 caractères au plus.
>   - `titre` : 300 caractères au plus.
>   - `installe` : `true` seulement si installé sur CE PC (toute autre valeur = possédé, non installé).
>   - `version_exe` : la « Version du produit » de l'exe principal quand il est connu, `""` sinon.
>   - `epic_namespace`, `epic_item` : Epic seulement (ignorés pour les autres sources).
> - Une entrée sans `source` connue, sans `id` ou sans `titre`, ou qui n'est pas un objet, est **ignorée** (comptée) ; un
>   doublon (même `source` + `id`) : la dernière entrée gagne, l'autre est comptée ignorée.
> - Jamais envoyés (et rien n'est prévu pour les recevoir) : dossiers, temps de jeu, dernière partie, comptes, images.
>
> ## 2. Ce que fait Firehouse
>
> - **Remplacement complet** de la liste de CE profil (le jeton) sur CE `pc` : un jeu absent du nouvel envoi disparaît de
>   ce PC. Les autres PC du même profil ne bougent pas ; l'union des PC est faite par Firehouse.
> - La date de **première apparition** de chaque jeu pour le profil est gardée d'un envoi à l'autre (un jeu « ajouté »).
> - Les données d'un profil ne sont **jamais montrées à un autre profil** ; seul un admin voit l'union, dans l'écran
>   Mods PC.
> - Réponse 200 :
>
> ```json
> {"ok": true, "recus": 2, "ignores": 0, "nouveaux": 2}
> ```
>
>   `recus` = entrées gardées, `ignores` = inutilisables + doublons, `nouveaux` = jeux jamais vus jusque-là pour ce
>   profil (tous PC confondus). Un envoi identique au précédent rend `nouveaux: 0` et ne change rien (idempotent).
>
> ## 3. Erreurs
>
> Forme habituelle `{ok: false, code, detail}` :
>
> - 400 `corps_invalide` : le corps n'est pas un objet, `jeux` n'est pas une liste, `pc` manque ou porte un caractère non
>   permis, ou plus de 5000 jeux ;
> - 401 / 403 : jeton absent ou refusé, comme partout.
>
> ## 4. Rythme (proposé par Frogtend, tenu tel quel)
>
> Au démarrage et après une relecture des boutiques, seulement si l'empreinte locale de la liste a changé ; au plus une
> fois par heure ; hors ligne, rien n'est mis en file.
>
> ## 5. Ce qui en sortira (côté Firehouse, sans changer ce contrat)
>
> - La liste des trainers FLiNG « à récupérer » pour les jeux possédés (Seb dépose le fichier, comme au lot 4a).
> - La veille : un trainer FLiNG plus récent pour un jeu possédé est signalé à un admin.
> - L'analyse des jeux pour les mods (savoir + recommandations), au fil de l'eau, sous le plafond réglé par Seb
>   (20 $/mois, échantillon de 3 d'abord) — servie ensuite par les routes 1.62 habituelles.

## 🏪 1.66 — LES JEUX ET LE SAVOIR SELON LA BOUTIQUE (06/12/2026, formes servies relevées par Firehouse 4.59.0)

Texte : `docs/PROJET-CONTRAT-1.66-RECU.md` (figé le 06/12). Fixtures : `src-tauri/fixtures/nexus166/` (le savoir Epic y
est bâti sur le savoir réel de Skyrim SE `2026-12-04.5`, avec les différences relevées par Firehouse).

### `GET /nexus/jeux` par AppName Epic (correspondance établie)

```json
GET /api/jeux/v1/nexus/jeux?epic_app=ac82db5035584c7f8a2c548d98c86b2c&epic_namespace=…&epic_item=…&titre=…
{"jeux":[{"domaine":"skyrimspecialedition","nom":"Skyrim Special Edition","game_id":1704,"certitude":"haute","par":"correspondance","boutique":"epic"}]}
```

Sans correspondance établie : repli sur le titre (donné, sinon celui de la bibliothèque du profil), candidats toujours
`moyenne`.

### `GET /nexus/jeux` par un titre de boutique (titre réduit)

```json
GET /api/jeux/v1/nexus/jeux?titre=The%20Elder%20Scrolls%20V%3A%20Skyrim%20Special%20Edition
{"jeux":[{"domaine":"skyrimspecialedition","nom":"Skyrim Special Edition","game_id":1704,"certitude":"moyenne","par":"titre_reduit"},
         {"domaine":"skyrim","nom":"Skyrim","game_id":110,"certitude":"moyenne","par":"titre_reduit"}]}
```

`par` toujours présent : `titre` | `titre_reduit` | `correspondance` | `fiche` | `cle`.

### `GET /nexus/skyrimspecialedition/savoir?boutique=epic`

`etat: "a_confirmer"`, `boutique: "epic"`, `revision: "2026-12-06.1:epic"`, `version_jeu_visee: "1.7"`,
`exe: {racine: "jeu", chemin: "SkyrimSE.exe"}`, racines `data` = jeu/`Data`, `appdata_jeu` = appdata_local/`Skyrim
Special Edition EPIC`, `mes_jeux` = documents_my_games/`Skyrim Special Edition EPIC` ; activation `appdata_jeu` /
`plugins.txt` (`liste_texte`, préfixe `*`, `utf-8`, `.esp`/`.esm`/`.esl`) ; `parties: {"racine": "mes_jeux", "chemin":
"Saves"}` ; `chargeurs: [{"nom": "SKSE64 (build Epic Games Store)", "mod_id": null, "note": "hors Nexus
(skse.silverlock.org) : prendre le build marqué Epic Games Store, pas celui de Steam"}]` ; `boutiques: ["steam"]` (servi
tel quel). Le reste du savoir commun (reconnaissance, ne_jamais_ecraser, famille, gestionnaire…) inchangé.

Sans paramètre, ou `?boutique=steam` : `etat: "verifie"`, `version_jeu_visee: "1.6"`, `parties: null`.

### `GET /nexus/skyrimspecialedition/savoir?boutique=gog`

```json
{"ok":true,"jeu":"skyrimspecialedition","boutique":"gog","etat":"inconnu","motif":"savoir établi pour steam — pas encore pour gog"}
```

Boutique hors de la liste (steam, epic, gog, uplay, amazon, xboxone, battlenet) → 400 `corps_invalide`.

### `POST /nexus/correspondances`

```json
POST /api/jeux/v1/nexus/correspondances
{"boutique":"epic","id":"ac82db5035584c7f8a2c548d98c86b2c","domaine":"skyrimspecialedition"}
→ {"ok":true,"etat":"proposee"}        (« etablie » avec un jeton admin ; idempotent)
```

Erreurs : 409 `deja_etablie`, 400 `corps_invalide`, 404 `introuvable`.

### Plans d'un mod et d'un pack

`…/mod/{id}/fichier/{fid}/plan?boutique=epic` et `…/pack/{id}/plan?boutique=epic` : `boutique` présent dans chaque
état ; boutique inconnue pour ce jeu → `{"ok":true,"etat":"inconnu","motif":…}` sans plan.

### 1.66 — relevés réels confirmés par Firehouse (07/12)

- `cyberpunk2077/savoir?boutique=gog` → `etat: "verifie"`, `boutique: "gog"`, `boutiques: ["steam","gog"]`,
  révision 2026-12-04.7 (pas de régression pour un jeu GOG).
- `xcom2/savoir?boutique=steam` → `etat: "a_confirmer"`, `boutique: "steam"`, `boutiques: ["steam","gog"]`.
- `boutique` revient TOUJOURS en écho, même quand l'état est `inconnu`.
- Tableau du 07/12 : cyberpunk2077, residentevil22019, residentevil42023 = verifie (sans/steam/gog), inconnu (epic) ;
  xcom2 = a_confirmer (sans/steam/gog), inconnu (epic) ; skyrimspecialedition = verifie (sans/steam), inconnu (gog),
  a_confirmer (epic) ; eldenring = inconnu partout (échec de vérification depuis le 04/12).
- Refus de `POST /nexus/correspondances` : corps toujours `{ok:false, code, detail}` — 400 `corps_invalide` (corps non
  objet, boutique hors liste, id/epic_namespace/epic_item hors 1 à 200 caractères `[A-Za-z0-9_.:-]`), 404
  `introuvable` (« jeu inconnu de Nexus »), 409 `deja_etablie` (« ce jeu est déjà relié à <domaine> », SEUL code 409).

### 1.66 — plan de pack et plan de mod Epic, corps réels (Firehouse 4.60.4, 07/12)

Trou corrigé côté Firehouse en 4.60.4 : le plan de PACK ne renvoyait pas `boutique` à la racine (Frogtend refusait
alors à juste titre : « Firehouse est trop ancien pour la boutique de ce jeu »).

```json
{"ok":true,"etat":"pret","jeu":"skyrimspecialedition","pack_id":"conseille","pack_revision":"a37f75144f59",
 "version_jeu_reconnue":null,"outils":[],"taille_totale_octets":1407351042,"place_disque_octets":1407351042,
 "duree_estimee_min":{"min":3,"max":14},"avertissements":[],"a_la_main":[],"prerequis_dans_le_pack":[],
 "installable":true,"boutique":"epic","elements":["…17 : 9 refuse (SKSE64, Address Library, PapyrusUtil, JContainers, Engine Fixes, UIExtensions, XPMSSE, SkyUI, RaceMenu), 8 a_obtenir (USSEP, BodySlide, FNIS, SMIM, A Quality World Map, Alternate Start, Ordinator, ELFX)"]}
```
En cours : `{"ok":true,"etat":"en_cours","pack_id":…,"pack_revision":…,"boutique":"epic"}`.

Élément refusé :
```json
{"index":0,"sorte":"mod","mod_id":30379,"nom":"Skyrim Script Extender (SKSE64)","prerequis":[],"file_id_retenu":795992,
 "revision_plan":null,"avertissements":[],"a_la_main":[],"etat":"refuse",
 "motif":"Ce mod a besoin du chargeur de scripts du jeu (SKSE64), qui existe en une version par boutique : celle pour la version Epic Games du jeu n'est pas encore fournie par Firehouse. Il attendra."}
```
Plan de mod : `GET …/skyrimspecialedition/mod/30379/fichier/795992/plan?boutique=epic` →
`{"ok":true,"jeu":"skyrimspecialedition","mod_id":30379,"file_id":795992,"boutique":"epic","etat":"refuse","motif":"(même texte)","avertissements":[],"a_la_main":[]}`.
Le motif d'un élément refusé est rédigé pour un novice (boutiques en toutes lettres) : Frogtend peut le montrer tel quel.

## 🛡 1.67 — L'ANTI-TRICHE DANS LE SAVOIR (07/12/2026, Firehouse 4.61.0, relevés réels)

Texte : docs/PROJET-CONTRAT-1.67-RECU.md. Seuls les relevés LITTÉRAUX sont ici (les fixtures `nexus167/` disent
dans leur clé `_note` ce qui est réel et ce qui est reconstruit).

- `cyberpunk2077/savoir` → `etat: "verifie"`, révision 2026-12-04.7 :
  ```json
  "anti_triche":{"etat":"aucun","liste":[],"source":"pcgamingwiki","certitude":"deduite","texte":null,"lu_le":"2026-12-07T21:16:32Z"}
  ```
- `skyrimspecialedition/savoir` (sans boutique, `verifie`) ET `?boutique=epic` (`a_confirmer`) : la MÊME clé
  `aucun` / `deduite` (la clé ne dépend pas de la boutique).
- `residentevil42023`, `residentevil22019` : `aucun` / `deduite`. `xcom2` : `inconnu`.
- `eldenring/savoir` → `{"etat":"inconnu"}` (pas servi, donc pas de clé). Valeur rangée par Firehouse pour plus tard :
  ```json
  {"etat":"present","liste":["Easy Anti-Cheat"],"source":"pcgamingwiki","certitude":"lue","texte":"Ce jeu a un anti-triche (Easy Anti-Cheat) : les mods sont à réserver au jeu hors ligne.","lu_le":"2026-12-07T21:16:32Z"}
  ```
- Précisions figées : `texte` GARANTI non vide si `present`, `null` sinon ; la clé n'existe que dans un savoir servi
  (`valide`, `verifie`, `a_confirmer`) ; le premier service d'un jeu jamais lu peut dire `inconnu`.
