// Builds crates/hh-wasm into web/src/wasm/ (git-ignored), so the page always runs the
// engine from this checkout. Run by `npm run dev`, `npm run game` and `npm run build`,
// and by the dev server's watcher when crates/, content/, scenarios/, configs/sim/ or
// configs/battle.json change.
//   HH_WASM_PROFILE=release   the page's full build: LTO and wasm-opt, ~2 min. What is played and
//                             shipped (`npm run game`, the deploy) sets it.
//   The default is the check build (459): cargo's `fast` profile, no wasm-opt. An engine edit
//   rebuilds in ~10 s, the same rules to the bit, a 15-40% slower engine. A full build of the
//   same inputs serves for it too.
//   HH_WASM_FORCE=1       build even when nothing the wasm is built from has changed
//   HH_BUILD_CACHE=off    neither copy a build from the build cache nor keep this one there
//
// A build is skipped (in well under a second) when web/src/wasm/ already holds a build of
// the same inputs: every file under crates/hh-core, crates/hh-sim and crates/hh-wasm (but
// target/, out/, pkg/ and tests/), content/, scenarios/ and configs/sim/ (crates/hh-sim embeds its
// files), configs/battle.json (crates/hh-core embeds it), the workspace Cargo.toml and
// Cargo.lock and this script, hashed by content into web/src/wasm/.inputs, then the profile. A build that runs costs most of a warm
// start even when the Rust is unchanged (wasm-opt reruns every time).

import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  renameSync,
  rmSync,
  statSync,
  utimesSync,
  writeFileSync,
} from 'node:fs';
import { dirname, isAbsolute, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const web = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const repo = resolve(web, '..');
const crate = join(repo, 'crates', 'hh-wasm');
const outDir = join(web, 'src', 'wasm');
const stamp = join(outDir, '.inputs');
/** Where wasm-pack builds; the finished files are then copied to web/src/wasm in one go. The
 * dev server watches that folder, and wasm-pack writes it twice, a minute apart (wasm-bindgen's
 * output, then wasm-opt's), so building in place reloaded the page onto a half-built engine
 * (465). A folder a build: two at once must not mix their files. */
const stage = join(repo, 'out', 'wasm-build', String(process.pid));
process.on('exit', () => {
  try {
    rmSync(stage, { recursive: true, force: true, maxRetries: 3 });
  } catch {} // a file held by a virus scan: the build stands all the same
});
const asked = process.env.HH_WASM_PROFILE || 'check';
if (!['check', 'release'].includes(asked)) {
  console.error(`HH_WASM_PROFILE=${asked}: expected check or release`);
  process.exit(1);
}
/** The builds that serve, best first. */
const serves = asked === 'release' ? ['release'] : ['release', 'check'];

/** Every input file under `dir`, sorted, skipping build output folders and the test folders
 * (hh-core's src/tests, hh-sim's tests/), which no wasm build compiles (459). */
function files(dir) {
  if (!existsSync(dir)) return [];
  const out = [];
  for (const e of readdirSync(dir, { withFileTypes: true }).sort((a, b) => (a.name < b.name ? -1 : 1))) {
    const p = join(dir, e.name);
    if (e.isDirectory()) {
      if (!['target', 'out', 'pkg', 'node_modules', 'tests'].includes(e.name)) out.push(...files(p));
    } else if (e.isFile()) out.push(p);
  }
  return out;
}

function inputsHash() {
  const h = createHash('sha256');
  const list = [
    // The crates the wasm is built from (hh-wasm, hh-core, and hh-sim for the debug
    // autopilot's sim players), and configs/sim/, whose files hh-sim embeds (milestones,
    // strategies, plans, the hands-off loadout).
    ...[join('crates', 'hh-core'), join('crates', 'hh-sim'), join('crates', 'hh-wasm'), 'content', 'scenarios', join('configs', 'sim')].flatMap(
      (d) => files(join(repo, d)),
    ),
    // hh-core builds in the battle rules (battle::SHIPPED_JSON) and hashes them into
    // content_hash().
    join(repo, 'configs', 'battle.json'),
    join(repo, 'Cargo.toml'),
    join(repo, 'Cargo.lock'),
    fileURLToPath(import.meta.url),
  ];
  for (const f of list) {
    if (!existsSync(f)) continue;
    h.update(`${relative(repo, f).replaceAll('\\', '/')}\n`);
    h.update(readFileSync(f));
  }
  return h.digest('hex');
}

const started = Date.now();
const hash = inputsHash();
const built = ['hh_wasm.js', 'hh_wasm_bg.wasm'].every((f) => existsSync(join(outDir, f)));
const has = built && existsSync(stamp) ? readFileSync(stamp, 'utf8').trim().split('\n') : [];
if (!process.env.HH_WASM_FORCE && has[0] === hash && serves.includes(has[1])) {
  console.log(`web/src/wasm is up to date (${has[1]}; checked in ${((Date.now() - started) / 1000).toFixed(1)} s)`);
  process.exit(0);
}

// wasm-pack runs cargo in crates/hh-wasm, and cargo resolves a relative CARGO_TARGET_DIR
// from where it runs: `out/x` would land in crates/hh-wasm/out/x. Pin it to the repo root,
// and refuse one that climbs out of the repo (`../out/x` typed from web/).
const env = { ...process.env };
if (env.CARGO_TARGET_DIR && !isAbsolute(env.CARGO_TARGET_DIR)) {
  const pinned = resolve(repo, env.CARGO_TARGET_DIR);
  const rel = relative(repo, pinned);
  if (rel.startsWith('..') || isAbsolute(rel)) {
    console.error(`CARGO_TARGET_DIR=${env.CARGO_TARGET_DIR} leaves the repo when read from its root; give it relative to the root (out/...) or absolute`);
    process.exit(1);
  }
  env.CARGO_TARGET_DIR = pinned;
}

// The build cache (459; docs/build-machine.md, *The build cache*): the last few finished
// builds, each under its inputs' hash, so a fresh worktree on unchanged Rust copies one.
const cacheRoot =
  process.env.HH_BUILD_CACHE === 'off'
    ? null
    : process.env.HH_BUILD_CACHE || (process.env.LOCALAPPDATA && join(process.env.LOCALAPPDATA, 'helium-hustle', 'build-cache'));
const kept = cacheRoot && join(cacheRoot, 'wasm');
const KEEP = 4;

/** Copies a build folder's files; `.inputs`, if there, goes last, vouching for the rest. */
function copyBuild(from, to) {
  mkdirSync(to, { recursive: true });
  rmSync(join(to, '.inputs'), { force: true });
  const names = readdirSync(from).filter((f) => f !== '.inputs' && f !== '.gitignore');
  for (const f of names) copyFileSync(join(from, f), join(to, f));
  if (existsSync(join(from, '.inputs'))) copyFileSync(join(from, '.inputs'), join(to, '.inputs'));
}

/** The profile of the kept build copied here, if one serves. */
function restore() {
  const found = kept && !process.env.HH_WASM_FORCE && serves.find((p) => existsSync(join(kept, `${hash}-${p}`, '.inputs')));
  if (!found) return null;
  const from = join(kept, `${hash}-${found}`);
  try {
    copyBuild(from, outDir);
    const now = new Date();
    utimesSync(from, now, now); // the folder's age says which builds are in use
    return found;
  } catch (e) {
    console.error(`build cache: not used: ${e.message}`);
    return null;
  }
}

function keep() {
  if (!kept) return;
  try {
    const tmp = join(kept, `new-${process.pid}`);
    copyBuild(outDir, tmp);
    const to = join(kept, `${hash}-${asked}`);
    rmSync(to, { recursive: true, force: true });
    renameSync(tmp, to);
    const old = readdirSync(kept)
      .map((f) => ({ f, at: statSync(join(kept, f)).mtimeMs }))
      .sort((a, b) => b.at - a.at)
      .slice(KEEP);
    for (const { f } of old) rmSync(join(kept, f), { recursive: true, force: true });
  } catch (e) {
    console.error(`build cache: not saved: ${e.message}`);
  }
}

const restored = restore();
if (restored) {
  console.log(`web/src/wasm copied from the build cache (${restored}) in ${((Date.now() - started) / 1000).toFixed(1)} s`);
  process.exit(0);
}

// A build that fails part way leaves web/src/wasm as it was, its stamp still true of it.
if (asked === 'check') {
  // Cargo's half first, through the build cache (crates/xtask): wasm-pack then finds it built.
  const c = spawnSync('cargo', ['run', '-q', '-p', 'xtask', '--', 'build-wasm'], { cwd: repo, stdio: 'inherit', env });
  if (c.error || c.status !== 0) {
    if (c.error) console.error(`Could not run cargo: ${c.error.message}`);
    process.exit(c.status || 1);
  }
}
const how = asked === 'check' ? ['--profile', 'fast', '--no-opt'] : ['--release'];
const build = spawnSync(
  'wasm-pack',
  ['build', crate, '--target', 'web', ...how, '--out-dir', stage, '--out-name', 'hh_wasm', '--no-pack'],
  { stdio: 'inherit', shell: process.platform === 'win32', env },
);
if (build.error) {
  console.error(`Could not run wasm-pack (cargo install wasm-pack --locked): ${build.error.message}`);
  process.exit(1);
}
if (build.status !== 0) process.exit(build.status ?? 1);
// Sources edited while it built are another build's: nothing vouches for this one.
const vouched = inputsHash() === hash;
if (vouched) writeFileSync(join(stage, '.inputs'), `${hash}\n${asked}\n`, { encoding: 'utf-8' });
copyBuild(stage, outDir);
if (vouched) keep();
console.log(`web/src/wasm built (${asked}) in ${((Date.now() - started) / 1000).toFixed(1)} s`);
