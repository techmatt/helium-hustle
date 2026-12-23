// Deploys the web build to GitHub Pages (407, Matt, Dec 19): techmatt.github.io/helium-hustle/,
// served from this repo's `gh-pages` branch, which holds only the built site as one fresh
// commit, force-pushed each deploy. Not continuous: the copy changes only when this runs.
//
//   cd web && npm run deploy          (node ../scripts/deploy_pages.mjs)
//   --force     deploy from a tree with uncommitted changes (the stamp reads `+dirty`)
//   --no-push   build and check only, publish nothing
//
// Steps: the production build with HH_DEPLOY=1 (vite.config.ts: base `/helium-hustle/`, a
// `noindex` meta tag, no play log; the build stamp in the Menu's About), the checks (no file
// over 100 MB, the site's total against 1 GB, no absolute or localhost asset URLs), then the
// site copied into a fresh git repo under out/pages/, committed once and force-pushed to the
// origin's `gh-pages`. Pages is turned on for that branch through `gh` when it is off.

import { execFileSync, spawnSync } from 'node:child_process';
import { cpSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { dirname, extname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const repo = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const web = join(repo, 'web');
const dist = join(repo, 'out', 'pages-build'); // vite.config.ts's outDir under HH_DEPLOY=1
const site = join(repo, 'out', 'pages');
const BASE = '/helium-hustle/';
const BRANCH = 'gh-pages';
const MB = 1024 * 1024;
const FILE_LIMIT = 100 * MB; // GitHub refuses a file over 100 MB
const SITE_WARN = 500 * MB; // Pages' limit is 1 GB; warn at half

const args = process.argv.slice(2);
const force = args.includes('--force');
const push = !args.includes('--no-push');
for (const a of args) if (!['--force', '--no-push'].includes(a)) fail(`unknown option ${a}`);

function fail(msg) {
  console.error(`deploy: ${msg}`);
  process.exit(1);
}

function git(argv, cwd = repo) {
  return execFileSync('git', argv, { cwd, encoding: 'utf8' }).trim();
}

function run(cmd, argv, opts) {
  const r = spawnSync(cmd, argv, { stdio: 'inherit', shell: process.platform === 'win32', ...opts });
  if (r.status !== 0) fail(`${cmd} ${argv.join(' ')} failed (${r.status ?? r.signal})`);
}

function files(dir) {
  return readdirSync(dir, { withFileTypes: true }).flatMap((e) => {
    const p = join(dir, e.name);
    return e.isDirectory() ? files(p) : [p];
  });
}

// ---- the tree ------------------------------------------------------------------------------
if (git(['status', '--porcelain']) !== '') {
  if (!force) fail('uncommitted changes: commit first, so the build stamp names a real commit (or pass --force)');
  console.warn('deploy: uncommitted changes; the stamp reads +dirty');
}
const head = git(['rev-parse', '--short=9', 'HEAD']);

// ---- the build -----------------------------------------------------------------------------
console.log('deploy: building (HH_DEPLOY=1)…');
rmSync(dist, { recursive: true, force: true });
run('npm', ['run', 'build'], { cwd: web, env: { ...process.env, HH_DEPLOY: '1', HH_WASM_PROFILE: 'release' } });

// ---- the checks ----------------------------------------------------------------------------
const all = files(dist);
let total = 0;
const problems = [];
for (const f of all) {
  const size = statSync(f).size;
  total += size;
  const rel = relative(dist, f).replaceAll('\\', '/');
  if (size > FILE_LIMIT) problems.push(`${rel}: ${(size / MB).toFixed(1)} MB, over GitHub's 100 MB a file`);
  const ext = extname(f);
  if (!['.html', '.css', '.js'].includes(ext)) continue;
  const text = readFileSync(f, 'utf8');
  if (/localhost|127\.0\.0\.1/.test(text)) problems.push(`${rel}: names localhost`);
  if (ext === '.html' || ext === '.css') {
    // Every root-absolute URL must sit under the Pages subfolder.
    const urls = [...text.matchAll(/(?:\b(?:src|href)\s*=\s*["']|url\(\s*["']?)(\/[^"')\s]*)/g)].map((m) => m[1]);
    for (const u of urls) if (!u.startsWith(BASE) && !u.startsWith('//')) problems.push(`${rel}: absolute URL ${u} outside ${BASE}`);
  }
  // A root path to a dev-server endpoint or one of the site's own folders, not under BASE.
  const rooted = ext === '.js' ? text.match(/["'`]\/(?:__|assets\/|checkpoints\/|src\/|node_modules\/|@)[^"'`]*/) : null;
  if (rooted) problems.push(`${rel}: a root path ${rooted[0].slice(1)} outside ${BASE}`);
}
const index = readFileSync(join(dist, 'index.html'), 'utf8');
if (!/<meta name="robots" content="noindex/.test(index)) problems.push('index.html: no noindex meta tag');
const totalMb = (total / MB).toFixed(1);
console.log(`deploy: ${all.length} files, ${totalMb} MB in all (Pages: 1 GB a site, 100 MB a file)`);
if (total > SITE_WARN) console.warn(`deploy: warning: the site is over ${SITE_WARN / MB} MB`);
if (problems.length > 0) fail(`checks failed:\n  ${problems.join('\n  ')}`);
if (!push) {
  console.log('deploy: --no-push: built and checked, nothing published');
  process.exit(0);
}

// ---- the publish ---------------------------------------------------------------------------
const origin = git(['remote', 'get-url', 'origin']);
const m = origin.match(/github\.com[:/]([^/]+)\/([^/.]+?)(?:\.git)?$/);
if (!m) fail(`origin ${origin} is not a GitHub repo`);
const [, owner, name] = m;
rmSync(site, { recursive: true, force: true });
cpSync(dist, site, { recursive: true });
writeFileSync(join(site, '.nojekyll'), ''); // served as is, no Jekyll pass
git(['init', '-q', '-b', BRANCH], site);
git(['add', '-A'], site);
const when = new Date().toLocaleString('en-US', { dateStyle: 'medium', timeStyle: 'short' });
git(['commit', '-q', '-m', `Deploy ${head} (${when})`], site);
console.log(`deploy: force-pushing ${BRANCH} to ${origin}…`);
run('git', ['push', '--force', origin, `HEAD:${BRANCH}`], { cwd: site, shell: false });

// ---- Pages on ------------------------------------------------------------------------------
const api = `repos/${owner}/${name}/pages`;
/** What a `gh` call said (empty when it could not start: no `gh` on PATH). */
const said = (r) => `${r.stdout ?? ''}${r.stderr ?? ''}${r.error?.message ?? ''}`.trim();
const got = spawnSync('gh', ['api', api], { encoding: 'utf8' });
if (got.status === 0) {
  const src = JSON.parse(got.stdout).source ?? {};
  if (src.branch !== BRANCH) console.warn(`deploy: Pages serves ${src.branch}${src.path}, not ${BRANCH}: Settings > Pages`);
} else if (/Not Found|404/.test(said(got))) {
  // GitHub may turn Pages on by itself for a first `gh-pages` push (it did on 407's: the POST
  // answered 409, "already enabled"), so a refusal is checked against a fresh read.
  const on = spawnSync('gh', ['api', '-X', 'POST', api, '-f', `source[branch]=${BRANCH}`, '-f', 'source[path]=/'], { encoding: 'utf8' });
  const again = on.status === 0 ? null : spawnSync('gh', ['api', api], { encoding: 'utf8' });
  if (on.status === 0) console.log(`deploy: Pages turned on for ${BRANCH}`);
  else if (again.status === 0 && JSON.parse(again.stdout).source?.branch === BRANCH) console.log(`deploy: Pages is on for ${BRANCH}`);
  else console.warn(`deploy: could not turn Pages on (${said(on)}): Settings > Pages > Deploy from a branch > ${BRANCH} / (root)`);
} else {
  console.warn(`deploy: could not read the Pages setting (${said(got)}): check Settings > Pages serves ${BRANCH} / (root)`);
}
console.log(`deploy: done: https://${owner.toLowerCase()}.github.io/${name}/ (Pages takes a minute or so to publish)`);
