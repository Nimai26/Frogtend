// Frogtend — les offres d'Amazon Prime, sur Luna (lot LU1 : LECTURE SEULE). Depuis 2026, Prime Gaming a déménagé sous
// Luna : gaming.amazon.com redirige vers luna.amazon.<pays> (relevé avec Seb le 19/12, page en français). Ce script
// tourne dans la fenêtre CACHÉE de Frogtend (navigateur propre au profil) ; il ne clique JAMAIS sur une offre : son seul
// clic est celui de l'onglet « Récupérez Des Jeux » (`ouvrirOnglet`). Il ne lit jamais le nom du compte Amazon (en haut
// à droite) ni celui du compte Epic : pour « connecté », la PRÉSENCE de l'élément suffit, jamais son texte.
//
// Méthode relevée dans les projets libres vogler/free-games-claimer (branche dev) et P-Adamiec/Free-Games-Claimer-Remaster
// (rien n'est copié) : la liste des offres se charge au défilement ; les repères `data-a-target` d'abord, la structure
// ensuite, les textes (français ET anglais) en dernier secours.
//
// Remise au cœur par des navigations vers https://frogtend.invalid/… que le cœur INTERCEPTE et ANNULE (comme GOG) :
//   …/luna-progres#<cartes>          la page avance (le cœur attend 60 s au plus sans nouvelle) ;
//   …/luna-entete#<prime>-<n>-<a>-<b> la liste est prête : prime = 1 (abonné), 0 (pas abonné), x (on ne sait pas) ;
//                                    n morceaux ; a et b : nombre de cartes avant et après le défilement ; le cœur
//                                    demande ensuite chaque morceau (`window.__frogtendLuna(k)`) ;
//   …/luna-offres#<k>/<n>/<base64url> le morceau k sur n (25 offres au plus :
//                                    [[titre, image, boutique, etat, lien, date_limite], …], "" quand absent) ;
//   …/luna-absent#<étape>            pas de liste (deconnecte, erreur-script…) ;
//   …/luna-changee#c<0|1>.<base64url> aucune carte reconnue : c1 si le repère de connexion est présent, puis le relevé
//                                    de diagnostic, qui ne contient QUE les clés de SEL (nos repères connus) avec leur
//                                    nombre, et le nombre total d'éléments `data-a-target` (jamais un nom de la page) ;
//   …/luna-releve#<base64url>        juste avant l'en-tête : le relevé des pastilles de 12 cartes au plus (diagnostic,
//                                    écrit par le cœur dans <profil>/gratuits/luna-releve.json, jamais journalisé) ;
//   …/luna-connecte#1                (mode connexion seulement) la page montre un compte connecté.
(function () {
  try {
    if (window.__frogtendLunaLance) return;
    window.__frogtendLunaLance = true;
    if (location.protocol !== 'https:' || !/^luna\.amazon\.(com|fr|de|it|es|nl|se|pl|ca|co\.uk|co\.jp|com\.au|com\.br|com\.be|com\.mx)$/i.test(location.hostname)) return;
  } catch (e) {
    return;
  }
  const MODE = window.__frogtendMode === 'connexion' ? 'connexion' : 'lecture';

  // Les repères, dans l'ordre où ils sont essayés. « relevé » : vu dans les projets libres cités plus haut (pas encore
  // vérifié sur la vraie page de Seb) ; « supposé » : inventé faute de relevé, à vérifier au premier essai.
  const SEL = {
    // relevé : présent quand un compte est connecté (son TEXTE, le prénom, n'est jamais lu).
    connecte: '[data-a-target="user-dropdown-first-name-text"]',
    // supposé : le bouton « Se connecter » de Luna.
    connexion: '[data-a-target="sign-in-button"]',
    // relevé (ancienne page Prime Gaming) : l'onglet des jeux ; peut-être absent sur Luna (repli sur le texte).
    ongletJeux: 'button[data-type="Game"]',
    // relevé : la liste des offres de jeux.
    liste: 'div[data-a-target="offer-list-FGWP_FULL"]',
    // relevé : l'action d'une offre (un bouton = offre Amazon, un lien = autre boutique).
    offre: '[data-a-target="FGWPOffer"]',
    // relevé : « Comment jouer » (offre déjà récupérée).
    commentJouer: 'a[data-a-target="item-how-to-play"]',
    // relevé : le titre d'une carte.
    titre: '.item-card-details__body__primary',
    // relevé : « learn-more-card » (le lien vers la fiche de l'offre) ; sa forme exacte est supposée (data-a-target,
    // balise ou classe : les trois sont essayées).
    fiche: '[data-a-target="learn-more-card"], learn-more-card, .learn-more-card',
    // supposé : le bouton « Essayer Prime » d'un compte non abonné.
    essaiPrime: '[data-a-target="try-prime-button"]',
    // supposé : le bandeau d'appel à s'abonner, au-dessus de la liste d'un compte non abonné.
    bandeau: '[data-a-target="prime-upsell-banner"]',
  };
  // Les textes de secours, en français (relevé du 19/12) ET en anglais (relevé des projets libres, ou supposé).
  const RE = {
    connexion: /^(se connecter|s['’]identifier|connexion|sign in|log in)$/i,
    onglet: /^(r[ée]cup[ée]rez des jeux|claim games)$/i,
    recupere: /^(d[ée]j[àa] )?(r[ée]cup[ée]r[ée]|claimed|collected)$/i,
    recuperer: /^(r[ée]cup[ée]rer( le jeu)?|obtenir( le jeu)?|claim( game| now)?|get( game)?)$/i,
    jouer: /^(jouer|jouer maintenant|play|play now)$/i,
    // supposé : un appel à s'abonner.
    // (« Essayer Prime Video » n'en est pas un : c'est un autre service.)
    essaiPrime: /(essayer|essai|rejoindre|s['’]abonner|try|join|start).{0,30}\bprime\b(?!\s*video)/i,
  };

  const remettre = (chemin, fragment) => {
    try {
      location.replace('https://frogtend.invalid/' + chemin + '#' + fragment);
    } catch (e) {
      // Rien : le cœur attendra puis dira « pas de réponse ».
    }
  };
  const absent = (etape) => remettre('luna-absent', String(etape).replace(/[^A-Za-z0-9-]/g, '').slice(0, 60) || 'sans-detail');
  const pause = (ms) => new Promise((ok) => setTimeout(ok, ms));
  const texte = (e) => ((e && (e.innerText || e.textContent)) || '').replace(/\s+/g, ' ').trim();
  // Le libellé d'une action sans ses icônes (« ✔ Récupéré » → « Récupéré »).
  const libelle = (e) => texte(e).replace(/^[^\p{L}]+/u, '').trim();
  const encoder = (t) => {
    const o = new TextEncoder().encode(t);
    let b = '';
    for (let i = 0; i < o.length; i++) b += String.fromCharCode(o[i]);
    return btoa(b).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
  };
  // La PRÉSENCE du repère de connexion (jamais son texte).
  const estConnecte = () => !!document.querySelector(SEL.connecte);
  const boutonConnexion = () =>
    !!document.querySelector(SEL.connexion) || [...document.querySelectorAll('button, a, [role="button"]')].some((b) => RE.connexion.test(libelle(b)));

  // ───── Mode connexion (fenêtre visible de connexion) : dire seulement « connecté », une fois. ─────
  if (MODE === 'connexion') {
    (async () => {
      for (let i = 0; i < 600; i++) {
        if (estConnecte()) return remettre('luna-connecte', '1');
        await pause(1000);
      }
    })();
    return;
  }

  // Le relevé de diagnostic : « c1 » si le repère de connexion est présent (« c0 » sinon), puis, pour chaque repère
  // CONNU de ce script (les clés de SEL), le nombre d'éléments trouvés, et le nombre total d'éléments data-a-target.
  // Jamais un nom lu dans la page ni un texte : seulement nos propres clés et des nombres.
  const diagnostic = () => {
    const l = Object.keys(SEL).map((k) => {
      let n = 0;
      try {
        n = document.querySelectorAll(SEL[k]).length;
      } catch (e) {
        n = 0;
      }
      return [k, n];
    });
    l.push(['total', document.querySelectorAll('[data-a-target]').length]);
    return (estConnecte() ? 'c1' : 'c0') + '.' + encoder(JSON.stringify(l));
  };

  // ───── Les cartes ─────
  const portee = () => document.querySelector(SEL.liste) || document.querySelector('main') || document.body;
  /** Le plus grand ancêtre de `e` qui ne contient qu'UN élément `sel` (la carte), sans jamais englober l'en-tête. */
  const carteDe = (e, sel, borne) => {
    const entete = document.querySelector(SEL.connecte);
    let r = e;
    for (let x = e.parentElement; x && x !== borne && x !== document.body; x = x.parentElement) {
      if (x.querySelectorAll(sel).length > 1 || (entete && x.contains(entete))) break;
      r = x;
    }
    return r;
  };
  /** Les cartes : par leur titre (structure relevée), sinon par leur action. */
  const cartes = () => {
    const p = portee();
    let sel = SEL.titre;
    let ancres = [...p.querySelectorAll(sel)];
    if (!ancres.length) {
      sel = SEL.offre;
      ancres = [...p.querySelectorAll(sel)];
    }
    const vues = new Set();
    for (const a of ancres) vues.add(carteDe(a, sel, p));
    return [...vues];
  };

  /** La vignette de la carte : une image d'Amazon (`m.media-amazon.com`) hors de l'action de l'offre (jamais le logo
   * d'une pastille de boutique, qui n'est pas une image d'Amazon, ni une icône de bouton). */
  const AMAZON = /^https:\/\/m\.media-amazon\.com\//;
  const sourceAmazon = (i) => {
    const s = i.currentSrc || i.getAttribute('src') || '';
    if (AMAZON.test(s)) return s;
    return (
      String(i.getAttribute('srcset') || '')
        .split(',')
        .map((x) => x.trim().split(/\s+/)[0])
        .find((x) => AMAZON.test(x || '')) || ''
    );
  };
  const vignetteDe = (c) => [...c.querySelectorAll('img')].find((i) => sourceAmazon(i) && !i.closest(SEL.offre) && !i.closest('button'));

  const titreDe = (c) => {
    const t = texte(c.querySelector(SEL.titre));
    if (t) return t;
    // Secours : le texte de remplacement de la VIGNETTE seulement (jamais celui d'un logo ou d'une icône).
    const v = vignetteDe(c);
    return v ? String(v.getAttribute('alt') || '').trim() : '';
  };

  const etatDe = (c) => {
    // 1. Les repères data-a-target.
    if (c.querySelector(SEL.commentJouer)) return 'recupere';
    const actions = [...c.querySelectorAll('button, a, [role="button"]')].map(libelle);
    // 2. Les textes de secours (français et anglais).
    if (actions.some((t) => RE.recupere.test(t))) return 'recupere';
    if (actions.some((t) => RE.jouer.test(t))) return 'jouer';
    const o = c.querySelector(SEL.offre);
    if (o && !o.disabled && o.getAttribute('aria-disabled') !== 'true') return 'a_recuperer';
    if (actions.some((t) => RE.recuperer.test(t))) return 'a_recuperer';
    return 'inconnu';
  };

  /** Les petits textes d'une carte HORS de son titre (pastille de boutique, boutons) : textes des feuilles, `alt`,
   * `aria-label` et `title`. */
  const indices = (c) => {
    const t = c.querySelector(SEL.titre);
    const l = [];
    for (const e of c.querySelectorAll('*')) {
      if (t && (e === t || t.contains(e))) continue;
      if (!e.children.length) l.push(texte(e));
      for (const a of ['alt', 'aria-label', 'title']) if (e.hasAttribute(a)) l.push(String(e.getAttribute(a) || ''));
      // supposé (en attente du relevé) : le <title> d'un svg.
      if (e.tagName.toLowerCase() === 'title' && e.closest('svg')) l.push(texte(e));
    }
    return l.map((x) => x.trim()).filter(Boolean);
  };

  // ───── La pastille de boutique, hors texte (supposé, en attente du relevé luna-releve.json) ─────
  /** Le nom du FICHIER d'une adresse d'image : son dernier segment, sans requête ni ancre (80 caractères au plus). */
  const fichierDe = (src) => {
    try {
      const n = new URL(String(src || ''), location.href).pathname.split('/').pop() || '';
      return decodeURIComponent(n).slice(0, 80);
    } catch (e) {
      return '';
    }
  };
  /** L'adresse d'un fond CSS (`url(...)`), sinon « ». */
  const fondDe = (e) => {
    let f = '';
    try {
      f = String(getComputedStyle(e).backgroundImage || '');
    } catch (x) {
      f = '';
    }
    const m = /url\(\s*['"]?([^'")]+)['"]?\s*\)/.exec(f);
    return m ? m[1] : '';
  };
  /** Les classes et les attributs data-* d'un élément, en jetons (8 au plus, 80 caractères chacun). */
  const jetonsDe = (e) => {
    const l = [...(e.classList || [])].map((x) => '.' + x);
    for (const a of e.attributes || []) if (/^data-/.test(a.name)) l.push(a.name + '=' + String(a.value || ''));
    return l.slice(0, 8).map((x) => x.slice(0, 80));
  };
  /** Les éléments de la carte qui peuvent porter la pastille : hors du titre et hors de l'image principale du jeu ;
   * une image, un svg, un élément avec un fond CSS ou un aria-label. */
  const elementsPastille = (c) => {
    const t = c.querySelector(SEL.titre);
    const v = vignetteDe(c);
    return [...c.querySelectorAll('*')].filter((e) => {
      if ((t && (e === t || t.contains(e))) || e === v) return false;
      const b = e.tagName.toLowerCase();
      return b === 'img' || b === 'svg' || e.hasAttribute('aria-label') || !!fondDe(e);
    });
  };
  /** Les indices de boutique hors texte (supposés) : noms de fichiers d'image, classes et data-* des éléments de la
   * pastille. */
  const indicesCaches = (c) => {
    const l = [];
    for (const e of elementsPastille(c)) {
      const src = e.tagName.toLowerCase() === 'img' ? e.currentSrc || e.getAttribute('src') || '' : fondDe(e);
      if (src) l.push(fichierDe(src));
      l.push(...jetonsDe(e));
    }
    return l.filter(Boolean);
  };

  const boutiqueDe = (c, etat) => {
    const l = indices(c);
    const caches = indicesCaches(c);
    // La pastille de la vignette (relevé du 19/12 : EPIC GAMES, gog.com, une couronne pour un jeu Luna). Le
    // 20/12, Seb a vu qu'elle est sans doute DESSINÉE DANS L'IMAGE : les indices hors texte ci-dessous sont
    // supposés, et une boutique douteuse reste « inconnue » (aucune pastille plutôt qu'une pastille fausse).
    if (l.some((x) => /\bepic games\b/i.test(x) || /^epic$/i.test(x)) || caches.some((x) => /epic/i.test(x))) return 'epic';
    if (l.some((x) => /\bgog(\.com)?\b/i.test(x)) || caches.some((x) => /gog/i.test(x))) return 'gog';
    if (l.some((x) => /\blegacy games\b/i.test(x) || /^legacy$/i.test(x)) || caches.some((x) => /legacy/i.test(x))) return 'legacy';
    if (etat === 'jouer') return 'luna';
    // supposé : la couronne (texte de remplacement, nom de fichier ou classe). « luna » seul n'est lu que dans un
    // texte ou un nom de fichier : le site entier a des classes « luna-… ».
    if (l.some((x) => /^(couronne|crown|luna)$/i.test(x))) return 'luna';
    if (caches.some((x) => /crown|couronne/i.test(x) || /^luna[-_.]?(logo|crown|icon)?\.(svg|png|webp|jpe?g)$/i.test(x))) return 'luna';
    // relevé : l'action est un BOUTON pour une offre Amazon (un lien mène à une autre boutique).
    const o = c.querySelector(SEL.offre);
    if (o && o.tagName === 'BUTTON') return 'amazon';
    return 'inconnue';
  };

  // ───── Le relevé de diagnostic des pastilles (luna-releve.json, jamais dans le journal ni dans l'interface) ─────
  /** Un texte court de la CARTE (80 caractères au plus). Un texte qui pourrait nommer un compte (« Envoyer dans votre
   * bibliothèque … : <compte> », « account »…) est masqué en entier : il n'est jamais lu plus loin. */
  const court = (t) => {
    const x = String(t || '').replace(/\s+/g, ' ').trim();
    if (/biblioth|library|compte|account|envoy|send to|connect|:/i.test(x)) return x ? '[masqué]' : '';
    return x.slice(0, 80);
  };
  /** Le chemin d'une adresse (sans requête ni ancre, 80 caractères au plus). */
  const cheminDe = (u) => {
    try {
      return u ? new URL(String(u), location.href).pathname.slice(0, 80) : '';
    } catch (e) {
      return '';
    }
  };
  const tailleDe = (e) => {
    try {
      const r = e.getBoundingClientRect();
      return Math.round(r.width) + 'x' + Math.round(r.height);
    } catch (x) {
      return '';
    }
  };
  /** Le relevé d'une carte : [titre, boutique trouvée, chemin du lien, action (« button » ou chemin du lien), data-* de
   * la carte, [[balise, fichier, alt, aria-label, title, <title> du svg, jetons, taille], …] (8 éléments au plus)]. */
  const releveDe = (c, titre, boutique) => {
    const o = c.querySelector(SEL.offre);
    const action = o ? (o.tagName === 'BUTTON' ? 'button' : cheminDe(o.getAttribute('href'))) : '';
    const data = [...c.attributes].filter((a) => /^data-/.test(a.name)).map((a) => court(a.name + '=' + a.value)).slice(0, 8);
    const elements = elementsPastille(c)
      .slice(0, 8)
      .map((e) => {
        const b = e.tagName.toLowerCase();
        const src = b === 'img' ? e.currentSrc || e.getAttribute('src') || '' : fondDe(e);
        const svg = b === 'svg' ? e.querySelector('title') : null;
        return [b.slice(0, 20), src ? fichierDe(src) : '', court(e.getAttribute('alt')), court(e.getAttribute('aria-label')), court(e.getAttribute('title')), court(svg && svg.textContent), jetonsDe(e).map(court), tailleDe(e)];
      });
    return [court(titre), boutique, cheminDe(lienDe(c)), action, data, elements];
  };

  const imageDe = (c) => {
    const v = vignetteDe(c);
    if (v) return sourceAmazon(v).slice(0, 500);
    // Le cœur refuse toute image qui n'a pas la forme stricte des vignettes d'Amazon.
    const i = c.querySelector('img');
    return i ? String(i.currentSrc || i.getAttribute('src') || '').slice(0, 500) : '';
  };

  const lienDe = (c) => {
    const f = c.querySelector(SEL.fiche);
    const a = f ? (f.tagName === 'A' ? f : f.querySelector('a[href]') || f.closest('a[href]')) : null;
    const b = a || [...c.querySelectorAll('a[href]')].find((x) => /\/claims\//.test(x.getAttribute('href') || ''));
    return b ? String(b.href || '').slice(0, 500) : '';
  };

  // La date limite, si la carte la montre (« Disponible via 20 janv. 2027 », « Ends Jan 20, 2027 ») : AAAA-MM-JJ.
  const MOIS = { janv: 1, jan: 1, fevr: 2, feb: 2, mars: 3, mar: 3, avr: 4, apr: 4, mai: 5, may: 5, juin: 6, jun: 6, juil: 7, jul: 7, aout: 8, aug: 8, sept: 9, sep: 9, oct: 10, nov: 11, dec: 12 };
  const mois = (m) => {
    const n = String(m)
      .toLowerCase()
      .normalize('NFD')
      .replace(/[\p{M}.]/gu, '');
    for (const k of Object.keys(MOIS)) if (n.startsWith(k)) return MOIS[k];
    return 0;
  };
  const iso = (j, m, a) => (m && j >= 1 && j <= 31 ? a + '-' + String(m).padStart(2, '0') + '-' + String(j).padStart(2, '0') : '');
  const dateDe = (c) => {
    const t = texte(c).slice(0, 2000);
    let x = /(?:disponible (?:via|jusqu['’]au)|se termine le|jusqu['’]au|expire le)\s*(\d{1,2})\s+([\p{L}.]+)\s+(\d{4})/iu.exec(t);
    if (x) return iso(Number(x[1]), mois(x[2]), x[3]);
    x = /(?:ends|available until|expires|until)\s*(?:on\s*)?([A-Za-z]{3,9})\.?\s+(\d{1,2}),?\s+(\d{4})/i.exec(t);
    if (x) return iso(Number(x[2]), mois(x[1]), x[3]);
    return '';
  };

  /** Un élément qui n'est JAMAIS cliqué : une offre ou ce qu'elle contient, ce qui est dans la liste des offres, ou un
   * bouton dont le libellé est celui d'une offre (« Récupérer », « Récupéré »). */
  const interdit = (b) => {
    const l = libelle(b);
    return !!(b.closest(SEL.offre) || b.closest(SEL.liste) || RE.recuperer.test(l) || RE.recupere.test(l));
  };
  /** Le seul clic du script : l'onglet « Récupérez Des Jeux » (jamais une offre). Le repère relevé doit EN PLUS porter
   * le libellé de l'onglet ou le rôle d'onglet ; le repli par le texte exige le libellé. */
  const ouvrirOnglet = async () => {
    let o = [...document.querySelectorAll(SEL.ongletJeux)].find((b) => !interdit(b) && (RE.onglet.test(libelle(b)) || b.getAttribute('role') === 'tab'));
    if (!o) o = [...document.querySelectorAll('[role="tab"], button, a')].find((b) => !interdit(b) && RE.onglet.test(libelle(b)));
    if (!o || o.getAttribute('aria-selected') === 'true') return;
    o.click();
    await pause(2500);
  };

  (async () => {
    try {
      // Le script tourne : le cœur le sait tout de suite (son délai sans nouvelle repart).
      remettre('luna-progres', '0');
      await pause(300);
      // 1. Connecté ? (20 s au plus pour que la page se dessine.)
      for (let i = 0; i < 40 && !estConnecte() && !boutonConnexion(); i++) await pause(500);
      if (!estConnecte()) {
        if (boutonConnexion()) return absent('deconnecte');
        return remettre('luna-changee', diagnostic());
      }
      // 2. La liste « Récupérez des jeux » (gaming.amazon.com y mène d'habitude ; sinon on y va, sur le même site).
      if (!/^\/claims(\/|$)/.test(location.pathname)) {
        location.assign('/claims/home');
        return;
      }
      await ouvrirOnglet();
      remettre('luna-progres', '0');
      // Deux remises ne se suivent jamais de trop près (la seconde annulerait la première avant que le cœur la voie).
      await pause(300);
      // 3. Attendre les premières cartes (15 s au plus), puis défiler jusqu'à ce que leur nombre ne bouge plus.
      for (let i = 0; i < 30 && !cartes().length; i++) await pause(500);
      // Le nombre de cartes AVANT le défilement (pour le journal du cœur : un nombre seulement).
      const cartesAvant = cartes().length;
      let avant = -1;
      let stable = 0;
      for (let tour = 0; tour < 60 && stable < 3; tour++) {
        const l = cartes();
        if (l.length === avant) stable++;
        else {
          stable = 0;
          avant = l.length;
        }
        remettre('luna-progres', String(l.length));
        const s = document.scrollingElement || document.documentElement;
        try {
          if (l.length) l[l.length - 1].scrollIntoView({ block: 'end' });
          s.scrollTop = s.scrollHeight;
          window.scrollTo(0, s.scrollHeight);
        } catch (e) {
          // Un DOM sans défilement : rien à faire.
        }
        await pause(1200);
      }
      // 4. Les offres : seulement les champs permis, jamais un autre texte de la page.
      const offres = [];
      const deja = new Set();
      const toutes = cartes();
      // Le relevé des pastilles (12 cartes au plus) : le cœur l'écrit dans luna-releve.json, jamais dans le journal.
      const releve = [];
      for (const c of toutes) {
        const titre = titreDe(c).slice(0, 300);
        if (!titre) continue;
        const etat = etatDe(c);
        const o = [titre, imageDe(c), boutiqueDe(c, etat), etat, lienDe(c), dateDe(c)];
        const cle = o[0] + '|' + o[4];
        if (deja.has(cle)) continue;
        deja.add(cle);
        offres.push(o);
        if (releve.length < 12) releve.push(releveDe(c, titre, o[2]));
      }
      // « Pas abonné » : seulement un appel à s'abonner DANS la liste ou dans son bandeau (jamais un lien de l'en-tête,
      // comme « Essayer Prime Video »), et jamais quand une offre est déjà récupérée (le compte l'est donc).
      const zones = [document.querySelector(SEL.liste), document.querySelector(SEL.bandeau)].filter(Boolean);
      const appel = (z) => !!z.querySelector(SEL.essaiPrime) || [...z.querySelectorAll('button, a')].some((b) => RE.essaiPrime.test(libelle(b)));
      const pasPrime = !offres.some((o) => o[3] === 'recupere') && zones.some(appel);
      if (!offres.length && !pasPrime) return remettre('luna-changee', diagnostic());
      const prime = pasPrime ? '0' : offres.some((o) => o[3] === 'a_recuperer' || o[3] === 'recupere') ? '1' : 'x';
      const PAR_MORCEAU = 25;
      const n = Math.max(1, Math.ceil(offres.length / PAR_MORCEAU));
      window.__frogtendLuna = (k) => {
        if (!Number.isInteger(k) || k < 0 || k >= n) return;
        remettre('luna-offres', k + '/' + n + '/' + encoder(JSON.stringify(offres.slice(k * PAR_MORCEAU, (k + 1) * PAR_MORCEAU))));
      };
      if (releve.length) {
        await pause(400);
        remettre('luna-releve', encoder(JSON.stringify(releve)));
      }
      await pause(400);
      // L'en-tête dit aussi le nombre de cartes avant et après le défilement (le journal du cœur, des nombres seulement).
      remettre('luna-entete', prime + '-' + n + '-' + cartesAvant + '-' + toutes.length);
    } catch (e) {
      absent('erreur-script');
    }
  })();
})();
