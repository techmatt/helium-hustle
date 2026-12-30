// 181's browser check and screenshots (Timeline pass 2), against a `vite preview` (HH_URL):
//   1. Scenario late_unlocks, cheats on, the Timeline open: three milestone lanes (Earth Tech
//      unlocks, Research, Projects) and no quest or act pins; the resources lane and its
//      series selector, a year hovered; the runs table, a row clicked lights its run.
//   2. No stats strip on either takeover: title, MOCK, Pause and Close only.
//   3. Retire in the Timeline: the gap grows over about 1.5 s, the header ticks to "back
//      online", then the finished run's summary pins with Continue; Continue closes the view.
//   4. Retire from elsewhere (the mock state strip in Options): the Timeline opens and plays it.
//   5. 1280 x 800, dark: the Timeline again, no sideways scroll.
// Shots (HH_SHOTS, default out/181_timeline_view_pass_2/shots/).
// Run from web/: HH_URL=http://localhost:49918/ node ../experiments/results/181_timeline_view_pass_2/check.mjs
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check');
const out = resolve(here, '../../../out/181_timeline_view_pass_2');
const shots = process.env.HH_SHOTS ?? resolve(here, '../../../out/181_timeline_view_pass_2/shots');
mkdirSync(shots, { recursive: true });
const b = await launch({ width: 1920, height: 1080, profileRoot: resolve(out, 'profile') });
const { evaluate, send } = b;
const { waitFor, exists, click, setValue, load, debugMenu, cheats } = driver(b, { url, settle: 700 });
const failures = [];
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures.push(what);
};
const shot = (name) => capture(b, resolve(shots, `${name}.png`));
const settle = () => sleep(500);
const key = (k) => evaluate(`window.dispatchEvent(new KeyboardEvent('keydown', { key: ${JSON.stringify(k)}, bubbles: true }))`);
/** The center of the first element matching `sel`, or null. */
const center = (sel) =>
  evaluate(`(() => { const e = document.querySelector(${JSON.stringify(sel)}); if (!e) return null;
    const r = e.getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2, w: r.width }; })()`);
/** A real pointer move (so :hover and mouseenter both fire). */
const hover = async (sel, dx = 0) => {
  const c = await center(sel);
  if (!c) throw new Error(`nothing to hover at ${sel}`);
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: c.x + dx, y: c.y });
  await sleep(250);
  return c;
};
const away = async () => {
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 5, y: 5 });
  await sleep(250);
};
const text = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.textContent ?? null`);
const tile = async (id, view) => {
  await click(`.nav-tile[data-nav="${id}"]`);
  await waitFor(`!!document.querySelector('[data-view="${view}"]')`, `the ${view} view`, 3000);
  await settle();
};
/** Story modals (a scenario's start) clicked away. */
const clearModals = async () => {
  for (let i = 0; i < 20; i++) {
    if (await exists('[data-testid="scene"]')) await key('Escape');
    else if (await exists('[data-testid="story-next"]')) await click('[data-testid="story-next"]');
    else break;
    await settle();
  }
};
/** A takeover's head: no strip, its Pause and Close. */
const headOnly = async (view) => {
  check(!(await exists('[data-testid="takeover-strip"]')), `${view}: no stats strip`);
  check(!(await exists('.takeover-head .takeover-day, .takeover-head .takeover-bored, .takeover-head .takeover-res')), `${view}: no date, boredom or resources in the head`);
  check((await exists('.takeover-head #takeover-pause')) && (await exists('.takeover-head .takeover-close')), `${view}: Pause and Close kept`);
  check(/MOCK/.test(await text('.takeover-head h2')), `${view}: title and MOCK tag kept`);
};

try {
  await load();
  await settle();
  await clearModals();
  await debugMenu();
  await setValue('#scenario', 'late_unlocks');
  await click('#start-scenario');
  await waitFor(`/^Year \\d/.test(document.getElementById('day')?.textContent ?? '')`, 'the scenario', 10000);
  await settle();
  await clearModals();
  // Paused, so nothing moves between shots.
  await click('#speeds button[data-speed="0"]');
  await cheats();
  await settle();

  // 1. Lanes, resources, runs.
  await tile('timeline_view', 'timeline');
  const lanes = await evaluate(`[...document.querySelectorAll('.tl-pin-lane')].map((l) => l.dataset.lane)`);
  check(lanes.join(',') === 'earth,research,project', `three milestone lanes: ${lanes.join(',')}`);
  const labels = await evaluate(`[...document.querySelectorAll('.tl-pin-lane > .tl-lane-label')].map((t) => t.textContent)`);
  check(labels.join('|') === 'Earth Tech unlocks|Research|Projects', `lane labels: ${labels.join('|')}`);
  for (const l of ['earth', 'research', 'project']) check((await evaluate(`document.querySelectorAll('[data-lane="${l}"] .tl-pin, [data-lane="${l}"] .tl-cluster').length`)) > 0, `the ${l} lane has pins`);
  check(!(await exists('.kind-quest, .kind-act, .kind-unlock')), 'no quest, act or unlock pins');
  check(await exists('[data-testid="tl-res"]'), 'the resources lane shows');
  const series = await evaluate(`[...document.querySelectorAll('.tl-res-pick button')].map((b) => b.textContent)`);
  check(series.join('|') === 'Credits earned|Helium-3 shipped|Energy capacity', `the series selector: ${series.join('|')}`);
  const res = await evaluate(`(() => { const s = document.querySelector('[data-testid="tl-res"]').getBoundingClientRect(); const e = document.querySelector('[data-testid="tl-tech"]').getBoundingClientRect(); return s.top > e.top; })()`);
  check(res, 'the resources lane sits under Earth Tech');
  const runRows = await evaluate(`document.querySelectorAll('[data-testid="tl-runs"] tbody tr').length`);
  check(runRows === 4, `the runs table: one row per run (${runRows})`);
  const heads = await evaluate(`[...document.querySelectorAll('[data-testid="tl-runs"] th')].map((t) => t.textContent).join('|')`);
  check(heads === 'Run|Years|Length|Credits|Helium-3 shipped|Best|Why it ended', `the runs table's columns: ${heads}`);
  await shot('timeline_lanes');

  await click('.tl-res-pick [data-series="he3"]');
  await settle();
  check(await exists('.tl-res.res-he3'), 'the selector picks Helium-3 shipped');
  await hover('.tl-res-hit', 120);
  const rd = await text('[data-testid="tl-detail"]');
  check(/Resources/.test(rd) && /Credits earned/.test(rd) && /Helium-3 shipped/.test(rd) && /Energy capacity/.test(rd), 'hovering the resources lane shows that year\'s values');
  await shot('timeline_resources_hover');
  await click('.tl-res-pick [data-series="energy"]');
  await settle();
  await hover('.tl-res-hit', 300);
  await shot('timeline_resources_energy');
  await away();

  await click('[data-testid="tl-runs"] tr[data-run="t1r3"]');
  await settle();
  check(await exists('[data-testid="tl-run-hl"]'), 'a clicked row lights its run on the axis');
  check(await exists('[data-seg="t1r3"].pinned'), 'the run segment shows as picked');
  check(await exists('[data-testid="tl-runs"] tr[data-run="t1r3"].sel'), 'the row shows as picked');
  await shot('timeline_runs_pick');
  await click('[data-testid="tl-runs"] tr[data-run="t1r3"]');
  await settle();
  check(!(await exists('[data-testid="tl-run-hl"]')), 'clicking the row again clears it');

  await hover('[data-lane="earth"] .tl-cluster');
  check(await exists('[data-testid="tl-cluster-list"]'), 'a crowded lane merges pins into a +N that expands');
  await shot('timeline_lane_cluster');
  await away();

  // 2. No stats strip on either takeover.
  await headOnly('Timeline');
  await tile('earth_tech', 'earth-tech');
  await headOnly('Earth Tech');
  await shot('earth_tech_no_strip');
  await tile('timeline_view', 'timeline');

  // 3. Retire in the Timeline.
  const t0 = Date.now();
  await click('[data-testid="tl-retire"]');
  await sleep(500);
  const mid = await text('[data-testid="tl-header"]');
  const w1 = (await center('[data-seg="t1g4"] .tl-gap-rect'))?.w ?? 0;
  await shot('timeline_retiring_mid');
  check(/retiring: back online 2139/.test(mid), `mid-retirement header: ${mid}`);
  await waitFor(`!!document.querySelector('[data-testid="tl-continue"]')`, 'Continue', 4000);
  const ms = Date.now() - t0;
  check(ms >= 1300 && ms < 2600, `the gap ran its length in about 1.5 s (Continue after ${ms} ms)`);
  const w2 = (await center('[data-seg="t1g4"] .tl-gap-rect'))?.w ?? 0;
  check(w2 > w1 && w1 > 0, `the gap grew: ${w1.toFixed(1)} -> ${w2.toFixed(1)} px`);
  await sleep(600);
  const end = await text('[data-testid="tl-header"]');
  check(end === '2139 · 81 years to arrival (extrapolated) · 4 retirements · back online 2139', `the header ticked to: ${end}`);
  check(/run 4 complete/.test(await text('[data-testid="tl-summary"]')), 'the finished run\'s summary is pinned');
  check(await exists('[data-testid="tl-run-hl"]'), 'the finished run is lit on the axis');
  await shot('timeline_retired_continue');
  await hover('[data-seg="t1r1"]');
  check(await exists('[data-testid="tl-continue"]'), 'Continue stays while a hover previews');
  await away();
  await click('[data-testid="tl-continue"]');
  await settle();
  check(!(await exists('[data-view="timeline"]')), 'Continue closes the view');

  // 4. Retire from elsewhere: the mock strip in Options.
  check(await exists('.mock-views-option [data-scenario="retiring"]'), 'Options shows the mock strip');
  await click('.mock-views-option [data-scenario="later"]');
  await settle();
  await click('.mock-views-option [data-scenario="retiring"]');
  await waitFor(`!!document.querySelector('[data-view="timeline"]')`, 'the Timeline opening', 2000);
  check(true, 'Mid-retirement in Options opens the Timeline');
  await waitFor(`!!document.querySelector('[data-testid="tl-continue"]')`, 'Continue', 4000);
  check(/observed/.test(await text('[data-testid="tl-arrival"]')), 'retired from the later timeline');
  await shot('timeline_retire_from_options');
  await click('[data-testid="tl-continue"]');
  await settle();
  check(await exists('.mock-views-option [data-scenario="later"][aria-pressed="true"]'), 'Continue restores the state retired from (later)');
  await click('.mock-views-option [data-scenario="first"]');
  await settle();

  // 5. 1280 x 800, dark.
  await send('Emulation.setDeviceMetricsOverride', { width: 1280, height: 800, deviceScaleFactor: 1, mobile: false });
  await evaluate(`document.documentElement.dataset.theme = 'dark'`);
  await settle();
  await tile('timeline_view', 'timeline');
  await shot('timeline_1280_dark');
  const over = await evaluate(`(() => { const b = document.querySelector('.takeover-body'); return b.scrollWidth - b.clientWidth; })()`);
  check(over <= 0, `no sideways scroll at 1280 (${over}px over)`);
} catch (e) {
  failures.push(String(e));
  console.log('FAIL', e);
  await shot('error').catch(() => {});
} finally {
  await b.close?.();
}
console.log(failures.length ? `${failures.length} failure(s)` : 'all ok');
process.exit(failures.length ? 1 : 0);
