// node out/305_sim_speed/wasmcareer/run.mjs SEED TIMELINES [ref] (from the repo root): one
// hands-free career in wasm (the wasm-pack nodejs build in pkg/), its wall time and report.
import { readFileSync, readdirSync } from 'node:fs';
import { createRequire } from 'node:module';
const require = createRequire(import.meta.url);
const w = require('./pkg/wasmcareer.js');
const [seed, tl, ref] = process.argv.slice(2);
const config = readFileSync('configs/baseline.json', 'utf8');
const dir = 'configs/sim/handsfree';
const files = readdirSync(dir).filter((f) => f.endsWith('.txt')).sort();
const programs = files.map((f) => `${f.slice(0, -4)}\u0001${readFileSync(`${dir}/${f}`, 'utf8')}`).join('\u0002');
const t = performance.now();
const out = w.career(config, programs, Number(seed), Number(tl), ref === 'ref');
const s = (performance.now() - t) / 1000;
process.stdout.write(out);
console.error(`wasm career seed ${seed}, ${tl} timelines${ref === 'ref' ? ' (reference)' : ''}: ${s.toFixed(2)} s`);
