// Frogtend — récupérer UNE offre d'Amazon Prime sur sa fiche Luna (lot LU2a). Ce script tourne dans la fenêtre CACHÉE
// de Frogtend (navigateur propre au profil), sur la fiche DEMANDÉE seulement (`/claims/<nom>/dp/amzn1.pg.item.<uuid>`,
// le cœur vérifie que c'est bien elle). Le cœur écrit DANS la fermeture du script (jamais dans une variable globale) son
// mode et le nonce de la récupération (`'__FROGTEND_MODE__'`, `'__FROGTEND_NONCE__'`, remplacés avant l'injection) :
//   « fiche »    : lit la fiche SANS cliquer et le dit ; puis, seulement si le cœur le demande avec le nonce
//                  (`window.__frogtendLunaCliquer(nonce)`, posée non modifiable), fait LE clic par la fonction unique
//                  `cliquer`, et remet un relevé de la page quelques secondes après ;
//   « releve »   : (la page a changé après le clic) remet seulement le relevé, sans jamais cliquer ;
//   « controle » : (la fiche RECHARGÉE ; aussi le mode par défaut) lit et dit l'état, sans jamais cliquer. Seule cette
//                  lecture peut prouver un succès.
// Il ne lit jamais le nom d'un compte : la ligne « Envoyer dans votre bibliothèque Epic Games Store : <compte> » est
// reconnue par son DÉBUT suivi de « : » et d'un caractère (`PREFIXE_EPIC`), sans rien capturer, ni garder, ni remettre.
// Il ne remet que des états, des repères (`data-a-target`, classes) et des nombres : jamais un texte de la page, une
// adresse ou un cookie.
//
// Remises au cœur par des navigations vers https://frogtend.invalid/… que le cœur INTERCEPTE et ANNULE (liste fermée) ;
// chaque ancre commence par le nonce (`#<nonce>.<contenu>`), sans quoi le cœur n'y voit qu'« absent » :
//   …/luna-action-etat#<n>.<boutique>-<etat>-<relie>     la lecture de la fiche (mode « fiche ») ;
//   …/luna-action-controle#<n>.<boutique>-<etat>-<relie> la lecture de la fiche rechargée (mode « contrôle ») ;
//        boutique : amazon, epic, gog, legacy, inconnue ; etat : a_recuperer, recupere, expiree, inconnu ; relie : 0|1 ;
//   …/luna-action-clique#<n>.1                           le clic est fait (une seule fois) ;
//   …/luna-action-releve#<n>.<base64url>                 le relevé d'après le clic (un objet aux clés fixes) ;
//   …/luna-action-absent#<n>.<étape>                     rien à faire (deconnecte, refus-<raison>, erreur-script…).
(function () {
  const MODE_INJECTE = '__FROGTEND_MODE__';
  const NONCE = '__FROGTEND_NONCE__';
  try {
    if (window.__frogtendLunaActionLance) return;
    window.__frogtendLunaActionLance = true;
    if (!/^[0-9a-f]{32}$/.test(NONCE)) return;
    if (location.protocol !== 'https:' || !/^luna\.amazon\.(com|fr|de|it|es|nl|se|pl|ca|co\.uk|co\.jp|com\.au|com\.br|com\.be|com\.mx)$/i.test(location.hostname)) return;
    if (!/^\/claims\/[A-Za-z0-9-]{1,200}\/dp\/amzn1\.pg\.item\.[0-9a-fA-F-]{36}$/.test(location.pathname)) return;
  } catch (e) {
    return;
  }
  const MODE = MODE_INJECTE === 'fiche' ? 'fiche' : MODE_INJECTE === 'releve' ? 'releve' : 'controle';

  // Les repères. « relevé » : vu sur la vraie page (relevé du 20/12) ; « supposé » : à vérifier au premier essai.
  const SEL = {
    // relevé : présent quand un compte est connecté (son TEXTE, le prénom, n'est jamais lu).
    connecte: '[data-a-target="user-dropdown-first-name-text"]',
    // supposé : le bouton « Se connecter » de Luna.
    connexion: '[data-a-target="sign-in-button"]',
    // relevé (carte de la liste) : la marque « ✔ Récupéré ».
    succes: '.tw-svg__asset--notificationsuccess, [aria-label="NotificationSuccess"]',
    // Les boîtes de dialogue (une étape que Frogtend ne connaît pas).
    dialogue: '[role="dialog"], [role="alertdialog"], [aria-modal="true"], dialog[open]',
    // Les champs de saisie (Frogtend n'y écrit JAMAIS rien).
    champ: 'input:not([type="hidden"]), textarea, select',
    // L'en-tête et les bandeaux : jamais un clic là.
    entete: 'header, nav, footer, [role="banner"], [role="navigation"], [role="contentinfo"]',
  };
  // Les SEULS libellés d'un bouton cliquable, exacts après normalisation (sans accents, minuscules, sans icône) :
  // jamais « Obtenir » ni « Get » seuls.
  // Relecture I5 (écart ACCEPTÉ pour le premier essai) : le bouton de la fiche n'a pas encore de repère non textuel
  // connu ; on exige seulement ce libellé exact (et toutes les gardes de `cliquer`). Le relevé d'après le clic note la
  // signature du bouton cliqué (`bouton_reperes` = ses data-a-target, `bouton_classes`) : après le premier essai réel,
  // cette signature deviendra une condition de `cliquer`.
  const LIBELLES = ['obtenir le jeu', 'recuperer le jeu', 'get game', 'claim game'];
  // La ligne d'un compte Epic RELIÉ (relevé du 19/12, en français ; l'anglais est supposé) : son DÉBUT, puis « : » et un
  // caractère (le nom du compte, jamais capturé : groupe non capturant, `.test` seulement).
  const PREFIXE_EPIC = /^(?:envoyer dans votre bibliotheque epic games store|send to your epic games store library)\s*:\s*\S/;
  // Les RACINES qui interdisent le clic, sur le bouton ET ses ancêtres jusqu'à la carte (texte sans accents, en
  // minuscules ; chaque racine commence un mot) : achat, commande, paiement, abonnement, essai ou adhésion à Prime,
  // inscription, liaison ou connexion de compte, démarrage…
  const RACINES_INTERDITES = [
    'achet', 'achat', 'command', 'pay(?:er|ez|e|es|ent|ment|ments|ing)?(?![\\p{L}\\p{N}])', 'paie?ments?', 'abonn',
    '(?:essai|essay)[\\p{L}]*(?:\\s+[\\p{L}\\p{N}]+){0,2}\\s+prime', 'essai gratuit', 'rejoi[\\p{L}]*(?:\\s+[\\p{L}\\p{N}]+){0,2}\\s+prime',
    'inscri', 'li(?:er|ez)(?![\\p{L}\\p{N}])', 'associ', 'reli(?:er|ez)(?![\\p{L}\\p{N}])', 'connect', 'demarr', 'carte bancaire', 'mode de paiement',
    'subscrib', 'subscription', 'purchas', 'buy', 'order(?![\\p{L}\\p{N}])', 'sign\\s+(?:in|up)', 'join\\s+prime', 'try\\s+prime', 'free trial',
    'link', 'checkout', 'upgrade', 'start', 'add card',
  ];
  const RE_INTERDIT = new RegExp('(?:^|[^\\p{L}\\p{N}])(?:' + RACINES_INTERDITES.map((m) => m.replace(/ /g, '\\s+')).join('|') + ')', 'u');
  // Chaque racine seule : pour dire au relevé LAQUELLE a bloqué (son NUMÉRO seulement, jamais le texte de la page).
  const RE_RACINES = RACINES_INTERDITES.map((m) => new RegExp('(?:^|[^\\p{L}\\p{N}])(?:' + m.replace(/ /g, '\\s+') + ')', 'u'));
  // Un prix (« 9,99 € », « $4.99 », « £0 », « 9,99 EUR », « EUR 9,99 ») : interdit s'il n'est pas nul.
  const RE_PRIX = /(\d+(?:[.,]\d+)?)\s*(?:[€$£]|(?<![\p{L}])(?:eur|usd|gbp)(?![\p{L}]))|(?:[€$£]|(?<![\p{L}])(?:eur|usd|gbp)(?![\p{L}]))\s*(\d+(?:[.,]\d+)?)/gu;
  // Les états lus en texte (secours, français et anglais).
  const RE_RECUPERE = /^(deja )?(recupere|claimed|collected)$/;
  // supposé : une offre terminée.
  const RE_EXPIREE = /(offre (expiree|terminee)|n'est plus disponible|offer (has )?(ended|expired)|no longer available)/;

  const remettre = (chemin, fragment) => {
    try {
      location.replace('https://frogtend.invalid/' + chemin + '#' + NONCE + '.' + fragment);
    } catch (e) {
      // Rien : le cœur attendra puis dira « délai ».
    }
  };
  const absent = (etape) => remettre('luna-action-absent', String(etape).replace(/[^A-Za-z0-9-]/g, '').slice(0, 60) || 'sans-detail');
  const pause = (ms) => new Promise((ok) => setTimeout(ok, ms));
  const texte = (e) => (e && (e.innerText || e.textContent)) || '';
  /** Un texte normalisé : sans accents, minuscules, espaces simples. */
  const norm = (t) =>
    String(t || '')
      .normalize('NFD')
      .replace(/\p{M}/gu, '')
      .replace(/[’]/g, "'")
      .replace(/\s+/g, ' ')
      .trim()
      .toLowerCase();
  /** Le libellé d'une action sans ses icônes (« ✔ Récupéré » → « recupere »). */
  const libelle = (e) => norm(texte(e)).replace(/^[^\p{L}\p{N}]+/u, '').trim();
  const encoder = (t) => {
    const o = new TextEncoder().encode(t);
    let b = '';
    for (let i = 0; i < o.length; i++) b += String.fromCharCode(o[i]);
    return btoa(b).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
  };

  const compte = () => document.querySelector(SEL.connecte);
  const estConnecte = () => !!compte();
  /** La zone principale de l'offre (supposé : `main`, sinon le corps de la page). */
  const zone = () => document.querySelector('main, [role="main"]') || document.body;
  /** Hors de l'en-tête et des bandeaux, et loin de l'élément du compte connecté. */
  const horsEntete = (e) => {
    const c = compte();
    return !e.closest(SEL.entete) && !(c && (e.contains(c) || c.contains(e)));
  };
  /** Visible : ni caché, ni `display: none`, ni `visibility: hidden`, ni opacité nulle (sur lui ou un ancêtre), et
   * d'une taille non nulle. */
  const visible = (e) => {
    if (!e || e.hidden || e.closest('[hidden], [aria-hidden="true"]')) return false;
    for (let x = e; x && x.nodeType === 1; x = x.parentElement) {
      let s = null;
      try {
        s = getComputedStyle(x);
      } catch (err) {
        s = null;
      }
      if (s && (s.display === 'none' || s.visibility === 'hidden' || (s.opacity !== '' && Number(s.opacity) === 0))) return false;
    }
    let r = null;
    try {
      r = e.getBoundingClientRect();
    } catch (err) {
      r = null;
    }
    return !!r && r.width > 0 && r.height > 0;
  };
  const actions = () => [...document.querySelectorAll('button, a, [role="button"]')];
  /** Les boutons au libellé EXACT, visibles, dans toute la page (le plus intérieur seulement, si l'un contient
   * l'autre). */
  const cibles = () => {
    const l = actions().filter((e) => LIBELLES.includes(libelle(e)) && visible(e));
    return l.filter((e) => !l.some((x) => x !== e && e.contains(x)));
  };
  const actif = (b) => !b.disabled && b.getAttribute('aria-disabled') !== 'true';

  /** Le bouton et ses ancêtres « jusqu'à la carte » : 8 niveaux au plus, sans dépasser un bloc de plus de 1 500
   * caractères ni englober l'en-tête ou le compte connecté. */
  const carteDe = (b) => {
    const l = [b];
    const c = compte();
    for (let x = b.parentElement, i = 0; x && i < 8 && x !== document.body && x !== document.documentElement; x = x.parentElement, i++) {
      if (texte(x).length > 1500 || x.matches(SEL.entete) || (c && x.contains(c))) break;
      l.push(x);
    }
    return l;
  };
  /** Le BLOC de l'offre autour d'un élément : le plus grand ancêtre de `carteDe`. */
  const blocDe = (e) => {
    const l = carteDe(e);
    return l[l.length - 1];
  };
  /** Une racine interdite ou un prix non nul sur le bouton ou ses ancêtres jusqu'à la carte (textes, aria-label,
   * title). */
  /** Tout ce qu'un élément DIT, morceau par morceau (séparés : « 9,99 EUR » collé à « Obtenir le jeu » reste un prix) :
   * ses textes, et le nom accessible (`aria-label`) et l'infobulle (`title`) de lui-même ET de chacun de ses
   * descendants (un bouton-icône « S'abonner » à côté du bon bouton). */
  const toutCeQuIlDit = (e) => {
    const morceaux = [e.getAttribute('aria-label'), e.getAttribute('title')];
    const w = document.createTreeWalker(e, NodeFilter.SHOW_TEXT | NodeFilter.SHOW_ELEMENT);
    for (let n = w.nextNode(); n; n = w.nextNode()) {
      if (n.nodeType === 3) morceaux.push(n.nodeValue);
      else morceaux.push(n.getAttribute('aria-label'), n.getAttribute('title'));
    }
    return morceaux.map(norm).filter(Boolean).join(' | ');
  };
  /** Rend « » si rien n'est interdit, sinon un identifiant sûr de la cause (numéros seulement) : « r<racine>-n<niveau> »
   * ou « prix-n<niveau> » (niveau 0 = le bouton, 1 = son parent…). */
  const motInterdit = (b) => {
    const l = carteDe(b);
    for (let niv = 0; niv < l.length; niv++) {
      const t = toutCeQuIlDit(l[niv]);
      if (RE_INTERDIT.test(t)) {
        const i = RE_RACINES.findIndex((r) => r.test(t));
        return 'r' + i + '-n' + niv;
      }
      for (const m of t.matchAll(RE_PRIX)) {
        const n = parseFloat(String(m[1] || m[2] || '0').replace(',', '.'));
        if (!(n === 0)) return 'prix-n' + niv;
      }
    }
    return '';
  };

  /** Le BLOC D'ACHAT de la fiche (relevé réel du 21/12 : `[data-a-target="buy-box"]`, qui porte le titre de l'offre,
   * son bouton `buy-box_call-to-action` et, une fois prise, ses marques « Récupéré » et `ClaimState…`) : le seul visible
   * de la zone principale hors en-tête, sinon `null` (règle prudente d'avant : un seul bouton dans toute la page). */
  const blocAchat = () => {
    const l = [...zone().querySelectorAll('[data-a-target="buy-box"]')].filter((e) => visible(e) && horsEntete(e));
    return l.length === 1 ? l[0] : null;
  };
  /** Le bouton du bloc d'achat porte son repère (relevé du 21/12) : `data-a-target="buy-box_call-to-action"`. */
  const estLeBoutonDAchat = (b) => b.getAttribute('data-a-target') === 'buy-box_call-to-action';
  /** Le titre de l'offre : le texte du SEUL grand titre (`h1`) visible de la zone principale, 3 caractères au moins ;
   * sinon « » (aucun titre sûr). */
  const titreOffre = () => {
    const h = [...zone().querySelectorAll('h1')].filter((e) => visible(e) && horsEntete(e));
    const t = h.length === 1 ? norm(texte(h[0])) : '';
    return t.length >= 3 ? t : '';
  };
  /** Dans la fenêtre (au moins un pixel visible sans défiler). */
  const aLEcran = (b) => {
    try {
      const r = b.getBoundingClientRect();
      return r.bottom > 0 && r.right > 0 && r.top < window.innerHeight && r.left < window.innerWidth;
    } catch (e) {
      return false;
    }
  };
  /** La carte PROPRE d'un élément : les niveaux de `carteDe` qui ne contiennent aucun des `autres` (une copie porte le
   * titre dans SA carte, jamais dans un bloc commun à la fiche et à un carrousel). */
  const carteProprede = (e, autres) => carteDe(e).filter((x) => !autres.some((o) => o !== e && x.contains(o)));
  /** La carte propre de `e` contient-elle un élément dont le texte est EXACTEMENT le titre de l'offre (relecture B2 du
   * 21/12 : « Dune » n'est pas « Dune II », « Ark » n'est pas dans « Dark ») ? 500 éléments au plus par niveau. */
  const porteLeTitre = (e, autres, titre) =>
    !!titre && carteProprede(e, autres).some((x) => [x, ...[...x.querySelectorAll('*')].slice(0, 500)].some((y) => norm(texte(y)) === titre));
  /** La même forme : même balise et même repère `data-a-target`, sur le BOUTON lui-même. Les classes ne comptent pas
   * (relevé du 21/12 : la copie de la fiche, hors de l'écran, porte le titre exact mais un autre style). */
  const memeSignature = (a, b) => a.tagName === b.tagName && a.getAttribute('data-a-target') === b.getAttribute('data-a-target');
  /** Mêmes classes (diagnostic seulement). */
  const memesClasses = (a, b) => [...a.classList].sort().join(' ') === [...b.classList].sort().join(' ');
  /** L'examen des boutons trouvés (3 au plus), sans aucun clic : pour chacun, dix vérités, dans cet ordre : dans la
   * zone principale, hors en-tête, actif, sans mot interdit autour, même carte que le premier (toujours vrai pour
   * lui), carte reliée à une AUTRE offre (lien `/claims/` d'un autre nom), à l'écran, carte qui contient le titre de
   * l'offre, même forme (balise, repère du bouton) que le premier ; puis (diagnostic seulement) mêmes classes. */
  const examiner = (l) => {
    const nom = (location.pathname.split('/')[2] || '').toLowerCase();
    const titre = titreOffre();
    const premier = l[0] ? blocDe(l[0]) : null;
    const autreOffre = (b) =>
      carteDe(b).some((x) =>
        [...x.querySelectorAll('a[href*="/claims/"]')].slice(0, 50).some((a) => {
          const m = /\/claims\/([A-Za-z0-9-]{1,200})(?:\/|$)/.exec(a.getAttribute('href') || '');
          return !!m && (!nom || m[1].toLowerCase() !== nom);
        }),
      );
    const avecTitre = (b) => porteLeTitre(b, l, titre);
    return {
      titre: !!titre,
      boutons: l.slice(0, 3).map((b) => [
        zone().contains(b),
        horsEntete(b),
        actif(b),
        !motInterdit(b),
        blocDe(b) === premier || premier.contains(b),
        autreOffre(b),
        aLEcran(b),
        avecTitre(b),
        memeSignature(b, l[0]),
        memesClasses(b, l[0]),
      ]),
    };
  };
  /** LE bouton à cliquer parmi ceux trouvés, ou `null` (refus). Avec un bloc d'achat : le SEUL bouton trouvé dans ce
   * bloc (les cartes d'un carrousel plus bas, `learn-more-card`, même au même titre, ne sont jamais prises : relevé du
   * 21/12). Sans bloc d'achat : un seul bouton dans toute la page, sinon refus. */
  const choisir = (l) => {
    const achat = blocAchat();
    if (achat) {
      const dedans = l.filter((b) => achat.contains(b));
      return dedans.length === 1 && estLeBoutonDAchat(dedans[0]) ? dedans[0] : null;
    }
    return l.length === 1 ? l[0] : null;
  };
  /** Pourquoi aucun bouton n'a été choisi (diagnostic, chiffres et drapeaux seulement, jamais un texte de la page) :
   * « refus-boutons-<n>-a<k|x>-t<0|1> » (a : boutons dans le bloc d'achat, x sans bloc ; t : un titre d'offre sûr
   * trouvé), puis, pour les 3 premiers, « -c » et les dix vérités de `examiner` en 0/1. */
  const diagnosticBoutons = (l) => {
    const n = Math.min(l.length, 9);
    // Jamais atteint en pratique (la lecture relue juste avant exige au moins un bouton) : garde-fou seulement.
    if (!l.length) return 'refus-boutons-0';
    const ex = examiner(l);
    const achat = blocAchat();
    return 'refus-boutons-' + n + '-a' + (achat ? l.filter((b) => achat.contains(b)).length : 'x') + '-t' + (ex.titre ? '1' : '0') + ex.boutons.map((v) => '-c' + v.map((x) => (x ? '1' : '0')).join('')).join('');
  };

  // ───── LE clic : une seule fonction, et le seul appel de clic du script ─────
  /** Jamais deux clics sur le même élément. */
  const DEJA = new WeakSet();
  /** Un seul clic par passage du script. */
  let clicFait = false;
  /** Vrai seulement pendant la demande du cœur (`__frogtendLunaCliquer` avec le bon nonce). */
  let autorise = false;
  /** Rend « » si le clic est fait, sinon la raison du refus. */
  const cliquer = (b) => {
    if (MODE !== 'fiche' || !autorise || clicFait) return 'mode';
    if (!b || DEJA.has(b)) return 'deja';
    const balise = String(b.tagName || '').toLowerCase();
    if (balise !== 'button' && balise !== 'a') return 'balise';
    if (!zone().contains(b)) return 'zone-main';
    if (!horsEntete(b)) return 'zone-entete';
    if (!LIBELLES.includes(libelle(b))) return 'libelle';
    if (!visible(b) || !actif(b)) return 'inactif';
    if (choisir(cibles()) !== b) return 'pas-unique';
    const interdit = motInterdit(b);
    if (interdit) return 'mot-interdit-' + interdit;
    DEJA.add(b);
    clicFait = true;
    b.click();
    return '';
  };

  // ───── La lecture de la fiche (aucun clic) ─────
  /** Les éléments de la zone principale hors en-tête (5 000 au plus) avec leur texte normalisé (400 caractères au plus :
   * les grands blocs sont sautés). Jamais remis : seulement testés ici. */
  const elementsZone = () => {
    const l = [];
    for (const e of [...zone().querySelectorAll('*')].slice(0, 5000)) {
      if (!horsEntete(e)) continue;
      const t = e.textContent || '';
      if (t.length > 400) continue;
      l.push([e, norm(t)]);
    }
    return l;
  };
  /** Les marques « Récupéré » visibles hors en-tête (repère NotificationSuccess, ou un texte « Récupéré » seul), la plus
   * intérieure seulement. */
  const marques = (dans) => {
    const racine = dans || zone();
    const l = [...racine.querySelectorAll(SEL.succes)];
    for (const [e, t] of elementsZone()) if (RE_RECUPERE.test(t.replace(/^[^\p{L}\p{N}]+/u, '').trim())) l.push(e);
    const v = [...new Set(l)].filter((e) => racine.contains(e) && horsEntete(e) && (visible(e) || e.tagName.toLowerCase() === 'svg' || visible(e.parentElement)));
    return v.filter((e) => !v.some((x) => x !== e && e.contains(x)));
  };
  /** Sans bouton : « Récupéré » seulement si la zone porte 1 à 3 marques et que CHACUNE dit le titre de l'offre dans
   * sa carte propre (la fiche répète son bouton, donc sa marque ; une marque d'une autre offre rend la lecture
   * douteuse). Sans titre sûr : « inconnu », jamais un succès supposé (relecture I2 du 21/12). */
  const marquesDeLOffre = () => {
    const m = marques();
    if (m.length < 1 || m.length > 3) return false;
    const titre = titreOffre();
    if (!titre) return false;
    return m.every((x) => porteLeTitre(x, m, titre));
  };
  const suffixe = () => (location.pathname.split('/')[2] || '').split('-').pop().toLowerCase();
  /** Une lecture : { boutique, etat, relie } (des états seulement). La marque « Récupéré » n'est cherchée que DANS LE
   * BLOC du bouton quand il y en a un ; sans bouton, il en faut UNE seule dans la zone (une offre « Récupéré » d'une
   * autre carte de la page rendrait la lecture douteuse : « inconnu »). */
  const lireUneFois = () => {
    const t = elementsZone().map(([, x]) => x);
    const relie = t.some((x) => PREFIXE_EPIC.test(x));
    const epic = relie || t.some((x) => /(^|[^a-z0-9])epic games([^a-z0-9]|$)/.test(x));
    const gog = t.some((x) => /(^|[^a-z0-9])gog(\.com| galaxy)?([^a-z0-9]|$)/.test(x));
    const legacy = t.some((x) => /(^|[^a-z0-9])legacy games([^a-z0-9]|$)/.test(x));
    // Amazon : aucune autre boutique nommée sur la fiche, et l'adresse finit par « -aga » (relevé du 20/12).
    const boutique =
      epic && !gog && !legacy ? 'epic' : gog && !epic && !legacy ? 'gog' : legacy && !epic && !gog ? 'legacy' : !epic && !gog && !legacy && suffixe() === 'aga' ? 'amazon' : 'inconnue';
    const c = cibles();
    const expiree = t.some((x) => RE_EXPIREE.test(x));
    let etat = 'inconnu';
    const achat = blocAchat();
    if (achat) {
      // Le bloc d'achat décide seul (relevé du 21/12) : une marque « Récupéré » dedans = déjà prise (son bouton y reste) ;
      // sinon UN bouton dedans = à récupérer ; ni l'un ni l'autre : expirée si la page le dit, sinon inconnu.
      const dedans = c.filter((b) => achat.contains(b));
      // « Récupéré » : une marque ET un repère `ClaimState…` (relevés de Clem et de The Coma 2B une fois pris) ; une
      // marque seule (une autre coche du bloc) : « inconnu », jamais « déjà pris » à tort ni un clic.
      const pris = !!achat.querySelector('[data-a-target^="ClaimState"]');
      if (marques(achat).length > 0) etat = pris ? 'recupere' : 'inconnu';
      else if (dedans.length === 1 && estLeBoutonDAchat(dedans[0])) etat = 'a_recuperer';
      else if (dedans.length === 0 && expiree) etat = 'expiree';
    } else if (c.length > 0) etat = c.some((b) => marques(blocDe(b)).length > 0) ? 'inconnu' : 'a_recuperer';
    else if (marquesDeLOffre()) etat = 'recupere';
    else if (marques().length === 0 && expiree) etat = 'expiree';
    return { boutique, etat, relie: relie && boutique === 'epic' };
  };
  const dire = (lu) => lu.boutique + '-' + lu.etat + '-' + (lu.relie ? '1' : '0');
  /** Deux lectures IDENTIQUES à 1 s d'écart (relecture I3) ; six essais au plus, sinon « inconnu ». */
  const lireStable = async () => {
    let avant = dire(lireUneFois());
    for (let i = 0; i < 6; i++) {
      await pause(1000);
      const maintenant = dire(lireUneFois());
      if (maintenant === avant) return lireUneFois();
      avant = maintenant;
    }
    const l = lireUneFois();
    return { boutique: l.boutique, etat: 'inconnu', relie: l.relie };
  };
  const boutonConnexion = () => !!document.querySelector(SEL.connexion) || actions().some((b) => /^(se connecter|s'identifier|sign in|log in)$/.test(libelle(b)));
  /** Attend que la fiche se dessine (20 s au plus) : un bouton, la marque « Récupéré », une offre terminée, ou la
   * connexion demandée. */
  const attendreFiche = async () => {
    for (let i = 0; i < 40; i++) {
      if (!estConnecte() && boutonConnexion()) return;
      const lu = lireUneFois();
      if (lu.etat !== 'inconnu' && lu.boutique !== 'inconnue') return;
      await pause(500);
    }
  };

  // ───── Le relevé d'après le clic (des nombres et des identifiants seulement) ─────
  const identifiant = (x) => /^[A-Za-z0-9_-]{1,60}$/.test(String(x || ''));
  const compter = () => ({
    champs: [...zone().querySelectorAll(SEL.champ)].filter((e) => visible(e) && horsEntete(e)).length,
    dialogues: [...document.querySelectorAll(SEL.dialogue)].filter(visible).length,
  });
  /** La signature du bouton cliqué (relevée AVANT le clic) : ses repères data-a-target et ses classes, et ceux de ses
   * 3 ancêtres (relecture I5 : de quoi l'exiger après le premier essai). */
  const signature = (b) => {
    const l = [b];
    for (let x = b.parentElement, i = 0; x && i < 3; x = x.parentElement, i++) l.push(x);
    return {
      balise: String(b.tagName || '').toLowerCase() === 'a' ? 'a' : 'button',
      reperes: [...new Set(l.map((e) => e.getAttribute('data-a-target')).filter(identifiant))].slice(0, 8),
      classes: [...new Set(l.flatMap((e) => [...(e.classList || [])]).filter(identifiant))].slice(0, 16),
    };
  };
  const plafond = (n) => Math.min(100000, n);
  /** Le relevé : la marque « Récupéré » est cherchée dans le BLOC du bouton relevé avant le clic (`bloc`), sinon (page
   * changée) il en faut une seule dans la zone. */
  /** La page de remerciement de Luna après une récupération (relevé réel du 21/12 : le bloc d'achat est remplacé par
   * `thank-you_header-image`, `detail-page-thank-you-summary-item-title`…) : ses repères visibles, hors en-tête. */
  const merci = () => [...zone().querySelectorAll('[data-a-target^="thank-you"], [data-a-target^="detail-page-thank-you"]')].filter((e) => horsEntete(e) && (visible(e) || visible(e.parentElement))).length;
  const releve = (avant, sig, bloc, marquesAvant, merciAvant) => {
    const apres = compter();
    const z = zone();
    // Le succès : une marque « Récupéré » APPARUE dans la carte propre du bouton cliqué (plus qu'avant le clic ; une
    // marque déjà là, d'une autre offre, ne prouve rien : relecture R1 du 21/12). Page changée (mode relevé) : JAMAIS
    // un succès (la carte du bouton n'existe plus) ; le résultat sera « étape inconnue », à vérifier dans la boutique.
    // Ou la page de remerciement APPARUE après le clic (elle n'était pas là avant) : Luna remplace alors le bloc d'achat.
    const succes = (!!bloc && bloc.isConnected && marques(bloc).length > (marquesAvant || 0)) || (merciAvant === 0 && merci() > 0);
    return {
      cibles: plafond(cibles().length),
      boutons: plafond(actions().filter(visible).length),
      champs_avant: plafond(avant.champs),
      champs: plafond(apres.champs),
      dialogues_avant: plafond(avant.dialogues),
      dialogues: plafond(apres.dialogues),
      iframes: plafond(document.querySelectorAll('iframe').length),
      formulaires: plafond(z.querySelectorAll('form').length),
      succes,
      bouton_balise: sig.balise,
      bouton_reperes: sig.reperes,
      bouton_classes: sig.classes,
      reperes: [...new Set([...z.querySelectorAll('[data-a-target]')].filter(horsEntete).map((e) => e.getAttribute('data-a-target')).filter(identifiant))].slice(0, 40),
    };
  };

  // ───── Mode « relevé » : la page a changé après le clic ─────
  if (MODE === 'releve') {
    (async () => {
      try {
        await pause(4000);
        // Rien n'est connu d'avant : tout champ ou boîte compte comme nouveau (prudence).
        remettre('luna-action-releve', encoder(JSON.stringify(releve({ champs: 0, dialogues: 0 }, { balise: '', reperes: [], classes: [] }, null))));
      } catch (e) {
        absent('erreur-script');
      }
    })();
    return;
  }

  // ───── Mode « fiche » : la demande de clic du cœur, posée NON MODIFIABLE et exigeant le nonce ─────
  if (MODE === 'fiche') {
    let demande = false;
    const demanderClic = (n) => {
      if (n !== NONCE || demande) return;
      demande = true;
      try {
        // Le script revérifie lui-même ce que le cœur a décidé : Amazon, ou Epic relié, et à récupérer.
        const lu = lireUneFois();
        if (!(lu.etat === 'a_recuperer' && (lu.boutique === 'amazon' || (lu.boutique === 'epic' && lu.relie)))) return absent('refus-conditions');
        const l = cibles();
        const b = choisir(l);
        if (!b) return absent(diagnosticBoutons(l));
        const avant = compter();
        const sig = signature(b);
        // La carte PROPRE du bouton (sans autre copie) : c'est là que « Récupéré » doit apparaître.
        const achat = blocAchat();
        const propre = carteProprede(b, l);
        const bloc = achat && achat.contains(b) ? achat : propre[propre.length - 1];
        const marquesAvant = bloc ? marques(bloc).length : 0;
        const merciAvant = merci();
        autorise = true;
        const refus = cliquer(b);
        autorise = false;
        if (refus) return absent('refus-' + refus);
        remettre('luna-action-clique', '1');
        (async () => {
          await pause(5000);
          remettre('luna-action-releve', encoder(JSON.stringify(releve(avant, sig, bloc, marquesAvant, merciAvant))));
        })();
      } catch (e) {
        autorise = false;
        absent('erreur-script');
      }
    };
    try {
      Object.defineProperty(window, '__frogtendLunaCliquer', { value: demanderClic, writable: false, configurable: false, enumerable: false });
    } catch (e) {
      // La page a déjà posé ce nom : on s'arrête sans rien lire (le cœur ne demandera jamais de clic).
      return absent('cliquer-deja-pose');
    }
    if (window.__frogtendLunaCliquer !== demanderClic) return absent('cliquer-deja-pose');
  }

  // ───── Lecture (mode « fiche ») ou contrôle (mode « contrôle ») ─────
  (async () => {
    try {
      await pause(300);
      await attendreFiche();
      if (!estConnecte() && boutonConnexion()) return absent('deconnecte');
      const lu = await lireStable();
      remettre(MODE === 'fiche' ? 'luna-action-etat' : 'luna-action-controle', dire(lu));
    } catch (e) {
      absent('erreur-script');
    }
  })();
})();
