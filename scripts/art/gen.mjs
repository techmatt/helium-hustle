// Draws an art round's candidates with Codex CLI's built-in image tool on Matt's ChatGPT login.
//
//   node scripts/art/gen.mjs --round=<name> [--recipe=<dir>] [<id> …] [--pool=N] [--dry]
// (a valued flag also takes its value as the next argument: --round <name>)
//
// --dry prints each draw's attached files and prompt and stops: no Codex call.
// --recipe: the folder holding prompts.json (default: the current directory).
// --round: originals go to the shared, uncommitted <repo>/art/<name>/raw/<id>.png (art/ is Matt's
//   Drive, linked into every worktree); an earlier draw of the same id is kept as <id>.try<n>.png;
//   one line per attempt in log.jsonl beside them.
// Ids are keys of prompts.json `draws`; with none, every draw not yet in raw/. --pool: draws at once
// (default 3). Stops starting draws at the first usage-limit message; exits 1 if any failed or never
// started. Codex runs read-only in <repo>/out/art-codex/<round>/.
//
// prompts.json:
//   refs:  { <key>: [<file in art/<round>/refs/>, <what the picture is>] }   fixed reference images
//   draws: { <id>: { refs: [<ref key or another draw's id>, …], parts: [<top-level key>, …],
//                    subject: <the picture> } }
//   shape: one line on the image's shape, sent first (optional)
//   body:  the prompt's order, top-level keys plus three slots: "<refs>" (one sentence per attached
//          picture), "<parts>" (the draw's parts, in order), "<subject>". Absent, it is
//          ["preamble", "<refs>", "painterly", "slide", "<parts>", "<subject>"] (rounds 212-218).
//   draw_ref_note: what a draw-on-draw ref is (optional; default: an earlier slide of the story).
//   Any other top-level string (preamble, painterly, slide, no_text, …) is a style part to name.
//
// Reference images go in with `codex exec -i <file>` (each -i before the other flags), and the
// prompt names what each attached picture is, in order ("The first attached picture: …").
// Fixed refs are checked before anything is drawn; a ref to another draw is checked when that draw
// starts, since its base may be drawn earlier in the same run (it waits for it).
import { spawn } from 'node:child_process';
import { appendFile, copyFile, mkdir, readdir, readFile, rename, stat } from 'node:fs/promises';
import { existsSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const REPO = path.resolve(HERE, '..', '..');
const CODEX_HOME = process.env.CODEX_HOME ?? path.join(os.homedir(), '.codex');
const TIMEOUT_MS = 8 * 60_000;
const GRACE_MS = 5_000;
const DEFAULT_BODY = ['preamble', '<refs>', 'painterly', 'slide', '<parts>', '<subject>'];
const ORDINALS = ['first', 'second', 'third', 'fourth', 'fifth', 'sixth'];

const argv = process.argv.slice(2);
// `--name=value` or `--name value` for the valued flags (picker.py takes the second form).
const VALUED = ['round', 'recipe', 'pool'];
const flags = {};
const ids = [];
for (let i = 0; i < argv.length; i++) {
  const m = argv[i].match(/^--([^=]+)(?:=(.*))?$/s);
  if (!m) ids.push(argv[i]);
  else if (m[2] !== undefined) flags[m[1]] = m[2];
  else if (VALUED.includes(m[1])) flags[m[1]] = argv[++i];
  else flags[m[1]] = true;
}
const flag = (name) => flags[name];
const round = flag('round');
if (!round) {
  console.error('gen: --round=<name> is required (raw output goes to art/<name>/raw/)');
  process.exit(2);
}
const RECIPE = path.resolve(flag('recipe') ?? process.cwd());
const RAW = path.join(REPO, 'art', round, 'raw');
const REFS = path.join(REPO, 'art', round, 'refs');
const WORKDIR = path.join(REPO, 'out', 'art-codex', round);
const pool = Number(flag('pool') ?? 3);
if (!Number.isInteger(pool) || pool < 1) {
  console.error(`gen: --pool takes a whole number of draws at once, at least 1 (got ${flag('pool')})`);
  process.exit(2);
}
const p = JSON.parse(await readFile(path.join(RECIPE, 'prompts.json'), 'utf8'));
p.refs ??= {};
const body = p.body ?? DEFAULT_BODY;
const all = Object.keys(p.draws);
const rawPng = (id) => path.join(RAW, `${id}.png`);

/** Up-front checks: ids, style keys and fixed refs only. */
function check(id) {
  const d = p.draws[id];
  if (!d) throw new Error(`gen: unknown id ${id}`);
  if (d.refs.length > ORDINALS.length) throw new Error(`gen: ${id}: at most ${ORDINALS.length} refs`);
  for (const k of body.filter((k) => k.startsWith('<'))) {
    if (!DEFAULT_BODY.includes(k)) throw new Error(`gen: body slot ${k} is not <refs>, <parts> or <subject>`);
  }
  for (const k of [...body.filter((k) => !k.startsWith('<')), ...d.parts]) {
    if (typeof p[k] !== 'string') throw new Error(`gen: ${id}: prompts.json has no string "${k}"`);
  }
  for (const r of d.refs) {
    if (p.refs[r]) {
      const f = path.join(REFS, p.refs[r][0]);
      if (!existsSync(f)) throw new Error(`gen: ${id}: missing ref ${f}`);
    } else if (!p.draws[r]) {
      throw new Error(`gen: ${id}: ref ${r} is neither a prompts.json ref nor a draw id`);
    }
  }
}

/** Ids among d's refs that are other draws. */
const drawRefs = (id) => p.draws[id].refs.filter((r) => !p.refs[r]);

/** The prompt and attached files for one id; a draw-on-draw ref must exist by now. */
function job(id) {
  const d = p.draws[id];
  const files = [];
  const notes = [];
  d.refs.forEach((r, n) => {
    const ord = ORDINALS[n];
    if (p.refs[r]) {
      files.push(path.join(REFS, p.refs[r][0]));
      notes.push(`The ${ord} attached picture: ${p.refs[r][1]}.`);
    } else {
      if (!existsSync(rawPng(r))) throw new Error(`gen: ${id}: its base draw ${r} is missing (${rawPng(r)})`);
      files.push(rawPng(r));
      notes.push(`The ${ord} attached picture is ${p.draw_ref_note ?? 'an earlier slide of this same story; this picture revisits it'}.`);
    }
  });
  const slot = { '<refs>': notes, '<parts>': d.parts.map((k) => p[k]), '<subject>': [`The picture: ${d.subject}`] };
  const text = body.flatMap((k) => slot[k] ?? [p[k]]);
  const head = [
    `Use your built-in image_gen tool ($imagegen) exactly once to generate the image below${files.length ? ', using the attached pictures as reference images' : ''}.`,
    'Do not read any files, run any commands, or try to save the image anywhere: just generate it, then stop.',
  ];
  return { text: [...head, ...(p.shape ? [p.shape] : []), '', text.join(' ')].join('\n'), files };
}

const todo = ids.length ? ids : all.filter((i) => !existsSync(rawPng(i)));
try {
  for (const i of todo) check(i);
} catch (e) {
  console.error(e.message);
  process.exit(2);
}
console.log(`gen: ${todo.length} to draw into ${RAW}`);
if (flags.dry) {
  for (const i of todo) {
    try {
      const { text, files } = job(i);
      console.log(`\n== ${i}\n${files.map((f) => `-i ${f}`).join('\n')}\n${text}`);
    } catch (e) {
      console.log(`\n== ${i}\n${e.message} (drawn earlier in a real run)`);
    }
  }
  process.exit(0);
}
if (!todo.length) process.exit(0);
await mkdir(RAW, { recursive: true });

function killTree(child) {
  if (process.platform !== 'win32') return child.kill();
  spawn('taskkill', ['/pid', String(child.pid), '/t', '/f'], { stdio: 'ignore' }).on('error', () => child.kill());
}

async function runCodex({ text, files }) {
  await mkdir(WORKDIR, { recursive: true });
  const started = Date.now();
  const imgs = files.map((f) => `-i "${f}"`).join(' ');
  const child = spawn(`codex exec ${imgs} --json --skip-git-repo-check -s read-only -C "${WORKDIR}" -`, { shell: true, stdio: ['pipe', 'pipe', 'pipe'] });
  child.stdin.end(text);
  let out = '';
  let err = '';
  child.stdout.on('data', (d) => (out += d.toString('utf8')));
  child.stderr.on('data', (d) => (err += d.toString('utf8')));
  let timedOut = false;
  const timer = setTimeout(() => {
    timedOut = true;
    killTree(child);
  }, TIMEOUT_MS);
  let grace;
  const code = await new Promise((resolve) => {
    child.on('close', resolve);
    child.on('exit', (c) => (grace = setTimeout(() => resolve(c), GRACE_MS)));
  });
  clearTimeout(timer);
  clearTimeout(grace);
  const run = { seconds: Math.round((Date.now() - started) / 100) / 10 };
  for (const line of out.split('\n')) {
    let ev;
    try {
      ev = JSON.parse(line);
    } catch {
      continue;
    }
    if (ev.type === 'thread.started') run.thread = ev.thread_id;
    if (ev.item?.type === 'agent_message' && ev.item.text) run.message = ev.item.text.trim();
    const msg = ev.message ?? ev.error?.message;
    if ((ev.type === 'error' || ev.type === 'turn.failed') && msg) run.message = msg;
  }
  const limit = `${run.message ?? ''}\n${err}`.match(/[^\n]*(usage limit|rate limit|limit reached|try again (at|in))[^\n]*/i);
  if (limit) run.limit = limit[0].trim();
  if (run.thread) {
    const dir = path.join(CODEX_HOME, 'generated_images', run.thread);
    if (existsSync(dir)) {
      const pngs = (await readdir(dir)).filter((f) => f.endsWith('.png'));
      const timed = await Promise.all(pngs.map(async (f) => ({ f, t: (await stat(path.join(dir, f))).mtimeMs })));
      const newest = timed.sort((a, b) => b.t - a.t)[0];
      if (newest) run.image = path.join(dir, newest.f);
    }
  }
  if (!run.image && timedOut) run.message = `codex stopped after ${TIMEOUT_MS / 1000}s`;
  if (!run.image && code !== 0 && !run.message) run.message = `codex exited ${code}: ${err.trim().split('\n').slice(-3).join(' | ')}`;
  return run;
}

let stop = false;
let failed = 0;
async function one(id) {
  let request;
  try {
    request = job(id);
  } catch (e) {
    failed++;
    console.error(e.message);
    return;
  }
  const run = await runCodex(request);
  await appendFile(path.join(RAW, 'log.jsonl'), `${JSON.stringify({ id, at: new Date().toISOString(), seconds: run.seconds, thread: run.thread, limit: run.limit, message: run.image ? undefined : run.message })}\n`);
  if (run.limit) {
    stop = true;
    console.error(`gen: usage limit: ${run.limit}`);
  }
  if (!run.image) {
    failed++;
    console.error(`gen: ${id}: no image after ${run.seconds}s. ${run.message ?? ''}`);
    return;
  }
  const dest = rawPng(id);
  if (existsSync(dest)) {
    let n = 1;
    while (existsSync(path.join(RAW, `${id}.try${n}.png`))) n++;
    await rename(dest, path.join(RAW, `${id}.try${n}.png`));
  }
  await copyFile(run.image, dest);
  console.log(`gen: ${id}: ${run.seconds}s`);
}

// A draw whose refs include other draws waits until none of them is queued or in flight.
const pending = new Set(todo);
const queue = [...todo];
const ready = (id) => drawRefs(id).every((r) => !pending.has(r));
let inflight = 0;
await Promise.all(
  Array.from({ length: pool }, async () => {
    while (queue.length && !stop) {
      let at = queue.findIndex(ready);
      if (at < 0) {
        if (inflight) {
          await new Promise((r) => setTimeout(r, 5000));
          continue;
        }
        at = 0; // a cycle or a failed base: job() reports it
      }
      const [id] = queue.splice(at, 1);
      inflight++;
      try {
        await one(id);
      } finally {
        inflight--;
        pending.delete(id);
      }
    }
  }),
);
console.log(`gen: done, ${todo.length - failed - queue.length} of ${todo.length} drawn, ${failed} failed, ${queue.length} not started`);
if (failed || queue.length) process.exitCode = 1;
