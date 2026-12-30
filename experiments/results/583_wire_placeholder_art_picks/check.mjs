// 583's browser check, against a `vite preview` (HH_URL): the picked project pictures (cards,
// completion popups, the retirement page), the 200x glyph (research card) and the
// ship silhouettes in an arrival battle's strip, in both themes. Shots go to
// out/583_wire_placeholder_art_picks/shots. Run from the repo root:
//   HH_URL=http://localhost:55765/ node experiments/results/583_wire_placeholder_art_picks/check.mjs
// Two browsers side by side: the panels, and the battle (its first wave takes a while to come).
// First, without a page: every type's drawing against commit HH_BASE's (default main's before
// 583), call by call: the shapes of all, and the colors of all but the six ships, are unchanged.
import { execFileSync } from 'node:child_process';
import { mkdirSync, readFileSync } from 'node:fs';
import { stripTypeScriptTypes } from 'node:module';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, q, sleep } from '../../../web/scripts/cdp.mjs';

const repo = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const out = resolve(repo, 'out/583_wire_placeholder_art_picks');
const shots = resolve(out, 'shots');
mkdirSync(shots, { recursive: true });
let failed = 0;
const check = (name, ok, note = '') => {
  if (!ok) failed++;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note === '' ? '' : `: ${typeof note === 'string' ? note : JSON.stringify(note)}`}`);
};

// ---- the drawings, before and after ----
const PICKED = ['tender', 'dreadnought', 'hornet', 'ranger', 'cutter', 'carrier'];
const battle = JSON.parse(readFileSync(resolve(repo, 'configs/battle.json'), 'utf8'));
const types = [...battle.ships, ...battle.enemies].map((x) => x.id);
function drawings(read) {
  const look = read('web/src/ui/battleData.ts').match(/export const LOOK[^\n]*= (\{[\s\S]*?\n\});/)[1];
  const js = stripTypeScriptTypes(read('web/src/ui/battleDraw.ts')).replace(/^import .*$/gm, '').replace(/^export /gm, '');
  const DEFS = types.map((id) => ({ id }));
  const { drawUnit } = new Function('DEFS', `const LOOK = ${look};\n${js}\nreturn { drawUnit };`)(DEFS);
  return Object.fromEntries(
    types.map((id, i) => {
      const calls = [];
      const paint = [];
      const ctx = new Proxy({}, {
        get: (_, k) => (...a) => { calls.push([k, a]); paint.push([k, a, { ...state }]); },
        set: (_, k, v) => { state[k] = v; if (!/Style$/.test(k)) calls.push([k, v]); return true; },
      });
      const state = {};
      drawUnit(ctx, i, 10, 1, 1000, 1);
      return [id, { shape: JSON.stringify(calls), paint: JSON.stringify(paint) }];
    }),
  );
}
const base = process.env.HH_BASE ?? '5fccd484fd';
const before = drawings((f) => execFileSync('git', ['show', `${base}:${f}`], { cwd: repo, encoding: 'utf8' }));
const after = drawings((f) => readFileSync(resolve(repo, f), 'utf8'));
check('every silhouette keeps its shape', types.every((t) => before[t].shape === after[t].shape), types.filter((t) => before[t].shape !== after[t].shape));
const moved = types.filter((t) => before[t].paint !== after[t].paint);
check('only the six picked ships change color', String([...moved].sort()) === String([...PICKED].sort()), moved);

// ---- the pages ----
async function page(part, run) {
  const b = await launch({ width: 1600, height: 950, emulate: true, profileRoot: resolve(out, `profile-${part}`) });
  const { evaluate, send } = b;
  const d = driver(b, { url: pageUrl(`check583-${part}`), settle: 500 });
  const clipOf = (sel, pad = 6) =>
    evaluate(`(() => { const e = document.querySelector(${q(sel)}); e.scrollIntoView({ block: 'nearest' }); const r = e.getBoundingClientRect(); return { x: Math.max(0, r.x - ${pad}), y: Math.max(0, r.y - ${pad}), width: r.width + ${2 * pad}, height: r.height + ${2 * pad} }; })()`);
  const shot = async (name, sel, scale = 1) => capture(b, resolve(shots, `${name}.png`), sel ? { clip: { ...(await clipOf(sel)), scale } } : undefined);
  const theme = async (t) => {
    await evaluate(`document.documentElement.dataset.theme = '${t}'`);
    await sleep(200);
  };
  const both = async (name, sel, scale) => {
    for (const t of ['light', 'dark']) {
      await theme(t);
      await shot(`${name}-${t}`, sel, scale);
    }
  };
  const size = async (width, height) => {
    await send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false });
    await sleep(300);
  };
  await d.load();
  await d.namedCheckpoint('mid_act2');
  await d.clearModals();
  await d.speed(0);
  await d.cheats();
  await run({ evaluate, d, shot, both, size });
  check(`${part}: no page errors`, b.errors.length === 0, b.errors);
  await b.close();
}

async function panels({ evaluate, d, both, size }) {
  const project = (id) => evaluate(`window.hhDebug.view().projects.find((p) => p.id === ${q(id)})`);
  const CARDS = ['orbital_drydock', 'science_institute_grant'];
  // The speed row: one line, nothing cut, at each width, 200x pressed or not.
  for (const [w, h] of [[1200, 768], [1280, 768], [1600, 950], [1920, 1080]]) {
    await size(w, h);
    const r = await evaluate(`[...document.querySelectorAll('#speeds button')].map((e) => {
      const range = document.createRange(); range.selectNodeContents(e); const c = range.getBoundingClientRect(); const x = e.getBoundingClientRect();
      return { sp: e.dataset.speed, top: Math.round(x.top), w: Math.round(x.width), left: Math.round((c.left - x.left) * 10) / 10, right: Math.round((x.right - c.right) * 10) / 10, glyph: !!e.querySelector('svg') }; })`);
    check(`the speed row at ${w}`, r.length === 6 && new Set(r.map((x) => x.top)).size === 1 && r.every((x) => x.left >= 1 && x.right >= 1 && !x.glyph) && Math.max(...r.map((x) => x.w)) - Math.min(...r.map((x) => x.w)) <= 1, r.map((x) => `${x.sp}: ${x.w} (${x.left}, ${x.right})`));
    if (w === 1280) {
      await both('speeds-1280', '.speed', 3);
      await both('left-1280', '.col-left');
      await d.speed(200);
      await d.speed(0);
      await evaluate(`document.querySelector('#speeds button[data-speed="0"]').setAttribute('aria-pressed', 'false'); document.querySelector('#speeds button[data-speed="200"]').setAttribute('aria-pressed', 'true')`);
      await both('speeds-1280-pressed', '.speed', 3);
    }
}
await d.clearModals();
await size(1600, 950);

// The research card: 200x unbought for a moment (once kept, its card is gone).
const flag = (on) => d.editSave(`(g) => { g.career.flags = [...g.career.flags.filter((x) => x !== 'fastest_speed')${on ? ", 'fastest_speed'" : ''}].sort(); }`);
await flag(false);
await d.panel('research');
await sleep(300);
const chip = `[data-testid="research-priority_scheduling"] [data-chip="priority_scheduling"]`;
check('the research chip draws the picked glyph', await evaluate(`document.querySelector(${q(chip)})?.innerHTML.includes('M12.2 1.5')`));
await both('research', '[data-testid="research-priority_scheduling"]', 2);

await flag(true);

await d.panel('projects');
await sleep(400);
for (const id of CARDS) {
  const art = await evaluate(`(() => { const i = document.querySelector('.project[data-id="${id}"] img'); return i && { src: i.src.slice(-60), n: i.naturalWidth, w: i.width }; })()`);
  check(`${id}'s card picture`, art?.n === 192, art);
  await both(`card-${id}`, `.project[data-id="${id}"]`, 2);
}
await d.panel('retirement');
await sleep(400);
await both('retirement');

// Each finished: nearly paid by an edited save, then its last days.
for (const id of CARDS) {
  const p = await project(id);
  const paid = Object.fromEntries(Object.entries(p.costs).map(([k, x]) => [k, (Number(x) * 0.998).toFixed(6)]));
  await d.editSave(`(g) => { g.career.projects.progress[${q(id)}] = ${JSON.stringify(paid)}; }`);
  for (const [k, x] of Object.entries(p.costs)) await d.grant(k, Math.ceil(Number(x) / 100));
  await d.panel('projects');
  await evaluate(`[...document.querySelectorAll('.project[data-id="${id}"] button')].filter((x) => /max/i.test(x.innerText)).forEach((x) => x.click())`);
  let popup = false;
  for (let i = 0; i < 12 && !popup; i++) {
    for (const [k, x] of Object.entries(p.costs)) await d.grant(k, Math.ceil(Number(x) / 100));
    await d.setBoredom(0);
    await d.jump(1);
    await sleep(200);
    popup = await d.exists('[data-testid="project-done"] img');
    if (!popup) await d.clearModals();
  }
  check(`${id}'s completion popup has its picture`, popup, popup ? await evaluate(`document.querySelector('[data-testid="project-done"] img').src.slice(-60)`) : await project(id));
  if (popup) await both(`popup-${id}`, '[data-testid="story-modal"]');
  await d.clearModals();
}

}

/** The arrival, with every ship class and AEGIS. */
async function arrival({ evaluate, d, both }) {
  await d.cheat({ kind: 'warships', count: 24 });
  await d.editSave(`(g) => { const s = g.saga.timeline.swarm.ships; s.push({ ...s[0], kind: 'aegis', hull: '4000.000000' }); }`);
  check('the arrival opens', await d.toArrival());
  await d.speed(1); // a paused game holds the battle too
  await d.waitFor(`document.querySelectorAll('[data-testid="battle-theirs"] canvas').length > 0`, 'the first wave', 50000);
  await sleep(800);
  // By count: at 22 px a heavy ship's hull is mostly blended edges, so its color can't be read back.
  const icons = await evaluate(`document.querySelectorAll('[data-testid="battle-ours"] canvas').length`);
  check('the strip draws all six ships and AEGIS', icons === PICKED.length + 1, icons);
  await both('strip', '[data-testid="battle-strip"]', 2);
  await both('strip-real', '[data-testid="battle-ours"]', 1);
  await both('battle');
}

await Promise.all([page('panels', panels), page('battle', arrival)]);
console.log(failed ? `${failed} failed` : 'all ok');
process.exitCode = failed ? 1 : 0;
