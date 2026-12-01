// Times the skilled player in wasm (node): the live seat's first look, and the headless
// autopilot (Set current quest's path) to a quest, in 200-tick chunks.
//   node wasm_skilled.mjs <repo root> [quest] [max seconds]
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
import path from 'node:path';

const root = process.argv[2];
const quest = process.argv[3] ?? 'qtrade';
const maxSeconds = Number(process.argv[4] ?? 45);
const pkg = path.join(root, 'web', 'src', 'wasm');
const m = await import(pathToFileURL(path.join(pkg, 'hh_wasm.js')).href);
await m.default({ module_or_path: readFileSync(path.join(pkg, 'hh_wasm_bg.wasm')) });
const cfg = readFileSync(path.join(root, 'configs', 'baseline.json'), 'utf8');
const state = m.new_game(cfg, '5', '');
const info = JSON.parse(m.autopilot_info());
console.log('skilled spec:', info.skilled);

let t0 = performance.now();
const live = new m.Autoplayer(state, 'skilled', 'none');
const look = JSON.parse(live.look(state));
console.log(`live seat, first look: ${Math.round(performance.now() - t0)} ms, ${look.actions.length} actions, next look in ${look.next} ticks`);

const ap = new m.Autopilot(state, `current:${quest}`, info.skilled, '', 50000, '[]');
t0 = performance.now();
let worst = 0;
let st;
for (;;) {
  const c0 = performance.now();
  st = JSON.parse(ap.step(200));
  worst = Math.max(worst, performance.now() - c0);
  const s = (performance.now() - t0) / 1000;
  if (st.reached || st.gave_up || s > maxSeconds) break;
}
console.log(`autopilot to ${quest}: reached ${st.reached}, ${st.ticks_played} ticks in ${((performance.now() - t0) / 1000).toFixed(1)} s, longest 200-tick chunk ${Math.round(worst)} ms`);
