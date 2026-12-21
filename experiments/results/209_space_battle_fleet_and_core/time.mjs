// 429 removed `battle_play` from hh-wasm (nothing in the product called it): this script runs on a
// build from before 429 (`python scripts/baseline.py`).
// 209: the engine's time per battle in wasm (Node, one thread, the page's build in
// web/src/wasm): `battle_play` on the first N ships of a stage's build order, seeds 1..S after
// a warm-up. Native times: `hh-sim battle sweep --count N --stage S --threads 1` (ms_per_battle).
//   node experiments/results/209_space_battle_fleet_and_core/time.mjs [SEEDS]
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../..');
const pkg = path.join(root, 'web', 'src', 'wasm');
const m = await import(pathToFileURL(path.join(pkg, 'hh_wasm.js')).href);
await m.default({ module_or_path: readFileSync(path.join(pkg, 'hh_wasm_bg.wasm')) });
const cfgText = readFileSync(path.join(root, 'configs', 'battle.json'), 'utf8');
const cfg = JSON.parse(cfgText);
const seeds = Number(process.argv[2] ?? 30);
const stage = (name) => cfg.fleet.stages.find((s) => s.name === name).types;
// A fleet of n ships: the industry high enough that points never bind, over a long build-up.
const fleetOf = (types, n) => {
  const f = JSON.parse(m.battle_fleet(cfgText, JSON.stringify({ industry: '1000', combat_strength: '1', days: 100000, unlocked: types })));
  return f.ships.slice(0, n).map((s) => s.ship);
};
console.log('| fleet | outcomes | ticks/battle | ms/battle (wasm) |');
console.log('|---|---|---|---|');
for (const [label, types, n] of [['early 10', stage('early'), 10], ['full 30', stage('full'), 30], ['full 60', stage('full'), 60]]) {
  const ships = fleetOf(types, n);
  const run = (seed) => JSON.parse(m.battle_play(cfgText, JSON.stringify({ ships, combat_strength: '1', seed })));
  for (let s = 1; s <= 5; s++) run(1000 + s);
  const t0 = performance.now();
  let ticks = 0;
  const outcomes = {};
  for (let s = 1; s <= seeds; s++) {
    const r = run(s);
    ticks += r.ticks;
    outcomes[r.outcome] = (outcomes[r.outcome] ?? 0) + 1;
  }
  const ms = (performance.now() - t0) / seeds;
  console.log(`| ${label} | ${JSON.stringify(outcomes)} | ${Math.round(ticks / seeds)} | ${ms.toFixed(1)} |`);
}
