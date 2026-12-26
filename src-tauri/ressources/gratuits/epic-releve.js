// Frogtend — RELEVÉ SANS CLIC de la page « Confirmez votre compte » d'Epic (0.281.0, décision de Seb du 26/12).
// But : connaître la VRAIE page (adresse, bouton « Continuer », défis) avant de coder le clic automatique (0.282.0).
// Ce script ne fait que REGARDER : il ne clique sur rien, ne tape rien, ne donne le focus à rien, n'envoie aucun
// événement, ne lit ni les cookies ni le stockage de la page, ni aucun texte de la page (nom ou adresse du compte) :
// seul le libellé des boutons est COMPARÉ à « continue » / « continuer », puis oublié.
// Il rend UNE ligne par le TITRE de la page, faite de codes d'une liste fermée et de nombres :
// « FROGTEND-RELEVE:{"h":…,"c":…,"pl":…,"q":…,"b":…,"r":[…],"d":[…],"l":…,"s":…} » (le cœur la relit et refuse tout
// code hors de ses listes).
(function () {
  if (window.__frogtendReleve) return;
  window.__frogtendReleve = true;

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

  // Visible : ni caché, ni « display: none », ni « visibility: hidden » (la règle d'epic.js).
  const visible = (e) => {
    for (let n = e; n && n.nodeType === 1; n = n.parentElement) {
      if (n.hidden) return false;
      const s = window.getComputedStyle(n);
      if (s.display === 'none' || s.visibility === 'hidden') return false;
    }
    return true;
  };

  // Le SEUL texte lu : le libellé d'un bouton, réduit, comparé à la liste, jamais gardé ni rendu.
  const LIBELLES = ['continue', 'continuer'];
  const libelleAttendu = (b) => LIBELLES.includes(String(b.textContent || '').replace(/\s+/g, ' ').trim().toLowerCase());

  // Les boutons « Continuer » visibles (document principal seulement, jamais un lien ni un cadre).
  const boutons = () => [...document.querySelectorAll('button, [role="button"]')].filter((b) => b.tagName !== 'A' && visible(b) && libelleAttendu(b));

  // Les repères stables PRÉSENTS sur ces boutons (des booléens : jamais la valeur d'un attribut).
  const reperes = (l) => {
    const r = [];
    if (l.some((b) => !!b.getAttribute('id'))) r.push('id');
    if (l.some((b) => !!b.getAttribute('data-testid'))) r.push('testid');
    if (l.some((b) => String(b.getAttribute('type') || '').toLowerCase() === 'submit')) r.push('submit');
    if (l.some((b) => b.hasAttribute('disabled') || b.getAttribute('aria-disabled') === 'true')) r.push('desactive');
    return r;
  };

  const vus = (sel) => [...document.querySelectorAll(sel)].filter(visible);
  // Les défis présents (liste fermée). Les champs sont repérés par leurs attributs, jamais par leur contenu.
  const defis = () => {
    const d = [];
    if (vus('iframe[src*="hcaptcha"], .h-captcha, .h_captcha_challenge').length) d.push('hcaptcha');
    if (vus('iframe[src*="arkoselabs"], iframe[src*="funcaptcha"]').length) d.push('arkose');
    if (vus('iframe[src*="challenges.cloudflare.com"], #challenge-form, #cf-challenge-running').length) d.push('cloudflare');
    if (vus('input[type="password"]').length) d.push('mdp');
    if (vus('input[autocomplete="one-time-code"]').length || vus('input[inputmode="numeric"]').length >= 2) d.push('code');
    if (vus('input[type="email"], input[autocomplete="email"], input[autocomplete="username"]').length) d.push('email');
    return d;
  };

  const langue = () => {
    const l = String(document.documentElement.getAttribute('lang') || '').toLowerCase();
    if (l === 'fr' || l.startsWith('fr-')) return 'fr';
    if (l === 'en' || l.startsWith('en-')) return 'en';
    return 'autre';
  };

  const rendre = (stable) => {
    const l = boutons();
    const { c, pl } = chemin();
    const r = { h: hote(), c, pl, q: !!location.search, b: Math.min(l.length, 9), r: reperes(l), d: defis(), l: langue(), s: stable };
    document.title = 'FROGTEND-RELEVE:' + JSON.stringify(r);
  };

  // La page se remplit en plusieurs fois : on attend 800 ms sans aucun changement, 20 s au plus.
  let fini = false;
  let calme = null;
  const finir = (stable) => {
    if (fini) return;
    fini = true;
    if (calme) clearTimeout(calme);
    observateur.disconnect();
    rendre(stable);
  };
  const relancer = () => {
    if (calme) clearTimeout(calme);
    calme = setTimeout(() => finir(true), 800);
  };
  const observateur = new MutationObserver(relancer);
  observateur.observe(document.documentElement, { childList: true, subtree: true, attributes: true });
  relancer();
  setTimeout(() => finir(false), 20000);
})();
