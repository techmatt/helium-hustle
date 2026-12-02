// 197, bar C: the skilled player in wasm, as the page's live autoplayer runs it. Plays a
// three-run career from a new game through the wasm build's own JSON API (Autoplayer.look,
// apply, advance: what web/src/autoplay.ts calls) and times every look.
// Usage (after `npm run wasm` in web/):
//   node experiments/results/197_skilled_player_search_then_fast_policy/wasm_career.mjs [seed] [runs]
import { readFileSync } from 'node:fs';
import { fileURLToPath, pathToFileURL } from 'node:url';
import path from 'node:path';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const pkg = path.join(root, 'web', 'src', 'wasm');
const m = await import(pathToFileURL(path.join(pkg, 'hh_wasm.js')).href);
await m.default({ module_or_path: readFileSync(path.join(pkg, 'hh_wasm_bg.wasm')) });

const seed = process.argv[2] ?? '101';
const runs = Number(process.argv[3] ?? 3);
const cfg = readFileSync(path.join(root, 'configs', 'baseline.json'), 'utf8');
let state = m.new_game(cfg, seed, '');
const bot = new m.Autoplayer(state, 'skilled', 'none');
const looks = [];
const ends = [];
let run = 1;
let ticks = 0;
const t0 = performance.now();
while (run <= runs && ticks < 20000) {
  const a = performance.now();
  const out = JSON.parse(bot.look(state));
  looks.push(performance.now() - a);
  for (const action of out.actions) state = m.apply(state, JSON.stringify(action));
  // A run's end wakes the player: advance a day at a time across one.
  for (let i = 0; i < out.next; i++) {
    state = m.advance(state, 1);
    ticks += 1;
    const now = JSON.parse(state).career.run_number;
    if (now !== run) {
      ends.push(ticks);
      run = now;
      break;
    }
  }
}
const wall = performance.now() - t0;
looks.sort((x, y) => x - y);
const at = (q) => looks[Math.min(looks.length - 1, Math.floor(q * looks.length))];
const sum = looks.reduce((s, x) => s + x, 0);
console.log(`spec: ${bot.spec()}`);
console.log(`seed ${seed}: ${runs} runs ended at career days ${ends.join(', ')}`);
console.log(`${looks.length} looks: ${sum.toFixed(0)} ms in all; a look: median ${at(0.5).toFixed(2)} ms, 95% ${at(0.95).toFixed(2)} ms, longest ${looks[looks.length - 1].toFixed(2)} ms`);
console.log(`the career through the JSON API (state parsed and written every call): ${(wall / 1000).toFixed(1)} s wall`);
