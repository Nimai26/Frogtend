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

  /** Pourquoi il n'y a pas UN seul bouton (diagnostic, chiffres et drapeaux seulement, jamais un texte de la page) :
   * « refus-boutons-<n> » suivi, pour les 3 premiers, de « -c » et six drapeaux 0/1 : dans la zone principale, hors
   * en-tête, actif, sans mot interdit autour, même carte que le premier (toujours 1 pour lui), carte reliée à une
   * AUTRE offre (lien `/claims/` d'un autre nom). Aucun clic ici. */
  const diagnosticBoutons = (l) => {
    const n = Math.min(l.length, 9);
    // Jamais atteint en pratique (la lecture relue juste avant exige au moins un bouton) : garde-fou seulement.
    if (!l.length) return 'refus-boutons-0';
    const nom = (location.pathname.split('/')[2] || '').toLowerCase();
    const premier = blocDe(l[0]);
    const autreOffre = (b) =>
      carteDe(b).some((x) =>
        [...x.querySelectorAll('a[href*="/claims/"]')].slice(0, 50).some((a) => {
          const m = /\/claims\/([A-Za-z0-9-]{1,200})(?:\/|$)/.exec(a.getAttribute('href') || '');
          return !!m && m[1].toLowerCase() !== nom;
        }),
      );
    const d = (v) => (v ? '1' : '0');
    const parties = l.slice(0, 3).map((b) => '-c' + d(zone().contains(b)) + d(horsEntete(b)) + d(actif(b)) + d(!motInterdit(b)) + d(blocDe(b) === premier || premier.contains(b)) + d(autreOffre(b)));
    return 'refus-boutons-' + n + parties.join('');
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
    const l = cibles();
    if (l.length !== 1 || l[0] !== b) return 'pas-unique';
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
    if (c.length > 0) etat = c.some((b) => marques(blocDe(b)).length > 0) ? 'inconnu' : 'a_recuperer';
    else if (marques().length === 1) etat = 'recupere';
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
  const releve = (avant, sig, bloc) => {
    const apres = compter();
    const z = zone();
    const succes = bloc && bloc.isConnected ? marques(bloc).length > 0 : marques().length === 1;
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
        if (l.length !== 1) return absent(diagnosticBoutons(l));
        const b = l[0];
        const avant = compter();
        const sig = signature(b);
        const bloc = blocDe(b);
        autorise = true;
        const refus = cliquer(b);
        autorise = false;
        if (refus) return absent('refus-' + refus);
        remettre('luna-action-clique', '1');
        (async () => {
          await pause(5000);
          remettre('luna-action-releve', encoder(JSON.stringify(releve(avant, sig, bloc))));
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
