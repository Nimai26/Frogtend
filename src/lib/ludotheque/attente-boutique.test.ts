import { beforeEach, describe, expect, it, vi } from 'vitest';
import { annulerDessus, GRACE_ATTENTE_MS, pile, toast } from '$lib/dialogues/fenetres.svelte';
import { dureeAttente, messageAttenteBoutique, titreAttenteBoutique } from '$lib/boutiques/jeu-boutique';

const jeuArreterAttente = vi.fn(async (_id: number) => {});
vi.mock('$lib/api', async (original) => ({ ...(await original<typeof import('$lib/api')>()), api: { jeuArreterAttente: (id: number) => jeuArreterAttente(id) } }));

const { attenteArretee, commencerAttenteBoutique, direRefusDeJouer, OUVERTURE_FENETRE_S, surAttenteBoutique } = await import('./attente-boutique');

const attenteOuverte = () => pile.dialogues.find((d) => d.sorte === 'attente');
const appuyerArreter = () => {
  const d = attenteOuverte();
  if (d?.sorte === 'attente') d.ouverteA = Date.now() - GRACE_ATTENTE_MS - 1;
  annulerDessus();
};

describe('attente des boutiques — les messages', () => {
  it('disent ce que fait la boutique et le temps écoulé', () => {
    expect(dureeAttente(0)).toBe('0 s');
    expect(dureeAttente(45)).toBe('45 s');
    expect(dureeAttente(160)).toBe('2 min 40 s');
    expect(dureeAttente(65)).toBe('1 min 05 s');
    expect(dureeAttente(1200)).toBe('20 min');
    expect(titreAttenteBoutique('Steam', 'Palworld', 'prepare', 160)).toBe('⏳ Steam prépare « Palworld » (installe ce dont le jeu a besoin)… 2 min 40 s');
    expect(titreAttenteBoutique('Steam', 'Palworld', 'mise_a_jour', 30)).toBe('⏳ Steam met à jour « Palworld »… 30 s');
    expect(titreAttenteBoutique('Epic', 'X', 'attend', 61)).toBe('⏳ Epic lance « X »… 1 min 01 s');
  });

  it('expliquent « Arrêter d’attendre » simplement, avec une variante canapé', () => {
    const bureau = messageAttenteBoutique('Steam', false);
    expect(bureau).toBe('Frogtend attend que le jeu s’ouvre. Si tu arrêtes d’attendre et qu’il s’ouvre quand même, reviens dans Frogtend et appuie encore sur ▶ Jouer.');
    expect(bureau).not.toMatch(/suiv|rattrap/);
    const canape = messageAttenteBoutique('Steam', true);
    expect(canape).toContain('⊞/Guide');
    expect(canape).toContain('manette');
  });
});

describe('attente des boutiques — la fenêtre', () => {
  beforeEach(() => {
    pile.dialogues = [];
    pile.toasts = [];
    jeuArreterAttente.mockReset();
    jeuArreterAttente.mockImplementation(async () => {});
  });

  it('s’ouvre quand la boutique prépare le jeu (le toast se ferme), puis se met à jour, et se ferme à la fin', () => {
    const t = toast('▶ Steam lance « Palworld »…', 'neutre', { jusquaFermeture: true });
    const fin = commencerAttenteBoutique(7, 'Palworld', 'Steam', false, t);
    surAttenteBoutique({ jeu: 7, etat: 'attend', secondes: 0 });
    expect(attenteOuverte()).toBeUndefined();
    expect(pile.toasts).toHaveLength(1);
    surAttenteBoutique({ jeu: 7, etat: 'prepare', secondes: 12 });
    const d = attenteOuverte();
    expect(d?.titre).toBe('⏳ Steam prépare « Palworld » (installe ce dont le jeu a besoin)… 12 s');
    expect(d?.sorte === 'attente' && d.libelleAnnuler).toBe('Arrêter d’attendre');
    expect(pile.toasts).toHaveLength(0);
    surAttenteBoutique({ jeu: 7, etat: 'prepare', secondes: 160 });
    expect(pile.dialogues.filter((x) => x.sorte === 'attente')).toHaveLength(1);
    expect(attenteOuverte()?.titre).toBe('⏳ Steam prépare « Palworld » (installe ce dont le jeu a besoin)… 2 min 40 s');
    // Un autre jeu, pas suivi ici : rien.
    surAttenteBoutique({ jeu: 8, etat: 'prepare', secondes: 5 });
    expect(pile.dialogues).toHaveLength(1);
    fin();
    expect(attenteOuverte()).toBeUndefined();
  });

  it('s’ouvre aussi après 60 s sans signal', () => {
    const fin = commencerAttenteBoutique(7, 'Jeu', 'Epic', true);
    surAttenteBoutique({ jeu: 7, etat: 'attend', secondes: OUVERTURE_FENETRE_S - 1 });
    expect(attenteOuverte()).toBeUndefined();
    surAttenteBoutique({ jeu: 7, etat: 'attend', secondes: OUVERTURE_FENETRE_S });
    expect(attenteOuverte()?.message).toContain('⊞/Guide');
    fin();
  });

  it('« Arrêter d’attendre » appelle la commande, et SEUL ce refus `perimee` est tu', async () => {
    const fin = commencerAttenteBoutique(7, 'Palworld', 'Steam', false);
    surAttenteBoutique({ jeu: 7, etat: 'mise_a_jour', secondes: 5 });
    appuyerArreter();
    expect(jeuArreterAttente).toHaveBeenCalledWith(7);
    expect(attenteArretee(7)).toBe(true);
    // Les événements suivants ne rouvrent rien.
    surAttenteBoutique({ jeu: 7, etat: 'prepare', secondes: 10 });
    expect(pile.dialogues).toHaveLength(1);
    // Le cœur rend `perimee` : la fenêtre se ferme, aucun toast.
    expect(await direRefusDeJouer({ sorte: 'perimee', motif: 'Attente arrêtée.' }, 'Palworld', 7)).toBe(true);
    expect(pile.toasts).toHaveLength(0);
    expect(pile.dialogues).toHaveLength(0);
    fin();
  });

  it('un autre `perimee` (sans « Arrêter d’attendre ») donne un toast « Impossible de lancer le jeu »', async () => {
    commencerAttenteBoutique(7, 'Palworld', 'Steam', false);
    expect(await direRefusDeJouer({ sorte: 'perimee', motif: 'Le profil a changé.' }, 'Palworld', 7)).toBe(true);
    expect(pile.toasts.map((t) => [t.message, t.type])).toEqual([['Impossible de lancer le jeu : Le profil a changé.', 'erreur']]);
    pile.toasts = [];
    // Sans attente du tout (jeu hors boutique) : de même.
    expect(await direRefusDeJouer({ sorte: 'perimee', motif: 'x' }, 'Dune')).toBe(true);
    expect(pile.toasts).toHaveLength(1);
  });

  it('si la commande échoue : un toast d’erreur, et la fenêtre revient à l’état normal', async () => {
    jeuArreterAttente.mockImplementation(async () => {
      throw { sorte: 'serveur', motif: 'Panne.' };
    });
    const fin = commencerAttenteBoutique(7, 'Palworld', 'Steam', false);
    surAttenteBoutique({ jeu: 7, etat: 'prepare', secondes: 5 });
    appuyerArreter();
    await vi.waitFor(() => expect(pile.toasts).toHaveLength(1));
    expect(pile.toasts[0].type).toBe('erreur');
    const d = attenteOuverte();
    expect(d?.sorte === 'attente' && d.enArret).toBe(false);
    expect(attenteArretee(7)).toBe(false);
    fin();
  });

  it('`prevenir` hors boutique : la fenêtre `informer` habituelle ; un autre refus n’est pas traité ici', async () => {
    const r = direRefusDeJouer({ sorte: 'prevenir', motif: 'Image Xbox illisible.' }, 'Halo');
    const d = pile.dialogues.at(-1);
    expect(d?.sorte).toBe('informer');
    expect(d?.titre).toBe('▶ « Halo » ne peut pas encore se lancer');
    if (d?.sorte === 'informer') d.fermer();
    expect(await r).toBe(true);
    expect(await direRefusDeJouer({ sorte: 'refus', motif: 'x' }, 'Palworld')).toBe(false);
    expect(await direRefusDeJouer(new Error('x'), 'Palworld')).toBe(false);
  });

  it('l’abandon d’un jeu de boutique ferme d’abord la fenêtre « ⏳ … » et le toast, puis prévient avec son titre', async () => {
    const t = toast('▶ Steam lance « Palworld »…', 'neutre', { jusquaFermeture: true });
    commencerAttenteBoutique(7, 'Palworld', 'Steam', false, t);
    surAttenteBoutique({ jeu: 7, etat: 'attend', secondes: 3 });
    const motif = 'Steam n’a pas ouvert le jeu en 3 minutes. Regarde dans Steam : …';
    const r = direRefusDeJouer({ sorte: 'prevenir', motif }, 'Palworld', 7);
    expect(attenteOuverte()).toBeUndefined();
    expect(pile.toasts).toHaveLength(0);
    const d = pile.dialogues.at(-1);
    expect(d?.sorte).toBe('informer');
    expect(d?.titre).toBe('⏳ « Palworld » ne s’est pas encore ouvert');
    expect(d?.message).toBe(motif);
    if (d?.sorte === 'informer') d.fermer();
    expect(await r).toBe(true);
  });
});
