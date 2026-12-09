// Plays a farm shard on the wasm bundle in Node, as a browser worker would: the bundle's
// smoke test and its byte-for-byte check against `hh-sim farm` (docs/farming.md).
//   node scripts/farm/run.mjs BUNDLE FIRST COUNT OUT [--fingerprint] -- ARGS...
// BUNDLE: a folder scripts/farm/build.mjs wrote. Writes seeds FIRST .. FIRST + COUNT of the
// read ARGS names (hh-sim farm's read arguments, e.g. `handsfree --timelines 8`) to OUT, one
// run() over the range, and prints the time to stderr. --fingerprint prints fingerprint() first.
import { writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

const all = process.argv.slice(2);
const dash = all.indexOf('--');
const head = dash < 0 ? all : all.slice(0, dash);
const read = dash < 0 ? [] : all.slice(dash + 1);
const wantPrint = head.includes('--fingerprint');
const pos = head.filter((a) => a !== '--fingerprint');
if (pos.length !== 4 || read.length === 0) {
  console.error('usage: node scripts/farm/run.mjs BUNDLE FIRST COUNT OUT [--fingerprint] -- ARGS...');
  process.exit(2);
}
const [bundleArg, firstArg, countArg, out] = pos;
const mod = await import(pathToFileURL(join(resolve(bundleArg), 'farm.mjs')).href);
await mod.default();
if (wantPrint) console.log(mod.fingerprint());
const t0 = Date.now();
const text = mod.run(Number(firstArg), Number(countArg), read.join(' '));
writeFileSync(out, text, { encoding: 'utf-8' });
console.error(`${Number(countArg)} seeds in ${((Date.now() - t0) / 1000).toFixed(1)} s (${mod.engine()})`);
