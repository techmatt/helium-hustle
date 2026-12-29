// Builds the farm's wasm bundle (crates/hh-farm) into BUNDLE: conductor's `[remote] build`
// (docs/farming.md).
//   node scripts/farm/build.mjs BUNDLE
// Writes hh_farm.js and hh_farm_bg.wasm (wasm-pack, --target web, cargo's `farm` profile); files.mjs, the
// farm's file tree (every .json and .txt under configs/ and experiments/results/*/farm/, the
// folders `hh_sim::files::Tree::from_disk` walks natively); then farm.mjs, the bundle's ES
// module (`bundle_js`): default export init(), and fingerprint(), engine() and run(first, count, args).
// In Node, init() reads the wasm from beside farm.mjs; a browser fetches it. Needs wasm-pack
// (cargo install wasm-pack --locked) and the wasm32-unknown-unknown target, as `npm run wasm` does.
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, isAbsolute, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..', '..');
const bundle = process.argv[2];
if (!bundle) {
  console.error('usage: node scripts/farm/build.mjs BUNDLE');
  process.exit(2);
}
const out = resolve(bundle);
mkdirSync(out, { recursive: true });
const started = Date.now();

// The file tree, keyed and filtered as files.rs's `Tree::wanted` (a key is `/`-separated
// from the repo root). Text is decoded strictly and keeps a BOM, as Rust's read_to_string.
const KINDS = ['.json', '.txt'];
const wanted = (key) => {
  if (!KINDS.some((k) => key.endsWith(k))) return false;
  if (key.startsWith('configs/')) return true;
  const p = key.split('/');
  return p.length > 4 && p[0] === 'experiments' && p[1] === 'results' && p[3] === 'farm';
};
const decoder = new TextDecoder('utf-8', { fatal: true, ignoreBOM: true });
const tree = {};
const walk = (rel) => {
  const dir = join(root, rel);
  if (!existsSync(dir)) return;
  for (const e of readdirSync(dir, { withFileTypes: true })) {
    const key = `${rel}/${e.name}`;
    if (e.isDirectory()) walk(key);
    else if (wanted(key)) tree[key] = decoder.decode(readFileSync(join(root, key)));
  }
};
walk('configs');
const results = join(root, 'experiments', 'results');
if (existsSync(results)) {
  for (const e of readdirSync(results, { withFileTypes: true })) {
    if (e.isDirectory()) walk(`experiments/results/${e.name}/farm`);
  }
}
// Sorted by key (Rust's BTreeMap order; every key is ASCII, so code units order alike).
const sorted = Object.fromEntries(Object.keys(tree).sort().map((k) => [k, tree[k]]));

// wasm-pack runs cargo in crates/hh-farm, which resolves a relative CARGO_TARGET_DIR from
// there: pin it to the repo root (build-wasm.mjs does the same).
const env = { ...process.env };
if (env.CARGO_TARGET_DIR && !isAbsolute(env.CARGO_TARGET_DIR)) env.CARGO_TARGET_DIR = resolve(root, env.CARGO_TARGET_DIR);
const build = spawnSync(
  'wasm-pack',
  // No wasm-opt (557): it took 57 s and the bundle plays within 2% of as fast without it.
  ['build', join(root, 'crates', 'hh-farm'), '--target', 'web', '--profile', 'farm', '--no-opt', '--out-dir', out,
    '--out-name', 'hh_farm', '--no-pack', '--no-typescript'],
  // No shell: a path with a space stays one argument (libuv finds wasm-pack.exe on PATH).
  { stdio: 'inherit', env },
);
if (build.error) {
  console.error(`Could not run wasm-pack (cargo install wasm-pack --locked): ${build.error.message}`);
  process.exit(1);
}
if (build.status !== 0) process.exit(build.status ?? 1);
rmSync(join(out, '.gitignore'), { force: true });

writeFileSync(join(out, 'files.mjs'), `// The farm's file tree (written by scripts/farm/build.mjs): JSON, path to text.
export default ${JSON.stringify(JSON.stringify(sorted))};
`, { encoding: 'utf-8' });

writeFileSync(join(out, 'farm.mjs'), `// The farm's bundle (crates/hh-farm; written by scripts/farm/build.mjs).
import wasmInit, * as farm from './hh_farm.js';
import files from './files.mjs';

let ready;

// Loads the wasm once and hands it the file tree. A browser fetches hh_farm_bg.wasm from
// beside this file; Node reads it.
export default function init(input) {
  if (!ready) {
    const load = input === undefined && typeof process !== 'undefined' && process.versions?.node
      ? import('node:fs/promises')
        .then((fs) => fs.readFile(new URL('./hh_farm_bg.wasm', import.meta.url)))
        .then((bytes) => wasmInit({ module_or_path: bytes }))
      : wasmInit(input === undefined ? undefined : { module_or_path: input });
    ready = load.then((w) => {
      farm.set_files(files);
      return w;
    });
  }
  return ready;
}

// What a worker must reproduce: the rules revision, content and file-tree hashes and a short career's.
export function fingerprint() {
  return farm.fingerprint();
}

// A shard: seeds first .. first + count of the read \`args\` names (hh-sim farm's read
// arguments, joined by spaces), one JSON line each.
export function run(first, count, args) {
  return farm.run(Number(first), Number(count), String(args));
}

// The engine this bundle plays as: 'wasm'.
export function engine() {
  return farm.engine();
}
`, { encoding: 'utf-8' });
const rel = relative(root, out) || '.';
console.log(`farm bundle built into ${rel} (${Object.keys(sorted).length} files in its tree) in ${((Date.now() - started) / 1000).toFixed(1)} s`);
