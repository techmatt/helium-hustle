// Plays a farm shard on the wasm bundle in Node, as a browser worker would: the bundle's smoke
// test and its byte-for-byte check against `hh-sim farm` (docs/experiments.md, *Farming a search*).
//   node scripts/farm/run.mjs BUNDLE FIRST COUNT OUT [--fingerprint] -- ARGS...
// BUNDLE: a folder scripts/farm/build.mjs wrote. Writes cases FIRST .. FIRST + COUNT of the batch
// ARGS names (hh-sim farm's batch arguments) to OUT, one run() over the range, and prints the time
// to stderr. --fingerprint prints the bundle's fingerprint() first.
import { writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

const all = process.argv.slice(2);
const dash = all.indexOf('--');
const head = dash < 0 ? all : all.slice(0, dash);
const batch = dash < 0 ? [] : all.slice(dash + 1);
const wantPrint = head.includes('--fingerprint');
const pos = head.filter((a) => a !== '--fingerprint');
if (pos.length !== 4 || batch.length === 0) {
  console.error('usage: node scripts/farm/run.mjs BUNDLE FIRST COUNT OUT [--fingerprint] -- ARGS...');
  process.exit(2);
}
const [bundleArg, firstArg, countArg, out] = pos;
const mod = await import(pathToFileURL(join(resolve(bundleArg), 'farm.mjs')).href);
await mod.default();
if (wantPrint) console.log(mod.fingerprint());
const t0 = Date.now();
const text = mod.run(Number(firstArg), Number(countArg), batch.join(' '));
writeFileSync(out, text, { encoding: 'utf-8' });
console.error(`${Number(countArg)} cases in ${((Date.now() - t0) / 1000).toFixed(1)} s (${mod.engine()})`);
