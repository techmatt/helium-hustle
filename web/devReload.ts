// Dev server only (465): when the page reloads, and the log of every reload.
//
// One change is one reload. Every full reload the server asks for (Vite's own, for a file of
// web/, and this file's, for the engine) waits for the files to stop changing, is dropped when
// they hold what they held before, and waits for the engine: new page code never runs on the old
// one, so after a failed build nothing reloads until a build succeeds (Matt, Dec 23). Before, a
// landing reloaded the page three times in ~2 min: for web/src at once, for the engine half
// built, and for the engine finished.

import { spawn } from 'node:child_process';
import { createHash } from 'node:crypto';
import { appendFileSync, existsSync, mkdirSync, readdirSync, readFileSync } from 'node:fs';
import type { IncomingMessage, ServerResponse } from 'node:http';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import type { Plugin, ViteDevServer } from 'vite';

const web = dirname(fileURLToPath(import.meta.url));
const repo = resolve(web, '..');
/** One line per page reload: the local time and why. */
const LOG = join(repo, 'out', 'reloads.log');
/** The files count as written once none has changed for this long. */
const SETTLE_MS = 300;

const BASELINE = resolve(repo, 'configs', 'baseline.json');
const TSCONFIG = resolve(web, 'tsconfig.json');
const WASM = ['hh_wasm.js', 'hh_wasm_bg.wasm'].map((f) => resolve(web, 'src', 'wasm', f));

/** What the wasm is built from: hh-core, hh-sim (the debug autopilot) and hh-wasm, with
 * content/, scenarios/, configs/sim/ and configs/battle.json embedded. build-wasm.mjs says
 * exactly, by content; this only decides when to ask it. */
const ENGINE_FILES = ['configs/battle.json', 'Cargo.toml', 'Cargo.lock', 'web/scripts/build-wasm.mjs'].map((f) => resolve(repo, f));
const isEngine = (f: string) =>
  ENGINE_FILES.includes(f) ||
  (/[\\/](crates[\\/]hh-(core|sim|wasm)|content|scenarios|configs[\\/]sim)[\\/]/.test(f.slice(repo.length)) &&
    !/[\\/](pkg|target|out|tests)[\\/]/.test(f.slice(repo.length)) &&
    /\.(rs|json|toml|txt)$/.test(f));

const hashOf = (f: string): string | null => {
  try {
    return createHash('sha256').update(readFileSync(f)).digest('hex');
  } catch {
    return null; // gone
  }
};

function filesUnder(dir: string): string[] {
  if (!existsSync(dir)) return [];
  return readdirSync(dir, { withFileTypes: true }).flatMap((e) => {
    const p = join(dir, e.name);
    if (e.isDirectory()) return ['node_modules', 'target', 'out', 'pkg', 'tests'].includes(e.name) ? [] : filesUnder(p);
    return e.isFile() ? [p] : [];
  });
}

/** "content/events.json", or the first few and how many more. */
function named(files: string[]): string {
  const names = files.map((f) => relative(repo, f).replaceAll('\\', '/')).sort();
  return names.length > 4 ? `${names.slice(0, 3).join(', ')} and ${names.length - 3} more files` : names.join(', ');
}

const clockTime = (at: number) =>
  new Date(at).toLocaleTimeString('en-US', { hour: 'numeric', minute: '2-digit', second: '2-digit' }).replace(' ', '').toLowerCase();

function watchReloads(server: ViteDevServer): void {
  const log = server.config.logger;
  const hot = server.environments.client.hot;
  const send = hot.send.bind(hot) as (payload: unknown) => void;

  /** Each file as the page was last told of it. */
  const known = new Map<string, string | null>();
  for (const f of [...['crates', 'content', 'scenarios', 'configs'].flatMap((d) => filesUnder(resolve(repo, d))), ...filesUnder(resolve(web, 'src')), resolve(web, 'index.html'), TSCONFIG, ...ENGINE_FILES])
    known.set(f, hashOf(f));
  const changed = (f: string) => hashOf(f) !== (known.get(f) ?? null);

  /** Files a reload was asked for, not yet known to have changed. */
  const asked = new Set<string>();
  /** Files that have changed, and other reasons: the next reload's. */
  const files = new Set<string>();
  const reasons = new Set<string>();
  /** Every file written since the last reload, which shows the page all of them. */
  const written = new Set<string>();
  /** Engine files touched since the last build began, and those before it that no build has
   * taken in yet (the running one's, and a failed one's). */
  let engine = new Set<string>();
  const from = new Set<string>();
  let building = false;
  /** The last build failed: the page keeps the last good engine, and its own code with it. */
  let broken = false;
  let timer: ReturnType<typeof setTimeout> | undefined;

  const touch = () => {
    clearTimeout(timer);
    timer = setTimeout(settled, SETTLE_MS);
  };

  function settled(): void {
    timer = undefined;
    for (const f of asked) {
      if (changed(f)) files.add(f);
      else if (!files.has(f) && !WASM.includes(f)) log.info(`${named([f])} rewritten unchanged: no reload`, { timestamp: true });
    }
    asked.clear();
    if (building) return; // its end settles again
    if (engine.size > 0) return build();
    if (files.size === 0 && reasons.size === 0) return;
    if (broken) {
      log.warn('no reload: the last wasm build failed, and the page waits for one that succeeds', { timestamp: true });
      return;
    }
    const why = [...(files.size > 0 ? [`changed: ${named([...files])}`] : []), ...reasons].join('; ');
    for (const f of [...files, ...written]) known.set(f, hashOf(f));
    files.clear();
    written.clear();
    reasons.clear();
    log.info(`reloading the page (${why})`, { timestamp: true });
    // `why`: the page hands it back once reloaded, for the log (src/reloadLog.ts).
    send({ type: 'full-reload', path: '*', why });
  }

  function build(): void {
    for (const f of engine) from.add(f);
    engine = new Set();
    building = true;
    log.info('engine files touched: checking the wasm…', { timestamp: true });
    const began = Date.now();
    let over = false;
    const done = (code: number | null) => {
      if (over) return;
      over = true;
      building = false;
      broken = code !== 0;
      if (broken) log.error('wasm build failed; the page keeps the last good engine');
      else if (WASM.some(changed)) {
        const real = [...from].filter(changed);
        for (const f of real.length > 0 ? real : from) files.add(f);
        reasons.add(`the engine was rebuilt in ${Math.round((Date.now() - began) / 1000)} s`);
        // The reload covers the build's own files: Vite asks for one for each of them too.
        for (const f of WASM) known.set(f, hashOf(f));
      }
      if (!broken) from.clear();
      touch();
    };
    const p = spawn(process.execPath, [resolve(web, 'scripts/build-wasm.mjs')], { stdio: 'inherit' });
    p.on('error', () => done(1));
    p.on('exit', done);
  }

  // Vite's own full reloads come through here: a file of web/ with no hot update, index.html,
  // tsconfig.json, or its dependencies bundled again.
  hot.send = ((...args: unknown[]) => {
    const p = args[0] as { type?: string; path?: string; triggeredBy?: string } | string;
    if (typeof p === 'string' || p.type !== 'full-reload') return (send as (...a: unknown[]) => void)(...args);
    if (p.triggeredBy) asked.add(resolve(p.triggeredBy));
    else if (p.path?.endsWith('.html')) asked.add(resolve(web, p.path.slice(1)));
    else if (!asked.has(TSCONFIG)) reasons.add('Vite asked, naming no file (its dependencies bundled again)');
    touch();
  }) as typeof hot.send;

  server.watcher.add([...['crates', 'content', 'scenarios', 'configs'].map((d) => resolve(repo, d)), ...ENGINE_FILES]);
  const onFile = (file: string) => {
    const f = resolve(file);
    written.add(f);
    if (f === BASELINE || f === TSCONFIG) asked.add(f);
    else if (isEngine(f)) engine.add(f);
    // Any file still being written holds a reload that waits, so a landing is one.
    else if (timer === undefined) return;
    touch();
  };
  // Before Vite's own listeners, which ask for the reload tsconfig.json needs named.
  server.watcher.prependListener('change', onFile);
  server.watcher.prependListener('add', onFile);
  server.watcher.prependListener('unlink', onFile);
}

/** `POST /__reload` `{at, why}`: a page that has just reloaded says when it left and why
 * (src/reloadLog.ts). */
function logReload(startedAt: number) {
  return (req: IncomingMessage, res: ServerResponse) => {
    let body = '';
    req.setEncoding('utf8');
    req.on('data', (c: string) => (body += c));
    req.on('end', () => {
      try {
        const { at, why } = JSON.parse(body) as { at: number; why: string };
        const d = new Date(at);
        const day = `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
        // A lost connection is the server's restart or a hiccup: its start time tells which.
        const up = why.startsWith('lost the server') ? ` (this server started at ${clockTime(startedAt)})` : '';
        mkdirSync(dirname(LOG), { recursive: true });
        appendFileSync(LOG, `${day} ${clockTime(at)}  ${String(why).replace(/\s+/g, ' ')}${up}\n`, 'utf8');
        res.statusCode = 204;
        res.end();
      } catch (e) {
        res.statusCode = 400;
        res.end(String(e));
      }
    });
  };
}

export function devReload(): Plugin {
  return {
    name: 'hh-dev-reload',
    apply: 'serve',
    configureServer(server) {
      watchReloads(server);
      server.middlewares.use('/__reload', logReload(Date.now()));
      server.config.logger.info(`page reloads are logged in ${LOG}`);
    },
    // Its own script, not only store.ts's import: a page whose code fails to load is logged too.
    transformIndexHtml: () => [{ tag: 'script', attrs: { type: 'module', src: '/src/reloadLog.ts' }, injectTo: 'head-prepend' }],
  };
}
