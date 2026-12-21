// 429 removed `battle_play` from hh-wasm (nothing in the product called it): this script runs on a
// build from before 429 (`python scripts/baseline.py`).
// 209's parity read: the page's wasm (web/src/wasm, the build the view runs) and native
// `hh-sim battle play --json` give the same result for the same inputs. For each of the view's
// presets and seeds: the fleet from the two factors (wasm `battle_fleet`), the battle stepped
// tick by tick through a `BattleSession` as the view steps it, and its result, against
// hh-sim's from the same industry, days, unlocked types, combat strength and seed.
// Run from the repo root after `node web/scripts/build-wasm.mjs` and a release hh-sim:
//   node experiments/results/209_space_battle_fleet_and_core/parity.mjs [SEEDS] [HH_SIM]
import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../..');
const pkg = path.join(root, 'web', 'src', 'wasm');
const m = await import(pathToFileURL(path.join(pkg, 'hh_wasm.js')).href);
await m.default({ module_or_path: readFileSync(path.join(pkg, 'hh_wasm_bg.wasm')) });
const cfgText = readFileSync(path.join(root, 'configs', 'battle.json'), 'utf8');
const cfg = JSON.parse(cfgText);
const seeds = Number(process.argv[2] ?? 10);
const exe = process.argv[3] ?? path.join(root, 'target', 'release', 'hh-sim.exe');
const stage = (name) => cfg.fleet.stages.find((s) => s.name === name).types;
// The view's presets (web/src/ui/battleData.ts), the arrival in 2200.
const presets = [
  { id: 'early', industry: '1.5', cs: '1', days: 30 * 365, unlocked: stage('early') },
  { id: 'act2', industry: '10.5', cs: '1', days: 30 * 365, unlocked: stage('full') },
  { id: 'end', industry: '30', cs: '1.5', days: 40 * 365, unlocked: stage('full') },
];
const out = {};
let bad = 0;
for (const p of presets) {
  const fleet = JSON.parse(m.battle_fleet(cfgText, JSON.stringify({ industry: p.industry, combat_strength: p.cs, days: p.days, unlocked: p.unlocked })));
  for (let seed = 1; seed <= seeds; seed++) {
    const start = { ships: fleet.ships.map((s) => s.ship), combat_strength: fleet.combat_strength, seed };
    const s = new m.BattleSession(cfgText, JSON.stringify(start));
    let f;
    do f = JSON.parse(s.step());
    while (!f.outcome && f.tick < cfg.max_ticks);
    const web = JSON.parse(s.result());
    s.free();
    const play = JSON.parse(m.battle_play(cfgText, JSON.stringify(start)));
    const args = ['battle', 'play', '--industry', p.industry, '--days', String(p.days), '--unlocked', p.unlocked.join(','), '--cs', p.cs, '--seed', String(seed), '--json'];
    const native = JSON.parse(execFileSync(exe, args, { cwd: root, encoding: 'utf8' }));
    const same = web.fingerprint === native.fingerprint && play.fingerprint === native.fingerprint && web.outcome === native.outcome && web.wave === native.wave && web.ticks === native.ticks;
    if (!same) bad++;
    out[`${p.id}/${seed}`] = { web, native };
    console.log(`${same ? 'ok  ' : 'FAIL'} ${p.id} seed ${seed}: ${web.outcome} w${web.wave} ${web.ticks} ticks ${web.fingerprint} (hh-sim ${native.outcome} w${native.wave} ${native.ticks} ${native.fingerprint})`);
  }
}
const dir = path.join(root, 'out', '209_space_battle_fleet_and_core');
mkdirSync(dir, { recursive: true });
writeFileSync(path.join(dir, 'parity.json'), JSON.stringify(out, null, 1));
// For the browser check (check.mjs, HH_PARITY): seed 1 of the early and Act 2 presets.
writeFileSync(path.join(dir, 'parity_seed1.json'), JSON.stringify({ early: out['early/1'].native.fingerprint, act2: out['act2/1'].native.fingerprint }));
console.log(bad ? `${bad} differ` : `all ${presets.length * seeds} agree`);
process.exit(bad ? 1 : 0);
