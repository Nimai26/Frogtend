// La suite complète, à lancer avant chaque livraison : types et composants, tests de l'interface, tests du cœur.
// S'arrête au premier échec.
import { execSync, spawn } from 'node:child_process';

// Un test du cœur figé fait ÉCHOUER la suite, avec son nom, au lieu de la bloquer des heures (livraisons 0.279.0,
// 0.282.0 et 0.283.0). Aucun test ne dépasse 60 s d'habitude : cargo le signale (« has been running for over 60
// seconds ») ; passé cette limite depuis ce signal, la suite s'arrête.
const LIMITE_APRES_SIGNAL_MS = 4 * 60 * 1000;

const etapes = [
  ['Types et composants (svelte-check)', 'pnpm check'],
  ['Tests de l’interface (Vitest)', 'pnpm test'],
  ['Tests du cœur (cargo test)', 'pnpm test:rust', { limite: true }],
];

/** Lance `commande` en recopiant sa sortie ; arrête tout si un test signalé lent ne finit pas à temps. */
function lancerAvecLimite(commande) {
  return new Promise((resolve) => {
    const enfant = spawn(commande, { shell: true, stdio: ['inherit', 'pipe', 'inherit'] });
    const lents = new Map(); // nom du test → heure du signal « plus de 60 s »
    let reste = '';
    let figes = null;
    enfant.stdout.on('data', (morceau) => {
      process.stdout.write(morceau);
      const lignes = (reste + morceau.toString('utf8')).split(/\r?\n/);
      reste = lignes.pop();
      for (const ligne of lignes) {
        const lent = /^test (\S+) has been running for over \d+ seconds/.exec(ligne);
        if (lent) lents.set(lent[1], Date.now());
        const fini = /^test (\S+) \.\.\. /.exec(ligne);
        if (fini) lents.delete(fini[1]);
      }
    });
    const veille = setInterval(() => {
      const depasses = [...lents].filter(([, depuis]) => Date.now() - depuis > LIMITE_APRES_SIGNAL_MS).map(([nom]) => nom);
      if (depasses.length === 0 || figes) return;
      figes = depasses;
      console.error(`\nTest(s) figé(s) depuis plus de ${1 + LIMITE_APRES_SIGNAL_MS / 60000} min :`);
      for (const nom of [...lents.keys()]) console.error(`  - ${nom}`);
      // Arrête la commande et ses enfants (cargo, binaire de test) : seulement ce que ce script a lancé.
      try {
        if (process.platform === 'win32') execSync(`taskkill /pid ${enfant.pid} /T /F`, { stdio: 'ignore' });
        else enfant.kill('SIGKILL');
      } catch {
        // Déjà fini entre-temps.
      }
    }, 5000);
    enfant.on('close', (code) => {
      clearInterval(veille);
      resolve(code === 0 && !figes);
    });
  });
}

for (const [nom, commande, options] of etapes) {
  console.log(`\n=== ${nom}`);
  let reussi = true;
  if (options?.limite) {
    reussi = await lancerAvecLimite(commande);
  } else {
    try {
      execSync(commande, { stdio: 'inherit' });
    } catch {
      reussi = false;
    }
  }
  if (!reussi) {
    console.error(`\nÉchec : ${nom}. La suite s'arrête ici.`);
    process.exit(1);
  }
}
console.log('\n✅ Suite complète : tout est vert.');
