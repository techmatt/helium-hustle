// 429 removed `battle_play` from hh-wasm (nothing in the product called it): this script runs on a
// build from before 429 (`python scripts/baseline.py`).
// 262: native = wasm for battles big enough for the grid. Plays fleets in the page's wasm
// build (web/src/wasm, after `node web/scripts/build-wasm.mjs`) and prints one line each:
// the fleet, its seed and the result's fingerprint, to compare with
// `hh-sim battle play --fleet <same> --seed <same> --json`. Run from the repo root:
//   node experiments/results/262_profiling_performance/wasm_battle.mjs
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
import path from 'node:path';

const pkg = path.resolve('web', 'src', 'wasm');
const m = await import(pathToFileURL(path.join(pkg, 'hh_wasm.js')).href);
await m.default({ module_or_path: readFileSync(path.join(pkg, 'hh_wasm_bg.wasm')) });
const config = readFileSync(path.resolve('configs', 'battle.json'), 'utf8');

export const FLEETS = [
  ['picket=30,cutter=30,hornet=30,tender=25,ranger=30,carrier=20,dreadnought=15,ark=20', 4041],
  ['picket=200', 4042],
  ['carrier=40,dreadnought=40,ark=40,tender=40', 4043],
  ['picket=150,cutter=150,hornet=150,tender=125,ranger=150,carrier=100,dreadnought=75,ark=100,aegis=1', 4044],
];
for (const [fleet, seed] of FLEETS) {
  const ships = fleet.split(',').flatMap((p) => {
    const [t, n] = p.split('=');
    return Array(Number(n)).fill(t);
  });
  const start = { ships, combat_strength: '1', swarm_strength: '1', seed };
  const res = JSON.parse(m.battle_play(config, JSON.stringify(start)));
  console.log(`${fleet} ${seed} ${res.fingerprint}`);
}
