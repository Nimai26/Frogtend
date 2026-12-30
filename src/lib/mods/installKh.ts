// 📦 Contrat 1.79 B et C : poser ou retirer un patch de Kingdom Hearts (par KHPCPatchManager) ou un script `.lua` (par
// LuaBackend) gardés par Firehouse — au bureau comme au canapé, avec les fenêtres maison. Rien ne se pose tant que
// Firehouse ne sert pas l'outil : la préparation du cœur répond alors « fermé » sans même lire le plan. Dans l'ordre :
// la préparation (le plan relu, la place, la langue, l'état des fichiers d'origine) ; la langue demandée une fois
// (gardée pour ce PC) ; la vérification des fichiers par la boutique quand elle est due (affichée dans la ligne du mod,
// jamais forcée) ; le risque du jeu ; l'ACCORD CHIFFRÉ (téléchargement et sa durée au débit mesuré, place du jeu et de
// la garde, durée de l'outil, avertissements) ; puis l'abri des parties et la pose, dans une fenêtre d'attente :
// la progression du téléchargement (octets, débit, temps restant) et « Annuler » ; pendant l'appel de l'outil, plus
// d'annulation (dit, avec la durée maximale). Jamais un faux pourcentage, jamais de retour de pose pour un mod local.
import { api, type AFaireKhPc, type ModLocalPc, type ResultatKhPc, type RetraitKhPc } from '$lib/api';
import { attente, choisir, confirmer, informer, toast } from '$lib/dialogues/fenetres.svelte';
import { motifDuRefus } from '$lib/dialogues/messages';
import { etat } from '$lib/etat.svelte';
import { debitConnu, tele } from '$lib/ludotheque/telechargements.svelte';
import { avecAbriAvant } from '$lib/parties/abriAvant';
import { aDesEmplacements } from '$lib/parties/parties';
import { COMPARAISON_EN_COURS, libelleLangue, QUESTION_LANGUE, RECONNUS_PAR_FIREHOUSE, TEXTE_REPLI, TROP_TARD_POUR_ANNULER, texteAccordKh, texteAccordRetrait, texteAttenteKh, texteSansAnnulation } from './modsLocaux';
import { accordModSteam } from './cheatengine';
import { citer } from './modsNexus';
import { avecProgres } from './progres.svelte';

/** Ce que rend un geste KH : posé, une vérification à faire (montrée dans la ligne du mod), ou rien (annulé, refusé). */
export type IssueKh = { fait: true; a_activer: string | null } | { fait: false; a_faire?: Extract<AFaireKhPc, { quoi: 'integrite' | 'version_changee' }>; echec?: ResultatKhPc };

/** Le travail long d'un geste KH dans une fenêtre d'attente : la progression du téléchargement et « Annuler » (qui
 * prévient le cœur, `arret`) ; dès que l'outil travaille, l'annulation n'est plus possible et c'est dit. */
async function avecAttenteKh<T>(id: number, nom: string, retrait: boolean, duree: { min: number; max: number } | null, total: number, travail: (suivi: number) => Promise<T>): Promise<T> {
  let suivi = 0;
  let outil = total <= 0;
  const titre = texteAttenteKh(nom, retrait);
  const sansAnnulation = texteSansAnnulation(duree);
  const fen = attente(titre, {
    message: outil ? sansAnnulation : 'Téléchargement depuis Firehouse…',
    surAnnuler: () => {
      // Trop tard (l'outil travaille, ou le cœur n'a plus de téléchargement à arrêter) : rien ne s'interrompt, dit.
      const tropTard = () => {
        fen.retablir();
        fen.maj(undefined, `${TROP_TARD_POUR_ANNULER} ${sansAnnulation}`);
      };
      if (outil || !suivi) {
        tropTard();
        return;
      }
      void api
        .modsPcKhAnnuler(id, suivi, etat.profilOuvert?.id ?? null)
        .catch(() => false)
        .then((prevenu) => {
          if (!prevenu) tropTard();
        });
    },
  });
  try {
    return await avecProgres(
      titre,
      false,
      (s) => {
        suivi = s;
        return travail(s);
      },
      total > 0 ? { etape: 'telechargement', total } : undefined,
      (p) => {
        if (p.etape !== 'telechargement') outil = true;
      },
      (_m, e) => fen.maj(undefined, outil ? sansAnnulation : [e?.etape, e?.chiffres].filter(Boolean).join(' · ') || 'Téléchargement depuis Firehouse…'),
    );
  } finally {
    fen.fermer();
  }
}

/** 📦 Installe un patch KH ou un script (accord chiffré d'abord). */
export async function installerModKh(id: number, domaine: string, m: ModLocalPc): Promise<IssueKh> {
  const titre = `📦 ${citer(m.nom)}`;
  const profil = etat.profilOuvert?.id ?? null;
  const boutique = tele.jeux[id]?.installation?.boutique?.source ?? null;
  try {
    let p = await api.modsPcKhPreparer(id, domaine, m.mod_local, profil);
    // Les deux langues conviennent : la question est posée une fois (gardée pour ce PC), puis tout est relu.
    if (p.etat === 'pret' && p.a_faire.quoi === 'langue') {
      const langue = await choisir(
        '🌐 Quelle langue de fichiers ?',
        p.a_faire.langues.map((l, j) => ({ valeur: l, libelle: libelleLangue(l), premier: j === 0 })),
        QUESTION_LANGUE,
      );
      if (langue === null) return { fait: false };
      await api.modsPcKhLangue(id, domaine, m.mod_local, langue, profil);
      p = await api.modsPcKhPreparer(id, domaine, m.mod_local, profil);
      if (p.etat === 'pret' && p.a_faire.quoi === 'langue') {
        await informer(titre, 'La langue des fichiers n’a pas pu être retenue. Rien n’est installé.');
        return { fait: false };
      }
    }
    if (p.etat === 'ferme') {
      await informer(titre, p.message);
      return { fait: false };
    }
    // Besoin 96 : un jeu Steam dont les fichiers d'origine valent les empreintes connues de Firehouse n'a pas besoin de
    // la vérification (le cœur la note, liée à ces empreintes) ; sinon, rien de changé.
    if ((p.a_faire.quoi === 'integrite' || p.a_faire.quoi === 'version_changee') && p.a_faire.steam_appid && (await reconnusParFirehouse(id, domaine, m.mod_local, profil))) {
      toast(RECONNUS_PAR_FIREHOUSE);
      p = await api.modsPcKhPreparer(id, domaine, m.mod_local, profil);
      if (p.etat === 'ferme') {
        await informer(titre, p.message);
        return { fait: false };
      }
    }
    // La vérification des fichiers d'origine est due : elle s'affiche dans la ligne du mod, rien n'est copié ni lancé.
    if (p.a_faire.quoi === 'integrite' || p.a_faire.quoi === 'version_changee') return { fait: false, a_faire: p.a_faire };
    if (p.a_faire.quoi === 'langue') return { fait: false };
    const a = await accordModSteam(id, !!boutique, domaine);
    if (a === null) return { fait: false };
    const oui = await confirmer(`📦 Installer ${citer(m.nom)} ?`, {
      // Seb (30/12) : la note d'un jeu dont on ne sait rien, discrète (le focus reste sur le oui).
      message: [texteAccordKh(m, p, debitConnu()), a.ligne ?? a.note ?? ''].filter(Boolean).join('\n\n'),
      libelleValider: '⬇ Télécharger et installer',
      focusAnnuler: !!a.ligne,
    });
    if (!oui) return { fait: false };
    const pret = p;
    const outils = pret.outil ? [`${pret.outil.cle}@${pret.outil.revision}`] : [];
    const res = await avecAbriAvant(
      id,
      'avant_mod',
      () =>
        avecAttenteKh(id, m.nom, false, pret.duree_estimee_s, pret.telechargement_octets, (suivi) =>
          api.modsPcKhPoser(id, domaine, { modLocal: m.mod_local, revisionPlan: pret.revision_plan, outilsAcceptes: outils, risqueAccepte: a.accepte, profil }, suivi),
        ),
      { jeuPc: aDesEmplacements(tele.jeux[id]?.plateforme) },
    );
    if (res === undefined) return { fait: false };
    if (!res.fait) return { fait: false, echec: res };
    if (res.a_activer) await informer(`✋ ${citer(m.nom)} posé, à activer`, res.a_activer);
    else toast(res.message ?? `✅ ${citer(m.nom)} est installé.`);
    return { fait: true, a_activer: res.a_activer };
  } catch (e) {
    toast(`Refusé : ${motifDuRefus(e)}`, 'erreur');
    return { fait: false };
  }
}

/** Besoin 96 : la comparaison aux empreintes de Firehouse, dans une fenêtre d'attente (les fichiers sont relus). Une
 * erreur : `false` (le parcours d'aujourd'hui). */
async function reconnusParFirehouse(id: number, domaine: string, modLocal: string, profil: string | null): Promise<boolean> {
  const fen = attente('🔎 Fichiers d’origine', { message: COMPARAISON_EN_COURS });
  try {
    return await api.modsPcKhReconnaitre(id, domaine, modLocal, profil);
  } catch {
    return false;
  } finally {
    fen.fermer();
  }
}

/** 🛠 « Vérifier avec Steam » : après un oui, le suivi de l'appmanifest est ouvert PUIS la vérification de Steam. */
export async function verifierAvecSteam(id: number, domaine: string, modLocal: string, appid: string): Promise<boolean> {
  const oui = await confirmer('🛠 Faire vérifier le jeu par Steam ?', {
    message: 'Steam relit les fichiers du jeu et remet les siens s’il en manque ou s’ils ont changé. La fenêtre de Steam s’ouvre sur l’écran du PC ; Frogtend suit la vérification et te dit quand Steam a fini.',
    libelleValider: 'Ouvrir la vérification dans Steam',
  });
  if (!oui) return false;
  try {
    await api.modsPcKhSuivreSteam(id, domaine, modLocal, true, etat.profilOuvert?.id ?? null);
    await api.steamOuvrir(appid, 'verifier');
    return true;
  } catch (e) {
    toast(`Refusé : ${motifDuRefus(e)}`, 'erreur');
    return false;
  }
}

/** ✅ « C'est fini » : le cœur contrôle le suivi (Steam) avant de croire la vérification. `forcer` : le repli des
 * 10 minutes, après un second oui qui dit le risque. `true` : acceptée. */
export async function cestFiniKh(id: number, domaine: string, modLocal: string, forcer = false): Promise<boolean> {
  if (forcer && !(await confirmer('⚠ Confirmer sans trace de Steam ?', { message: TEXTE_REPLI, libelleValider: 'Confirmer quand même', danger: true, focusAnnuler: true }))) return false;
  try {
    await api.modsPcKhIntegrite(id, domaine, modLocal, forcer, etat.profilOuvert?.id ?? null);
    return true;
  } catch (e) {
    await informer('🛠 Vérification pas encore finie', motifDuRefus(e));
    return false;
  }
}

/** 🗑 Retire un patch KH (les autres patchs reposés sans lui) ou un script, après un oui. Une archive à retélécharger :
 * sa taille et sa durée dites avant le oui, rien ne se télécharge sans lui. */
export async function retirerModKh(id: number, domaine: string, m: ModLocalPc): Promise<IssueKh> {
  const patch = m.sorte === 'patch_kh';
  const profil = etat.profilOuvert?.id ?? null;
  try {
    const r: RetraitKhPc | null = patch ? await api.modsPcKhRetraitPreparer(id, domaine, m.mod_local, profil) : null;
    const oui = await confirmer(`🗑 Retirer ${citer(m.nom)} ?`, {
      message: texteAccordRetrait(r, patch, debitConnu()),
      libelleValider: r && r.a_telecharger_octets > 0 ? '⬇ Télécharger et retirer' : '🗑 Retirer',
      danger: true,
    });
    if (!oui) return { fait: false };
    const res = await avecAttenteKh(id, m.nom, true, r?.duree_estimee_s ?? null, r?.a_telecharger_octets ?? 0, (suivi) =>
      api.modsPcKhRetirer(id, domaine, m.mod_local, { telechargementAccepte: r?.a_telecharger_octets ?? null, suivi }, profil),
    );
    if (!res.fait) return { fait: false, echec: res };
    toast(res.message ?? `🗑 ${citer(m.nom)} est retiré.`);
    return { fait: true, a_activer: null };
  } catch (e) {
    toast(`Refusé : ${motifDuRefus(e)}`, 'erreur');
    return { fait: false };
  }
}
