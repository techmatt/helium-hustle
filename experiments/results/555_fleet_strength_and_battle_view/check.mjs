// 555's browser check of Space's battle ahead, the fleet strip and the battle summary, against a
// `vite preview` (HH_URL). It stages states from the Mid-Act 2 checkpoint through the page's own wasm in
// node (528's way), serves each as that checkpoint and reads the page: no battle ahead in timeline 1;
// one wave met and two "?"; three met, with an uneven fleet; the wave beaten in the arrival; the
// summary after a fight. No percent of odds may show. Shots: HH_SHOTS (default out/<item>/shots).
// Run from web/, after `npm run build`:
//   HH_URL=http://localhost:55120/ node ../experiments/results/555_fleet_strength_and_battle_view/check.mjs
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, '../../..');
const out = resolve(root, 'out/555_fleet_strength_and_battle_view');
const shots = process.env.HH_SHOTS ?? resolve(out, 'shots');
mkdirSync(shots, { recursive: true });

const pkg = resolve(root, 'web/src/wasm');
const m = await import(pathToFileURL(resolve(pkg, 'hh_wasm.js')).href);
await m.default({ module_or_path: readFileSync(resolve(pkg, 'hh_wasm_bg.wasm')) });
const read = (p) => readFileSync(resolve(root, p), 'utf8');
const source = JSON.parse(read('web/public/checkpoints/mid_act2.json'));
const served = resolve(root, 'web/dist/checkpoints/mid_act2.json');
const base = m.rebase_config(source.state, read('configs/baseline.json'));
const RANK = Number(JSON.parse(base).config.modules.scouts.params.intel_per_rank);
const HULL = Object.fromEntries(JSON.parse(read('configs/battle.json')).ships.map((s) => [s.id, 0]));
{
  const b = JSON.parse(read('configs/battle.json'));
  for (const s of b.ships) HULL[s.id] = Number(b.classes[s.class].hull);
}
const cheat = (s, c) => m.apply(s, JSON.stringify({ type: 'cheat', cheat: c }));
const view = (s) => JSON.parse(m.view(s));

/** The checkpoint's timeline with `kinds` as the fleet, at intel rank `rank`, waves 1 to `met` fought
 * in an earlier timeline (0: timeline 1, nothing before it). */
const stage = ({ kinds, rank = 0, met = 1, arrival = false }) => {
  let s = cheat(base, { kind: 'warships', count: Math.max(1, kinds.length) });
  if (arrival) s = cheat(s, { kind: 'to_arrival' });
  const g = JSON.parse(s);
  const { timeline, history } = g.saga;
  const sw = timeline.swarm;
  sw.ships = kinds.length ? sw.ships.slice(-kinds.length) : [];
  sw.ships.forEach((w, i) => {
    w.kind = kinds[i];
    w.hull = HULL[kinds[i]].toFixed(6);
  });
  sw.intel = (rank * RANK + 1).toFixed(6);
  const fight = history.flatMap((h) => h.battles)[0];
  for (const h of history) h.battles = [];
  if (met === 0) {
    g.saga.history = [];
    timeline.number = 1;
  } else history[0].battles = Array.from({ length: met }, (_, i) => ({ ...structuredClone(fight), wave: i + 1 }));
  return JSON.stringify(g);
};
const mix = (n, types) => Array.from({ length: n }, (_, i) => types[i % types.length]);
const EVEN = ['tender', 'hornet', 'cutter'];
const cases = [
  { name: 't1', state: stage({ kinds: mix(5, EVEN), met: 0 }), ahead: false },
  { name: 'one_met', state: stage({ kinds: mix(18, EVEN), rank: 1 }) },
  { name: 'three_met', state: stage({ kinds: mix(48, EVEN), met: 3, rank: 2 }) },
  { name: 'uneven', state: stage({ kinds: [...mix(20, ['tender', 'hornet']), 'cutter'], met: 3 }) },
  { name: 'one_color', state: stage({ kinds: mix(20, ['tender']), met: 3 }) },
  { name: 'pickets', state: stage({ kinds: mix(12, ['picket']) }) },
  { name: 'no_ships', state: stage({ kinds: [] }) },
  { name: 'arrival', state: m.advance(stage({ kinds: mix(48, EVEN), arrival: true, met: 2 }), 1) },
  { name: 'fight_uneven', state: stage({ kinds: mix(17, ['tender', 'hornet']), arrival: true }), fight: true },
  { name: 'fight_even', state: stage({ kinds: mix(48, EVEN), arrival: true }), fight: true },
];

let failed = false;
const check = (name, ok, note = '') => {
  if (!ok) failed = true;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note ? `: ${note}` : ''}`);
};
const b = await launch({ width: 1600, height: 1000, profileRoot: resolve(out, 'profile') });
const { evaluate, send } = b;
const d = driver(b, { url: pageUrl('check555'), settle: 500 });
const size = (width) => send('Emulation.setDeviceMetricsOverride', { width, height: 1000, deviceScaleFactor: 1, mobile: false });
const shot = async (name) => {
  await capture(b, resolve(shots, `${name}.png`));
  console.log(`shot ${name}`);
};
const has = (sel) => evaluate(`!!document.querySelector('${sel}')`);
const click = (sel) => evaluate(`document.querySelector('${sel}')?.click()`);
const inner = (sel) => evaluate(`document.querySelector('${sel}')?.innerText.replace(/\\s+/g, ' ') ?? null`);
const cut = (sel) => evaluate(`[...document.querySelectorAll('${sel} *')].filter((x) => x.scrollWidth > x.clientWidth + 1 && x.clientWidth > 0 && getComputedStyle(x).display !== 'inline').map((x) => x.className || x.tagName)`);
const odds = /\d+% chance|\bodds\b/i;
try {
  await d.load();
  for (const c of cases) {
    writeFileSync(served, JSON.stringify({ ...source, state: c.state, actions: [] }));
    await size(1600);
    await d.cheats();
    await d.namedCheckpoint('mid_act2');
    if (c.fight) {
      const battle = () => has('[data-testid="arrival-battle"]');
      for (let i = 0; i < 6 && !(await battle()); i++) {
        await d.clearModals({ until: battle });
        await evaluate('window.hhDebug.jump(1)');
        await sleep(900);
      }
      await d.waitFor(`!!document.querySelector('[data-testid="battle-skip"]')`, 'Skip', 15000);
      await click('[data-testid="battle-skip"]');
      for (let i = 0; i < 40 && !(await has('[data-testid="battle-summary"]')); i++) await sleep(250);
      await sleep(1200); // the banner fades in
      const t = await inner('[data-testid="battle-ending"]');
      check(`${c.name}: the summary says how it looked`, /This looked/.test(t ?? ''), await inner('[data-testid="battle-summary-looked"]'));
      check(`${c.name}: no odds`, !odds.test(t ?? ''));
      await shot(c.name);
      continue;
    }
    await d.clearModals();
    await d.panel('space');
    await sleep(400);
    const v = view(c.state).swarm.battle.ahead;
    if (c.ahead === false) {
      check(`${c.name}: no battle ahead`, v === null && !(await has('[data-testid="space-tab-ahead"]')) && (await has('[data-testid="space-view"]')));
      await shot(c.name);
      continue;
    }
    check(`${c.name}: opens on the field`, (await has('[data-testid="space-canvas"]')) && !(await has('[data-testid="battle-ahead"]')));
    await click('[data-testid="space-tab-ahead"]');
    await sleep(300);
    const t = await inner('[data-testid="battle-ahead"]');
    console.log(`     ${t}`);
    for (const [i, w] of v.waves.entries()) {
      const s = (await inner(`[data-testid="ahead-wave-${i + 1}"]`)) ?? '';
      if (w.state === 'unknown') check(`${c.name}: wave ${i + 1} is "?"`, /\?/.test(s) && !/\d{2}/.test(s), s);
      if (w.state === 'ahead') check(`${c.name}: wave ${i + 1} strength`, s.includes(`Strength ${Math.round(Number(w.strength))}`), s);
      if (w.state === 'beaten') check(`${c.name}: wave ${i + 1} beaten`, /Beaten/.test(s), s);
    }
    check(`${c.name}: no percent`, !/%/.test(t ?? '') && !odds.test((await evaluate('document.body.innerText')) ?? ''));
    for (const w of [1280, 1600]) {
      await size(w);
      await sleep(250);
      const over = await cut('[data-testid="battle-ahead"]');
      check(`${c.name}: nothing cut at ${w}`, over.length === 0, over.join(' '));
      await shot(`${c.name}_${w}`);
    }
    await d.closeTakeover('space');
  }
} catch (e) {
  failed = true;
  console.log(`FAIL ${e.stack}`);
  await shot('error').catch(() => {});
} finally {
  writeFileSync(served, JSON.stringify(source));
  await b.close?.();
}
console.log(failed ? 'FAILED' : 'all ok');
process.exit(failed ? 1 : 0);
