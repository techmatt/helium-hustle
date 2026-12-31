// 605's checks of the battle summary after timeline 1's fall. Run from web/, after `npm run build`.
//
//   node ../experiments/results/605_timeline_1_fall_summary/check.mjs sweep
//     Fights timeline 1's wave 1 (from the act2_start checkpoint, through the page's own wasm) with
//     fleets of 1 to 40 ships, six mixes, whole and half hulls, three intel ranks and four seeds, and
//     counts the fights whose swarm total still reads below the fleet's.
//   HH_URL=http://localhost:62869/ node ../experiments/results/605_timeline_1_fall_summary/check.mjs
//     The browser check against a `vite preview`: a timeline 1 fall to the first group, one after the
//     wave came again (its Strength card mid-fight too), and a later timeline's loss (mid_act2). Each
//     state is served in place of its checkpoint in web/dist. Shots go to out/<item>/shots.
import { spawn } from 'node:child_process';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const out = resolve(root, 'out/605_timeline_1_fall_summary');
const shots = resolve(out, 'shots');
mkdirSync(shots, { recursive: true });

const pkg = resolve(root, 'web/src/wasm');
const m = await import(pathToFileURL(resolve(pkg, 'hh_wasm.js')).href);
await m.default({ module_or_path: readFileSync(resolve(pkg, 'hh_wasm_bg.wasm')) });
const file = (name) => resolve(root, `web/public/checkpoints/${name}.json`);
const served = (name) => resolve(root, `web/dist/checkpoints/${name}.json`);
const config = readFileSync(resolve(root, 'configs/baseline.json'), 'utf8');
const battle = JSON.parse(readFileSync(resolve(root, 'configs/battle.json'), 'utf8'));
const hulls = Object.fromEntries(battle.ships.map((x) => [x.id, Number(battle.classes[x.class].hull) * Number(battle.warships.combat_strength)]));
const RANK = Number(JSON.parse(config).modules.scouts.params.intel_per_rank);
const base = Object.fromEntries(['act2_start', 'mid_act2'].map((n) => [n, m.rebase_config(JSON.parse(readFileSync(file(n), 'utf8')).state, config)]));
const cheat = (s, c) => m.apply(s, JSON.stringify({ type: 'cheat', cheat: c }));

/** The eve of the arrival from checkpoint `from`, with `kinds` as the fleet. */
const eves = {};
const eve = ({ from = 'act2_start', kinds, hull = 1, rank = 0, seed }) => {
  const key = `${from} ${kinds.length}`;
  eves[key] ??= cheat(cheat(base[from], { kind: 'warships', count: kinds.length }), { kind: 'to_arrival' });
  const g = JSON.parse(eves[key]);
  const sw = g.saga.timeline.swarm;
  sw.ships = sw.ships.slice(0, kinds.length);
  sw.ships.forEach((w, i) => {
    w.kind = kinds[i];
    w.hull = (hulls[kinds[i]] * hull).toFixed(6);
  });
  sw.intel = (rank * RANK + 1).toFixed(6);
  if (seed) g.seed = String(seed);
  return JSON.stringify(g);
};
/** The wave a day later: the engine's summary of it, and its record. */
const fought = (s) => {
  const v = JSON.parse(m.view(m.advance(s, 1)));
  const sum = v.swarm?.battle.summaries.at(-1) ?? v.saga.last_end.battle_summaries.at(-1);
  const fight = v.swarm?.battle.fights.at(-1) ?? v.saga.last_end.end.battles.at(-1);
  return { ...sum, ticks: fight.ticks, timeline: v.saga.last_end?.end.number };
};
const mix = (n, types) => Array.from({ length: n }, (_, i) => types[i % types.length]);
const MIXES = { picket: ['picket'], light: ['tender', 'hornet', 'cutter'], heavy: ['dreadnought', 'ranger', 'carrier'], hornet: ['hornet'], uneven: ['hornet', 'hornet', 'hornet', 'cutter'], aegis: ['aegis', 'dreadnought', 'ranger', 'carrier'] };

// The sweep runs as PARTS processes, each playing every PARTS-th fight and writing its rows.
const PARTS = 5;
const part = (k) => resolve(out, `sweep-${k}.json`);
if (process.argv[2] === 'sweep-part') {
  const k = Number(process.argv[3]);
  const rows = [];
  let i = 0;
  for (const n of [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 14, 16, 20, 25, 30, 40]) {
    for (const [name, types] of Object.entries(MIXES)) {
      for (const hull of [1, 0.5]) for (const rank of [0, 2, 5]) for (let seed = 1; seed <= 4; seed++) {
        if (i++ % PARTS !== k) continue;
        const s = fought(eve({ kinds: mix(n, types), hull, rank, seed }));
        rows.push({ n, name, hull, rank, seed, outcome: s.outcome, why: s.why, again: s.swarm.came_again, earth: s.earth.total, wave: s.swarm.wave_total, swarm: s.swarm.total, ratio: Number(s.ratio), ticks: s.ticks });
      }
    }
  }
  writeFileSync(part(k), JSON.stringify(rows));
  process.exit(0);
}
if (process.argv[2] === 'sweep') {
  const run = (k) => new Promise((done, fail) => {
    spawn(process.execPath, [fileURLToPath(import.meta.url), 'sweep-part', String(k)], { stdio: 'inherit' })
      .on('exit', (code) => (code === 0 ? done() : fail(new Error(`part ${k} ended ${code}`))));
  });
  await Promise.all(Array.from({ length: PARTS }, (_, k) => run(k)));
  const rows = Array.from({ length: PARTS }, (_, k) => JSON.parse(readFileSync(part(k), 'utf8'))).flat();
  const again = rows.filter((r) => r.again > 0);
  const show = (what, xs) => console.log(`${what}: ${xs.length}\n${xs.slice(0, 12).map((r) => `  ${JSON.stringify(r)}`).join('\n')}`);
  console.log(`${rows.length} fights, the wave came again in ${again.length}`);
  show('came again, the swarm at or below the fleet', again.filter((r) => r.swarm <= r.earth));
  show('of those, fleets up to 3 times the wave', again.filter((r) => r.swarm <= r.earth && r.ratio <= 3));
  show('undecided at the time limit', rows.filter((r) => r.outcome === 'unfinished'));
  console.log(`first group won: ${rows.length - again.length}, the fleet ahead in ${rows.filter((r) => !r.again && r.earth >= r.swarm).length}`);
  const why = {};
  for (const r of rows) why[r.why] = (why[r.why] ?? 0) + 1;
  console.log(JSON.stringify(why));
  for (const [lo, hi] of [[0, 0.8], [0.8, 1], [1, 1.25], [1.25, 1.5], [1.5, 2], [2, 3], [3, 5], [5, 10], [10, 99]]) {
    const x = rows.filter((r) => r.ratio >= lo && r.ratio < hi);
    if (x.length) console.log(`fleet at ${lo}-${hi} of the wave: ${x.length} fights, came again ${x.filter((r) => r.again).length}, least swarm/fleet among them ${Math.min(...x.filter((r) => r.again).map((r) => r.swarm / r.earth)).toFixed(2)}`);
  }
  process.exit(0);
}

const cases = [
  { name: 'first-group', state: eve({ kinds: mix(2, MIXES.light), seed: 1 }), from: 'act2_start' },
  { name: 'came-again', state: eve({ kinds: mix(18, MIXES.light), rank: 2, seed: 1 }), from: 'act2_start' },
  { name: 'later-timeline', state: eve({ from: 'mid_act2', kinds: mix(2, MIXES.light), rank: 2, seed: 1 }), from: 'mid_act2' },
];
let failed = false;
const check = (name, ok, note = '') => {
  if (!ok) failed = true;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note ? `: ${note}` : ''}`);
};
const b = await launch({ width: 1600, height: 1000, profileRoot: resolve(out, 'profile') });
const { evaluate, send } = b;
const d = driver(b, { url: pageUrl('check605'), settle: 700 });
const size = (width) => send('Emulation.setDeviceMetricsOverride', { width, height: 1000, deviceScaleFactor: 1, mobile: false });
const has = (id) => d.exists(`[data-testid="${id}"]`);
const read = () => evaluate(`(() => {
  const el = document.querySelector('[data-testid="battle-ending"]');
  const t = (sel) => el.querySelector(sel)?.textContent.trim() ?? null;
  const n = (x) => Number(x.replace(/,/g, '').replace('−', '-'));
  const side = (id) => ({
    rows: [...el.querySelectorAll('.bsum-' + id + ' [data-row]')].map((r) => [r.querySelector('.bsum-line > span').textContent, n(r.querySelector('.bsum-val').textContent)]),
    total: n(el.querySelector('.bsum-' + id + ' .bsum-total .bsum-val').textContent),
    big: n(el.querySelector('.bsum-big-' + id).textContent),
    bar: el.querySelector('.bsum-bar-' + id).style.width,
  });
  return { all: el.innerText, looked: t('[data-testid="battle-summary-looked"]'), why: t('[data-testid="battle-summary-why"]'),
    helps: [...el.querySelectorAll('.bsum-helps li')].map((x) => x.textContent), short: t('.bsum-short'), earth: side('earth'), swarm: side('swarm'),
    cut: [...el.querySelectorAll('*')].filter((x) => x.scrollWidth > x.clientWidth + 1 && x.clientWidth > 0 && getComputedStyle(x).display !== 'inline').map((x) => x.className || x.tagName) };
})()`);

try {
  await d.load();
  for (const c of cases) {
    writeFileSync(served(c.from), JSON.stringify({ ...JSON.parse(readFileSync(file(c.from), 'utf8')), state: c.state, actions: [] }));
    const want = fought(c.state);
    console.log(`-- ${c.name}: timeline ${want.timeline}, came again ${want.swarm.came_again}, fleet ${want.earth.total}, wave ${want.swarm.wave_total}, swarm ${want.swarm.total}`);
    await size(1600);
    await d.cheats();
    await d.namedCheckpoint(c.from);
    for (let i = 0; i < 6 && !(await has('arrival-battle')); i++) {
      await d.clearModals({ until: () => has('arrival-battle') });
      await evaluate('window.hhDebug.jump(1)');
      await sleep(900);
    }
    await d.waitFor(`!!document.querySelector('[data-testid="battle-matchup"] .space-swarm-text')`, `${c.name}: the Strength card`, 15000);
    const card = await evaluate(`document.querySelector('[data-testid="battle-matchup"] .space-swarm-text').textContent`);
    check(`${c.name}: mid-fight the Strength card gives the wave alone`, Number(card.replace(/,/g, '')) === want.swarm.wave_total, card);
    if (await has('battle-skip')) await d.click('[data-testid="battle-skip"]');
    await d.waitFor(`!!document.querySelector('[data-testid="battle-ending"] [data-testid="battle-summary"]')`, `${c.name}: the summary`, 90000);
    for (const w of [1600, 1280]) {
      await size(w);
      await sleep(600);
      const r = await read();
      const at = `${c.name} at ${w}`;
      for (const id of ['earth', 'swarm']) {
        const sum = r[id].rows.reduce((a, x) => a + x[1], 0);
        check(`${at}: ${id}'s column adds up`, sum === r[id].total && r[id].total === r[id].big && r[id].total === want[id].total, JSON.stringify(r[id]));
      }
      check(`${at}: nothing cut off`, r.cut.length === 0, r.cut.join(', '));
      check(`${at}: doesn't say it couldn't be won`, !/no fleet|kept coming|could(n't| not) have/i.test(r.all));
      const last = r.swarm.rows.at(-1)[0];
      if (c.name === 'later-timeline') check(`${at}: as before`, !!r.looked && r.helps.length > 0 && !!r.short && last !== 'Reinforcements', `${r.looked} | ${r.why} | ${r.short}`);
      else check(`${at}: no looked, short or help line`, !r.looked && !r.helps.length && !r.short, r.why);
      if (c.name === 'first-group') check(`${at}: an ordinary reason`, r.why.startsWith('Why') && !/More drones/.test(r.why) && last !== 'Reinforcements');
      if (c.name === 'came-again') check(`${at}: the row, the total above the fleet's, the sentence`, last === 'Reinforcements' && r.swarm.total > r.earth.total && r.why.endsWith('More drones arrived than your fleet could stop.'), r.why);
      await capture(b, resolve(shots, `${c.name}-${w}.png`));
    }
  }
  check('no page errors', !(b.errors?.length), JSON.stringify(b.errors ?? []));
} catch (e) {
  failed = true;
  console.log(`FAIL ${e.stack}`);
  await capture(b, resolve(shots, 'error.png')).catch(() => {});
} finally {
  await b.close();
  for (const n of ['act2_start', 'mid_act2']) writeFileSync(served(n), readFileSync(file(n)));
}
console.log(failed ? 'RESULT: FAIL' : 'RESULT: ok');
process.exit(failed ? 1 : 0);
