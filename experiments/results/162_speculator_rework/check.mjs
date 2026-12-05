// 162's browser check against a `vite preview` build (HH_URL): the done-when play-through in
// the page. Scenario `speculator_crowd` (five speculators), its save given the four pads'
// cargo (He-3, Titanium, Circuits, Propellant) and Market Awareness, then reloaded and run
// until the first speculator burst; the Launch Pads' Markets table is shot before the burst
// and the day after, with the Adversaries card and Recent Activity. Shots to SHOTS (default
// this results folder) and the Drive folder.
//   HH_URL=http://localhost:<port>/ node experiments/results/162_speculator_rework/check.mjs
import { copyFileSync, mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const url = pageUrl('check');
const OUT = 'out/162_speculator_rework';
const SHOTS = resolve(process.env.SHOTS ?? 'experiments/results/162_speculator_rework');
const DRIVE = process.env.HH_SHARED_SHOTS; // 253: opt-in; shots stay in this folder (CLAUDE.md, Screenshots)
mkdirSync(SHOTS, { recursive: true });
mkdirSync(OUT, { recursive: true });
const b = await launch({ width: 1440, height: 900, profileRoot: resolve(`${OUT}/profile`) });
const { evaluate } = b;
const d = driver(b, { url, settle: 500 });
const { waitFor, click, setValue, load, debugMenu, cheats, readStory, autoStory, panel, speed } = d;
const results = [];
const check = (ok, what) => {
  results.push(`${ok ? 'PASS' : 'FAIL'} ${what}`);
  console.log(`${ok ? 'PASS' : 'FAIL'} ${what}`);
};
const shot = async (name, clip) => {
  const file = resolve(SHOTS, `162_${name}.png`);
  await capture(b, file, clip ? { clip: { ...clip, scale: 1 } } : {});
  try {
    if (DRIVE) copyFileSync(file, `${DRIVE}/162_${name}.png`);
  } catch (e) {
    console.log(`no Drive copy: ${e.message}`);
  }
};
const rect = (sel) => evaluate(`(() => { const r = document.querySelector(${JSON.stringify(sel)})?.getBoundingClientRect(); return r ? { x: r.x, y: r.y, width: r.width, height: r.height } : null; })()`);
const pad = (r) => r && { x: r.x - 8, y: r.y - 8, width: r.width + 16, height: r.height + 16 };
// The Markets table's rows: good, demand %, speculators.
const markets = () =>
  evaluate(`[...document.querySelectorAll('[data-panel="launch_pads"] .grid-table')[0].querySelectorAll('tbody tr')].map((tr) => [...tr.children].map((td) => td.textContent.trim()))`);
const demand = (rows) => Object.fromEntries(rows.map((r) => [r[0], Number(r[1].replace(/%.*/, ''))]));

try {
  await load(url);
  await readStory();
  await debugMenu();
  await setValue('#scenario', 'speculator_crowd');
  await click('#start-scenario');
  await sleep(800);
  await autoStory();
  await speed(0);
  await sleep(600);
  const patched = await evaluate(`(() => {
    const save = JSON.parse(localStorage.getItem('hh.save'));
    const st = JSON.parse(save.state);
    ['he3', 'titanium', 'circuits', 'propellant'].forEach((g, i) => { st.run.pads[i].good = g; });
    if (!st.run.research.includes('market_awareness')) st.run.research.push('market_awareness');
    st.run.research.sort();
    save.state = JSON.stringify(st);
    localStorage.setItem('hh.save', JSON.stringify(save));
    window.dispatchEvent(new StorageEvent('storage', { key: 'hh.save' }));
    const back = JSON.parse(JSON.parse(localStorage.getItem('hh.save')).state);
    return back.career.adversaries.speculators.count === 5 && back.run.pads.every((p) => p.good);
  })()`);
  check(patched, 'the save took the patch (5 speculators, four pads with cargo)');
  await load(url);
  await autoStory();
  await speed(0);
  await sleep(600);
  const tracker = await evaluate(`document.querySelector('[data-testid="adversary-tracker"] [data-adversary="speculators"]')?.textContent ?? null`);
  check(/Speculators:\s*5/.test(tracker ?? ''), `the left block reads Speculators: 5: ${tracker}`);
  await panel('launch_pads');
  await sleep(300);
  await shot('markets_before', pad(await rect('[data-panel="launch_pads"] .grid-table')));
  // Run to the first burst: fast to its window (the shortest interval is 150 days from
  // day 20), then a day at a time, keeping each day's Markets rows.
  const burst = `!!document.querySelector('[data-testid="events-activity"] li[data-kind="speculator_burst"]')`;
  await speed(10);
  await sleep(11000);
  await speed(0);
  await sleep(300);
  check(!(await evaluate(burst)), 'no burst yet before its window');
  const day = async () => {
    await cheats();
    await setValue('#cheat-days', '1');
    await click('#cheat-jump');
    await sleep(150);
    await readStory();
    await panel('launch_pads');
    await sleep(100);
  };
  // The burst lands after the day's demand is set: the rows the day it lands are still
  // its eve's, and the next day shows it.
  let before = null;
  for (let i = 0; i < 200 && !(await evaluate(burst)); i++) {
    before = demand(await markets());
    await day();
  }
  check(await evaluate(burst), 'a burst landed');
  await day();
  const rows = await markets();
  const after = demand(rows);
  writeFileSync(`${OUT}/markets.json`, JSON.stringify({ before, after, rows }, null, 1));
  const line = await evaluate(`[...document.querySelectorAll('[data-testid="events-activity"] li[data-kind="speculator_burst"]')].map((li) => li.textContent)[0] ?? ''`);
  check(/Speculator surge: .* more spill onto the other markets/.test(line), `the Recent Activity line names the target and the splash: ${line}`);
  const drops = Object.keys(before).map((g) => [g, before[g] - after[g]]);
  check(drops.every(([, x]) => x > 0), `every market dropped the day after the burst: ${JSON.stringify(drops)}`);
  check(new Set(drops.map(([, x]) => x)).size > 2, `by varying amounts: ${JSON.stringify(drops)}`);
  await shot('markets_after', pad(await rect('[data-panel="launch_pads"] .grid-table')));
  await panel('adversaries');
  await sleep(300);
  await shot('adversaries_card', pad(await rect('[data-testid="adversary-speculators"]')));
  const r = await rect('[data-testid="events-activity"]');
  await shot('activity', pad(r));
  await shot('page', null);
} catch (e) {
  check(false, `error: ${e.message}`);
} finally {
  writeFileSync(`${OUT}/check.txt`, results.join('\n') + '\n');
  b.close();
}
