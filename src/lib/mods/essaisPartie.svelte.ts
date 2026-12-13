// Pour les tests seulement : une partie simulée RÉACTIVE (une rune), pour vérifier ce qui se relit à la fin d'une partie.
export const partieSimulee = $state({ enCours: false });
// Pour les tests seulement (MS2) : le jeu qui devient (ou cesse d'être) modifiable pendant que la page est ouverte.
export const jeuSimule = $state({ possibles: true });
