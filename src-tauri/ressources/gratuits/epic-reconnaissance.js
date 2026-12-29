// Frogtend — RECONNAISSANCE de la page « choix de compte » d'Epic (0.282.0, décision de Seb du 27/12).
// Ce fichier est le DÉBUT commun de trois scripts : le cœur le colle devant epic-releve.js (le relevé, qui ne fait que
// regarder), devant epic-clic.js (le clic sur la carte, injecté seulement en phase « clic ») et, 0.285.0, devant
// epic-connexion.js (le clic « Sign in » de la boutique, seulement si la carte n'a pas suffi) par concat! dans
// epic_confirmation.rs. Chacun forme UNE fonction (ouverte ici, fermée à la fin de l'autre fichier) : rien n'est
// déclaré dans la page elle-même.
// AUCUN texte de la page n'est lu ici : ni contenu textuel des nœuds, ni texte rendu, ni valeur, ni attribut libre (ni
// adresse de lien, ni libellé d'accessibilité). Les libellés FIXES (le titre, « Utiliser un autre compte », « Gérer les comptes », « Continuer ») sont
// reconnus par des XPath CONSTANTS : le moteur du navigateur compare lui-même, et le script ne reçoit que des nœuds.
// La carte du compte est reconnue par sa FORME (sa place entre le titre et « Utiliser un autre compte »), jamais par
// son texte (le nom et l'adresse du compte ne sont jamais lus).
(function () {
  'use strict';

  // Les capitales vers les minuscules (« UTILISER UN AUTRE COMPTE » est sans doute en capitales par CSS : la casse du
  // DOM n'est pas connue). Dans NET, la première chaîne du translate intérieur est une ESPACE INSÉCABLE (U+00A0, écrite
  // telle quelle) : elle devient une espace ordinaire.
  const MAJ = 'ABCDEFGHIJKLMNOPQRSTUVWXYZÀÂÄÇÉÈÊËÎÏÔÖÙÛÜŸ';
  const MIN = 'abcdefghijklmnopqrstuvwxyzàâäçéèêëîïôöùûüÿ';
  const NET = "normalize-space(translate(translate(., ' ', ' '), '" + MAJ + "', '" + MIN + "'))";
  const CLIQUABLE = "*[self::button or self::a or @role='button' or @role='link']";
  // Les titres en ÉGALITÉ (liste fermée) : « Ravis de vous retrouver » vu chez Seb ; « Welcome back » non vérifié.
  const X_TITRE_FR = '//h1[' + NET + "='ravis de vous retrouver']";
  const X_TITRE_EN = '//h1[' + NET + "='welcome back']";
  const X_AUTRE = '//' + CLIQUABLE + '[' + NET + "='utiliser un autre compte' or " + NET + "='use another account']";
  const X_GERER = '//' + CLIQUABLE + '[' + NET + "='gérer les comptes' or " + NET + "='manage accounts']";
  // « Continuer » (la page « switch-account » des sources libres, jamais vue chez Seb) : relevé, jamais cliqué. 0.284.0
  // (relecture de sécurité I1 c) : TOUT cliquable dont le libellé normalisé COMMENCE par « continu » (« Continuer → »,
  // « Continuer en tant que… », « Continue ») ; le moteur compare lui-même, aucun texte n'est lu. Les boutons d'envoi
  // du conteneur s'y ajoutent (dans reconnaitre).
  const X_CONTINUER = '//' + CLIQUABLE + '[starts-with(' + NET + ", 'continu')]";
  // 0.285.0 (Seb 29/12) : « Sign in » de la boutique, cliqué UNE fois seulement si le clic sur la carte n'a pas suffi
  // (epic-connexion.js) ; en ÉGALITÉ, comme les autres libellés.
  const X_SE_CONNECTER = '//' + CLIQUABLE + '[' + NET + "='sign in' or " + NET + "='se connecter']";
  // 0.285.0 (relecture m1) : la MÊME égalité, relative, pour l'intérieur d'une racine fantôme OUVERTE (l'en-tête
  // <egs-navigation> de la boutique en a peut-être une) : évaluée avec chaque enfant de la racine comme contexte.
  const X_SE_CONNECTER_OMBRE = 'descendant-or-self::' + CLIQUABLE + '[' + NET + "='sign in' or " + NET + "='se connecter']";

  // Les nœuds d'un XPath CONSTANT (jamais construit avec une donnée de la page), dans l'ordre du document ; le contexte
  // est le document, ou (0.285.0) un ÉLÉMENT d'une racine fantôme ouverte (jamais une donnée).
  const noeuds = (x, contexte = document) => {
    const r = document.evaluate(x, contexte, null, XPathResult.ORDERED_NODE_SNAPSHOT_TYPE, null);
    const l = [];
    for (let i = 0; i < r.snapshotLength; i++) l.push(r.snapshotItem(i));
    return l;
  };

  // L'hôte, en liste fermée (égalité stricte, jamais un suffixe approché).
  const hote = () => {
    const h = String(location.hostname || '').toLowerCase();
    if (h === 'www.epicgames.com') return 'www';
    if (h === 'store.epicgames.com') return 'store';
    if (h === 'epicgames.com' || h.endsWith('.epicgames.com')) return 'epic';
    return 'autre';
  };

  // Le chemin, en liste fermée de formes ; un préfixe de langue (« /fr/ », « /en-US/ ») est noté à part (jamais « /id/ »,
  // qui est le début du chemin de connexion d'Epic).
  const PREFIXE = /^\/(?!id\/)[a-z]{2}(?:-[a-z]{2})?(?=\/)/;
  const chemin = () => {
    let p = String(location.pathname || '/').toLowerCase();
    const prefixe = PREFIXE.test(p);
    if (prefixe) p = p.replace(PREFIXE, '');
    if (p.length > 1 && p.endsWith('/')) p = p.slice(0, -1);
    let c = 'autre';
    if (p === '/id/login') c = 'id_login';
    else if (p === '/id/login/switch-account') c = 'id_login_switch_account';
    else if (p === '/id/login/mfa' || p.startsWith('/id/login/mfa/')) c = 'id_login_mfa';
    else if (p === '/id' || p.startsWith('/id/')) c = 'id_autre';
    return { c, pl: prefixe };
  };

  const langue = () => {
    const l = String(document.documentElement.getAttribute('lang') || '').toLowerCase();
    if (l === 'fr' || l.startsWith('fr-')) return 'fr';
    if (l === 'en' || l.startsWith('en-')) return 'en';
    return 'autre';
  };

  // Visible : ni caché, ni « display: none », ni « visibility: hidden » (la règle d'epic.js). Aucune règle de TAILLE :
  // elle serait invérifiable dans les tests (jsdom ne calcule pas la mise en page).
  const visible = (e) => {
    for (let n = e; n && n.nodeType === 1; n = n.parentElement) {
      if (n.hidden) return false;
      const s = window.getComputedStyle(n);
      if (s.display === 'none' || s.visibility === 'hidden') return false;
    }
    return true;
  };
  const vus = (sel) => [...document.querySelectorAll(sel)].filter(visible);

  // Les défis présents (liste fermée). Les champs sont repérés par leurs attributs, jamais par leur contenu.
  const SAISIE = 'input:not([type]), input[type="text"], input[type="search"], input[type="tel"], input[type="number"], input[type="url"], textarea';
  const defis = () => {
    const d = [];
    if (vus('iframe[src*="hcaptcha"], .h-captcha, .h_captcha_challenge').length) d.push('hcaptcha');
    if (vus('iframe[src*="arkoselabs"], iframe[src*="funcaptcha"]').length) d.push('arkose');
    if (vus('iframe[src*="challenges.cloudflare.com"], #challenge-form, #cf-challenge-running').length) d.push('cloudflare');
    if (vus('input[type="password"]').length) d.push('mdp');
    if (vus('input[autocomplete="one-time-code"]').length || vus('input[inputmode="numeric"]').length >= 2) d.push('code');
    if (vus('input[type="email"], input[autocomplete="email"], input[autocomplete="username"]').length) d.push('email');
    // Talon, le défi d'Epic qui enveloppe hCaptcha (cadres « talon_frame_… » ; d'après les sources libres, non vérifié).
    if (vus('iframe[id^="talon_frame"], iframe[src*="talon"]').length) d.push('talon');
    // Tout autre champ de saisie : la page demande quelque chose à taper, Frogtend n'y touche pas.
    if (vus(SAISIE).length) d.push('saisie');
    return d;
  };

  // Le plus petit ancêtre commun du titre et de « Utiliser un autre compte » (8 niveaux au plus, jamais body ni html) :
  // le bandeau de cookies, l'en-tête et le pied de page restent dehors.
  const conteneurDe = (titre, autre) => {
    let n = titre.parentElement;
    for (let i = 0; n && i < 8; i++) {
      if (n === document.body || n === document.documentElement) return null;
      if (n.contains(autre)) return n;
      n = n.parentElement;
    }
    return null;
  };

  const suit = (a, b) => !!(a.compareDocumentPosition(b) & Node.DOCUMENT_POSITION_FOLLOWING);
  const mele = (e, n) => e === n || e.contains(n) || n.contains(e);
  // Une carte saine : ni champ dedans, ni dans un formulaire qui en a, ni désactivée.
  const CHAMPS = 'input, select, textarea';
  const saine = (e) => {
    if (e.querySelector(CHAMPS)) return false;
    const f = e.closest('form');
    if (f && f.querySelector(CHAMPS)) return false;
    return !e.hasAttribute('disabled') && e.getAttribute('aria-disabled') !== 'true';
  };
  // 0.285.0 : un élément CLIQUABLE, sous toutes ses formes : bouton, lien avec adresse, rôle bouton ou lien, tabindex
  // écrit et positif ou nul, gestionnaire écrit en attribut (sa PRÉSENCE seulement : la seule fois où le mot anglais du
  // clic apparaît dans la reconnaissance, une chaîne, épinglée par les tests).
  const CLIQUABLES = 'button, a[href], [role="button"], [role="link"]';
  const ecouteEnAttribut = (e) => e.hasAttribute('onclick');
  const estCliquable = (e) => e.matches(CLIQUABLES) || (e.hasAttribute('tabindex') && e.tabIndex >= 0) || ecouteEnAttribut(e);
  // 0.285.0 : la FORME de la carte, celle RELEVÉE chez Seb le 29/12 (stricte : mieux vaut ne pas cliquer si Epic change
  // que cliquer un intrus). Un bouton, ou un élément de rôle bouton qui prend le focus (tabindex ≥ 0) ; jamais un bouton
  // d'envoi ; exactement 3 enfants éléments (avatar, bloc nom + adresse, chevron) ; le DERNIER contient le chevron (une
  // image ou un svg) ; l'un des deux premiers a au moins 2 éléments dedans (le bloc nom + adresse), hors tracés d'un svg ;
  // et RIEN de cliquable ni aucun champ à l'intérieur. Tout se lit en éléments, rôles et présences, jamais en texte.
  const ENFANTS_CARTE = 3;
  const BLOC_MIN = 2;
  const CHEVRON = 'img, svg';
  const elementsDans = (n) => [...n.querySelectorAll('*')].filter((x) => !x.parentElement.closest('svg'));
  const forme = (e) => {
    const base = e.localName === 'button' || (e.matches('[role="button"]') && e.hasAttribute('tabindex') && e.tabIndex >= 0);
    if (!base || e.matches('[type="submit" i]')) return false;
    const enfants = [...e.children];
    if (enfants.length !== ENFANTS_CARTE) return false;
    if (!enfants.at(-1).querySelector(CHEVRON)) return false;
    if (!enfants.slice(0, 2).some((n) => elementsDans(n).length >= BLOC_MIN)) return false;
    return !e.querySelector(CHAMPS) && ![...e.querySelectorAll('*')].some(estCliquable);
  };

  // Ce que la page montre, en NŒUDS (jamais en texte) : le titre et sa langue, « autre compte », « gérer », le
  // conteneur, les cartes (les cliquables du conteneur placés ENTRE le titre et « autre compte », hors « autre compte »,
  // « gérer » et la politique de confidentialité, inclusions comprises), les défis, les boutons « Continuer ».
  const reconnaitre = () => {
    const fr = noeuds(X_TITRE_FR).filter(visible);
    const en = noeuds(X_TITRE_EN).filter(visible);
    // Relecture M3 : exactement UN titre visible (deux titres, même dans deux langues : la page n'est pas celle vue chez
    // Seb).
    const unSeul = fr.length + en.length === 1;
    const t = unSeul ? (fr.length ? 'fr' : 'en') : 'aucun';
    const titre = unSeul ? (fr.length ? fr : en).at(0) : null;
    const autres = noeuds(X_AUTRE).filter(visible);
    const gerer = noeuds(X_GERER).filter(visible);
    const autre = autres.length === 1 ? autres.at(0) : null;
    const conteneur = titre && autre ? conteneurDe(titre, autre) : null;
    const continuer = noeuds(X_CONTINUER).filter(visible);
    // Relecture I1 c : tout bouton d'envoi (attribut type="submit" écrit) du conteneur compte comme un « Continuer », sauf
    // « autre compte » et « gérer » eux-mêmes (déjà reconnus, jamais cliqués).
    if (conteneur) {
      for (const e of conteneur.querySelectorAll('[type="submit" i]')) {
        if (visible(e) && !continuer.includes(e) && !mele(e, autre) && !gerer.some((g) => mele(e, g))) continuer.push(e);
      }
    }
    // 0.285.0 (unicité) : TOUS les cliquables visibles placés entre le titre et « autre compte », hors « autre compte » et
    // « gérer » eux-mêmes (et leur intérieur) ; un cliquable qui les ENVELOPPE compte. La carte n'est cliquée que si elle
    // est le SEUL.
    let cliquables = [];
    if (conteneur) {
      const exclus = [autre, ...gerer];
      cliquables = [...conteneur.querySelectorAll('*')].filter(
        (e) => estCliquable(e) && visible(e) && !exclus.some((x) => x === e || x.contains(e)) && suit(titre, e) && suit(e, autre),
      );
    }
    const retenues = cliquables.filter(
      (e) => !mele(e, autre) && !gerer.some((g) => mele(e, g)) && !continuer.some((c) => mele(e, c)) && !e.matches('a[href*="privacy" i]') && saine(e) && forme(e),
    );
    return { t, titre, autres, autre, gerer, conteneur, cartes: retenues, cliquables, defis: defis(), continuer };
  };

  // La balise de la carte (code) et ses repères (présence seulement : jamais une valeur).
  const baliseCarte = (p) => {
    if (p.cartes.length !== 1) return 'aucune';
    const c = p.cartes.at(0);
    if (c.tagName === 'BUTTON') return 'button';
    if (c.tagName === 'A') return 'a';
    return 'role';
  };
  const reperesCarte = (p) => {
    const r = [];
    if (p.cartes.length !== 1) return r;
    const c = p.cartes.at(0);
    if (c.querySelector('svg')) r.push('svg');
    if (c.querySelector('img')) r.push('img');
    if (c.hasAttribute('id')) r.push('id');
    if (c.hasAttribute('data-testid')) r.push('testid');
    // 0.285.0 : le chevron au DERNIER enfant (toujours vrai pour une carte retenue : revérifié par le cœur).
    if (c.lastElementChild && c.lastElementChild.querySelector(CHEVRON)) r.push('chevron');
    return r;
  };

  // Les codes de la page (listes fermées et nombres plafonnés à 9).
  const codesDe = (p) => {
    const { c, pl } = chemin();
    return {
      h: hote(),
      c,
      pl,
      t: p.t,
      k: Math.min(p.cartes.length, 9),
      u: Math.min(p.cliquables.length, 9),
      a: Math.min(p.autres.length, 9),
      g: p.gerer.length > 0,
      cn: !!p.conteneur,
      ct: baliseCarte(p),
      cr: reperesCarte(p),
    };
  };

  // La signature d'une page (codes seulement) : le clic refuse si elle a changé depuis le relevé.
  const signature = (p) => JSON.stringify(codesDe(p));
