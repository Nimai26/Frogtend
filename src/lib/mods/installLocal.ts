// 📦 Contrat 1.79 partie D (30/12) : installer un mod LOCAL gardé par Firehouse (sorte « archive », plan prêt) — au bureau
// comme au canapé, avec les fenêtres maison. Dans l'ordre : ce qui empêche la pose est dit sans rien demander (une sorte
// qui attend une version future, un fichier en préparation) ; le plan relu chez Firehouse (pas prêt : son motif tel
// quel) ; le risque du jeu (anti-triche, boutique) ; l'ACCORD CHIFFRÉ (taille lisible) ; la copie proposée ; puis le
// téléchargement (reprise, vérifié), l'abri des parties et la pose. Un plan qui demande des choix, des prérequis ou un
// outil n'est pas encore posé pour un mod local (dit, rien n'est installé). Jamais un retour de pose (le cœur n'en
// envoie aucun pour un mod local).
// « ⬆ Prendre la nouvelle version » (`remplace_par`) ouvre le parcours Nexus HABITUEL du fichier proposé, avec son
// propre accord chiffré : jamais de remplacement automatique, et le mod local déjà posé n'est jamais retiré ici.
import { api, type ModLocalPc } from '$lib/api';
import { confirmer, informer, toast } from '$lib/dialogues/fenetres.svelte';
import { motifDuRefus } from '$lib/dialogues/messages';
import { etat } from '$lib/etat.svelte';
import { tele } from '$lib/ludotheque/telechargements.svelte';
import { avecAbriAvant } from '$lib/parties/abriAvant';
import { aDesEmplacements } from '$lib/parties/parties';
import { auCanape } from '$lib/taodbox/canape';
import { accordModSteam } from './cheatengine';
import { proposerCopieAvantMod } from './copieAvantMod';
import { installerModNexus, nomParFirehouse } from './installNexus';
import { messagePlanLocal, motifLocal, refusPlanPretLocal, texteAccordLocal } from './modsLocaux';
import { ligneGardeDeCote } from './modsPc';
import { bilanPose, citer, gestesApresPose } from './modsNexus';
import { avecProgres } from './progres.svelte';

/** 📦 Installe un mod local (accord chiffré d'abord). `true` : posé. */
export async function installerModLocal(id: number, domaine: string, m: ModLocalPc): Promise<boolean> {
  const titre = `📦 ${citer(m.nom)}`;
  // Sans aucun appel : une sorte que Frogtend ne pose pas encore, un fichier que Firehouse prépare.
  const sans = motifLocal(m);
  if (sans) {
    await informer(titre, sans);
    return false;
  }
  const profil = etat.profilOuvert?.id ?? null;
  const boutique = tele.jeux[id]?.installation?.boutique?.source ?? null;
  try {
    const plan = await api.modsPcLocalPlan(id, domaine, m.mod_local, null, [], null, profil);
    const arret = messagePlanLocal(plan) ?? refusPlanPretLocal(plan);
    if (arret || plan.etat !== 'pret') {
      await informer(titre, arret ?? 'Ce mod ne peut pas être posé pour l’instant.');
      return false;
    }
    const a = await accordModSteam(id, !!boutique, domaine);
    if (a === null) return false;
    const gestes = gestesApresPose(plan);
    const oui = await confirmer(`📦 Installer ${citer(m.nom)} ?`, {
      // Seb (30/12) : la note d'un jeu dont on ne sait rien, à la place de la ligne anti-triche (le focus reste sur le oui).
      message: texteAccordLocal(m, ligneGardeDeCote(boutique, plan.touche_parties ?? null, plan.touche_parties_motif ?? null), a.ligne ?? a.note, gestes),
      libelleValider: '⬇ Télécharger et installer',
      focusAnnuler: !!a.ligne,
    });
    if (!oui) return false;
    if (!(await proposerCopieAvantMod(id))) return false;
    const commun = { modId: 0, fileId: 0, modLocal: m.mod_local, choix: null, idsRecus: [] as string[], revisionPlan: plan.revision_plan, profil };
    const t = await avecProgres(`Téléchargement de ${citer(m.nom)} (ne ferme pas Frogtend)`, false, (suivi) => api.modsPcTelecharger(id, domaine, commun, suivi), {
      etape: 'telechargement',
      total: m.fichier?.taille_octets ?? 0,
    });
    const change = 'Le mod a changé chez Firehouse depuis ton accord : relance l’installation pour revoir ce qui sera posé. Rien n’est installé.';
    if (t.etat === 'plan_change') {
      await informer(titre, change);
      return false;
    }
    const pose = () =>
      avecProgres(
        `Installation de ${citer(m.nom)} (ne ferme pas Frogtend)`,
        false,
        (suivi) => api.modsPcPoser(id, domaine, { ...commun, modNom: m.nom, fichier: '', avertissementAccepte: false, risqueAccepte: a.accepte }, suivi),
        { etape: 'pose', total: 0 },
      );
    const res = await avecAbriAvant(id, 'avant_mod', pose, { jeuPc: aDesEmplacements(tele.jeux[id]?.plateforme) });
    if (res === undefined) return false;
    if (res.etat === 'plan_change') {
      await informer(titre, change);
      return false;
    }
    if (res.construction || gestes.length) await informer(`✋ ${citer(m.nom)} posé, à activer`, [res.construction ?? '', bilanPose(m.nom, res.bilan, null, gestes, auCanape())].filter(Boolean).join('\n\n'));
    else toast(bilanPose(m.nom, res.bilan, null));
    return true;
  } catch (e) {
    toast(`Refusé : ${motifDuRefus(e)}`, 'erreur');
    return false;
  }
}

/** ⬆ « Prendre la nouvelle version » : le parcours Nexus habituel du fichier proposé par Firehouse (`remplace_par`), avec
 * son accord chiffré. Le nom affiché : celui de Firehouse pour ce mod de Nexus, sinon celui du mod local. */
export async function prendreNouvelleVersion(id: number, domaine: string, m: ModLocalPc): Promise<boolean> {
  const r = m.remplace_par;
  if (!r) return false;
  const profil = etat.profilOuvert?.id ?? null;
  const nom = (await nomParFirehouse(id, domaine, r.mod_id, profil).catch(() => null))?.trim() || m.nom;
  return installerModNexus(id, domaine, { mod_id: r.mod_id, nom }, new Map(), r.file_id);
}
