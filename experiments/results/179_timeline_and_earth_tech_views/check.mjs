// 179's browser check and screenshots, against a `vite preview` (HH_URL):
//   1. Scenario late_unlocks, cheats on: the Timeline and Earth Tech tiles show (after the
//      play tiles); each opens its view on placeholder data.
//   2. Timeline, every state: first timeline, the Retire hover's ghost gap (and its header),
//      a "+N" cluster expanded, a pinned gap, the Earth Tech lane hovered, later timeline,
//      three timelines (Act 4), mid-retirement (the gap grows live).
//   3. Earth Tech, every state: first timeline (all ??), a node's hover, later timeline
//      (names seen before), nothing checked (the hint), an unlock fired (feed line, popup).
//   4. Act 1: both tiles hidden; the open view closes.
//   5. 1280 x 800, dark: the two views again.
// Shots (HH_SHOTS, default out/179_timeline_and_earth_tech_views/shots/).
// Run from web/: HH_URL=http://localhost:56041/ node ../experiments/results/179_timeline_and_earth_tech_views/check.mjs
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check');
const out = resolve(here, '../../../out/179_timeline_and_earth_tech_views');
const shots = process.env.HH_SHOTS ?? resolve(here, '../../../out/179_timeline_and_earth_tech_views/shots');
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
/** A real pointer click (SVG elements have no click()). */
const press = async (sel) => {
  const c = await hover(sel);
  for (const type of ['mousePressed', 'mouseReleased']) await send('Input.dispatchMouseEvent', { type, x: c.x, y: c.y, button: 'left', clickCount: 1 });
  await sleep(250);
};
const away = async () => {
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 5, y: 5 });
  await sleep(250);
};
const text = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.textContent ?? null`);
const state = async (id) => {
  await click(`.takeover [data-scenario="${id}"]`);
  await settle();
};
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

  // 1. No tiles without cheats; with cheats, both, before the utility tiles.
  check(!(await exists('.nav-tile[data-nav="timeline_view"]')), 'no Timeline tile with cheats off');
  await cheats();
  await settle();
  const order = await evaluate(`[...document.querySelectorAll('.nav-tile')].sort((a, b) => (getComputedStyle(a).order - getComputedStyle(b).order)).map((t) => t.dataset.nav)`);
  check(order.indexOf('timeline_view') >= 0 && order.indexOf('earth_tech') === order.indexOf('timeline_view') + 1, `both tiles show with cheats: ${order.join(',')}`);
  check(order.indexOf('earth_tech') < order.indexOf('achievements'), 'the tiles sit before the utility tiles');

  // 2. Timeline.
  await tile('timeline_view', 'timeline');
  const head = await text('[data-testid="tl-header"]');
  check(head === '2134 · 86 years to arrival (extrapolated) · 3 retirements · retire now: back online 2139', `the header: ${head}`);
  check(await exists('[data-testid="tl-act1"]'), 'the first timeline shows Act 1 before the calendar');
  check(/extrapolated/.test(await text('[data-testid="tl-arrival"]')), 'the arrival reads extrapolated');
  await shot('timeline_first');

  check(!(await exists('[data-testid="tl-ghost"]')), 'no ghost gap before the hover');
  await hover('[data-testid="tl-retire"]');
  check(await exists('[data-testid="tl-ghost"]'), 'hovering Retire draws the ghost gap');
  const pv = await text('[data-testid="tl-header"]');
  check(pv === '2134 → 2139 · 81 years to arrival (extrapolated) · 4 retirements · back online 2139', `the header previews: ${pv}`);
  await shot('timeline_retire_hover');
  await away();
  check(!(await exists('[data-testid="tl-ghost"]')), 'the ghost gap goes with the hover');

  await hover('.tl-cluster');
  check(await exists('[data-testid="tl-cluster-list"]'), 'a +N cluster expands on hover');
  await hover('.tl-cluster-item:nth-child(2)');
  check(await exists('[data-testid="tl-cluster-list"]'), 'the list stays open while hovered');
  await shot('timeline_cluster');
  await away();

  await press('[data-seg="t1g3"]');
  await away();
  check(/5-year gap/.test(await text('[data-testid="tl-detail"]')), 'a clicked gap pins its detail');
  await shot('timeline_gap_pinned');
  await click('.tl-unpin');
  await hover('[data-seg="t1r4"]');
  check(/This run/.test(await text('[data-testid="tl-detail"]')), 'hovering a run previews it');
  await shot('timeline_run_hover');
  await hover('.tl-tech-hit', 0);
  check(/Earth Tech/.test(await text('[data-testid="tl-detail"]')), 'the Earth Tech lane shows each category that year');
  await shot('timeline_tech_hover');
  await away();

  await state('later');
  check(!(await exists('[data-testid="tl-act1"]')), 'a later timeline has no Act 1 band');
  check(/observed/.test(await text('[data-testid="tl-arrival"]')), 'a later timeline reads observed');
  await shot('timeline_later');
  await click('.takeover [data-testid="mock-three"]');
  await settle();
  const rows = await evaluate(`document.querySelectorAll('.tl-row').length`);
  check(rows === 3, `three timelines: ${rows} rows`);
  check(await exists('.tl-row.current .tl-row-hl'), 'the current timeline is highlighted');
  check((await evaluate(`document.querySelectorAll('.tl-deposit').length`)) > 0, 'vault deposits show');
  await shot('timeline_three');
  await click('.takeover [data-testid="mock-three"]');
  await state('first');

  // Retire clicked: mid-retirement, the gap grows live.
  await click('[data-testid="tl-retire"]');
  await sleep(1500);
  const w1 = (await center('[data-seg="t1g4"] .tl-gap-rect'))?.w ?? 0;
  await sleep(1500);
  const w2 = (await center('[data-seg="t1g4"] .tl-gap-rect'))?.w ?? 0;
  check(w2 > w1 && w1 > 0, `the live gap grows: ${w1.toFixed(1)} -> ${w2.toFixed(1)} px`);
  check(/retiring: back online 2139/.test(await text('[data-testid="tl-header"]')), 'the header says back online while retiring');
  await shot('timeline_retiring');
  await state('first');

  // 3. Earth Tech.
  await tile('earth_tech', 'earth-tech');
  const unknown = await evaluate(`document.querySelectorAll('.et-node.unknown').length`);
  check(unknown > 0 && !(await exists('.et-node.seen')), `the first timeline: unreached nodes all ?? (${unknown})`);
  check(/×1\.3 Rationalist/.test(await text('[data-testid="et-active"]')), 'the Rationalist multiplier shows on its own');
  await shot('earth_tech_first');
  await hover('[data-category="energy"] .et-node.next .et-dot');
  await shot('earth_tech_hover_next');
  await hover('[data-category="materials"] .et-node.unknown .et-dot');
  await shot('earth_tech_hover_unknown');
  await away();
  await state('later');
  check((await evaluate(`document.querySelectorAll('.et-node.seen').length`)) > 0, 'a later timeline shows names seen before');
  await shot('earth_tech_later');
  for (const id of ['materials', 'computing']) await click(`[data-category="${id}"] .et-name input`);
  await settle();
  check(await exists('[data-testid="et-hint"]'), 'nothing checked: the spread hint');
  await shot('earth_tech_nothing_checked');
  await click('[data-testid="mock-fire"]');
  await settle();
  check(await exists('[data-testid="et-popup"]'), 'a fired blueprint or project pops up');
  check(/reached/.test(await text('[data-testid="et-feed"]')), 'the unlock has a feed line');
  await shot('earth_tech_unlock_popup');

  // 4. Act 1: the tiles hide and the view closes.
  await state('act1');
  check(!(await exists('.nav-tile[data-nav="timeline_view"]')) && !(await exists('.nav-tile[data-nav="earth_tech"]')), 'Act 1: both tiles hidden');
  check(!(await exists('[data-view="earth-tech"]')), 'Act 1: the open view closed');
  await shot('act1_hidden');
  await click('.mock-views-option [data-scenario="first"]');
  await settle();
  check(await exists('.nav-tile[data-nav="timeline_view"]'), 'back from Act 1 in Options: the tiles return');
  check(!(await exists('[data-view="earth-tech"]')), 'the view closed in Act 1 stays closed when its tile returns');

  // 5. 1280 x 800, dark.
  await send('Emulation.setDeviceMetricsOverride', { width: 1280, height: 800, deviceScaleFactor: 1, mobile: false });
  await evaluate(`document.documentElement.dataset.theme = 'dark'`);
  await settle();
  await tile('timeline_view', 'timeline');
  await hover('[data-testid="tl-retire"]');
  await shot('timeline_first_1280_dark');
  await away();
  await tile('earth_tech', 'earth-tech');
  await click('.takeover [data-scenario="later"]');
  await settle();
  await shot('earth_tech_later_1280_dark');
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
