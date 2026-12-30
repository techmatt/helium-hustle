// 220's browser check and screenshots, against a `vite preview` (HH_URL): the Earth Tech mock
// reworked to Matt's rulings of 2026-12-03. Scenario late_unlocks, cheats on, paused:
//   1. First timeline: four categories (Fringe locked), emblems lit when checked and unlit when
//      not, the three-tile header, Industry's 1,300 branch unpicked with the nav's green dot,
//      no Unlocks log or NEXT callouts, a time-to-go under each open category's next node.
//   2. Hover cards: an unseen node (??, kind, threshold), a reached one (what it gave and when),
//      the waiting branch.
//   3. The collapsible income breakdown: folded, then open (each source's parts, each
//      category's total).
//   4. An emblem toggles its category; picking a part clears the green dot and the next node
//      moves on; a later timeline arrives with Space's 1,200 branch waiting.
//   5. 1280 x 800, dark.
// Shots (HH_SHOTS, default out/220_earth_tech_mock_r2/shots/).
// Run from web/: HH_URL=http://localhost:52782/ node ../experiments/results/220_earth_tech_mock_r2/check.mjs
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check');
const out = resolve(here, '../../../out/220_earth_tech_mock_r2');
const shots = process.env.HH_SHOTS ?? resolve(here, '../../../out/220_earth_tech_mock_r2/shots');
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
const center = (sel) =>
  evaluate(`(() => { const e = document.querySelector(${JSON.stringify(sel)}); if (!e) return null;
    const r = e.getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()`);
const hover = async (sel, dx = 0) => {
  const c = await center(sel);
  if (!c) throw new Error(`nothing to hover at ${sel}`);
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: c.x + dx, y: c.y });
  await sleep(250);
  return c;
};
const press = async (sel, dx = 0) => {
  const c = await hover(sel, dx);
  for (const type of ['mousePressed', 'mouseReleased']) await send('Input.dispatchMouseEvent', { type, x: c.x + dx, y: c.y, button: 'left', clickCount: 1 });
  await sleep(300);
};
const away = async () => {
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 5, y: 5 });
  await sleep(250);
};
const text = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.textContent ?? null`);
/** The visible hover card's text, or null. */
const card = () => evaluate(`[...document.querySelectorAll('.et-card')].find((e) => getComputedStyle(e).display !== 'none')?.textContent ?? null`);
const dot = () => exists('.nav-tile[data-nav="earth_tech"] [data-testid="et-waiting-dot"]');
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
  await click('#speeds button[data-speed="0"]');
  await cheats();
  await settle();
  // A popup from a tick before the pause took (Burnout, say) clicked away.
  await clearModals();

  // 1. First timeline.
  check(await dot(), 'the Earth Tech nav tile shows the green dot (a branch waits)');
  const dotColor = await evaluate(`getComputedStyle(document.querySelector('[data-testid="et-waiting-dot"]')).backgroundColor`);
  const pos = await evaluate(`(() => { const e = document.createElement('span'); e.style.color = 'var(--pos)'; document.body.append(e); const c = getComputedStyle(e).color; e.remove(); return c; })()`);
  check(dotColor === pos, `the dot is green (--pos): ${dotColor}`);
  await click('.nav-tile[data-nav="earth_tech"]');
  await waitFor(`!!document.querySelector('[data-view="earth-tech"]')`, 'the Earth Tech view', 3000);
  await settle();
  await clearModals();
  const cats =await evaluate(`[...document.querySelectorAll('.et-row')].map((r) => r.dataset.category + ':' + r.querySelector('.et-name').textContent)`);
  check(cats.join(',') === 'industry:Industry,space:Space,society:Society,fringe:Fringe', `four categories: ${cats.join(',')}`);
  const em = await evaluate(`[...document.querySelectorAll('.et-emblem')].map((e) => e.dataset.testid.slice(10) + ':' + e.dataset.checked + ':' + (e.disabled ? 'locked' : '') + ':' + (!!e.querySelector('.et-halo')))`);
  check(em.join(',') === 'industry:1::true,space:1::true,society:0::false,fringe:0:locked:false', `emblems lit when checked, unlit when not, Fringe locked: ${em.join(',')}`);
  const fillLit = await evaluate(`document.querySelector('[data-testid="et-emblem-industry"] .et-disc').style.fill`);
  check(/et-fill-industry/.test(fillLit), `a lit emblem is filled in its category's color: ${fillLit}`);
  const tiles = await evaluate(`[...document.querySelectorAll('[data-testid="et-head"] .et-tile .xv-kicker')].map((e) => e.textContent)`);
  check(tiles.join(',') === 'Passive,Focus,Active', `the header's three tiles: ${tiles.join(',')}`);
  const focus = await text('[data-testid="et-focus"]');
  check(/^20%/.test(focus), `Focus at ranks 8, −3, 12: ${focus}`);
  check(/×1\.3 Rationalist/.test(await text('[data-testid="et-active"]')), 'Active shows its Rationalist multiplier');
  check((await evaluate(`[...document.querySelectorAll('[data-category="industry"] .et-n.et-waiting.et-branch')].map((n) => n.dataset.node).join()`)) === 'industry:3', 'Industry 1,300: an unpicked Pick one socket');
  check(/Pick one/i.test(await text('[data-node="industry:3"] .et-pick-one')), 'the socket is labeled Pick one');
  check(!(await exists('[data-testid="et-feed"]')) && !(await exists('[data-testid="et-next"]')), 'no Unlocks log, no NEXT callouts');
  const togo = await evaluate(`[...document.querySelectorAll('[data-testid="et-togo"]')].map((e) => e.closest('.et-row').dataset.category + ':' + e.textContent)`);
  check(togo.length === 3 && /^industry:waits for your pick/.test(togo[0]) && togo.slice(1).every((t) => /to go$/.test(t)), `a time-to-go under each open category's next node: ${togo.join(' | ')}`);
  await shot('earth_tech_first');

  // 2. Hover cards.
  await hover('[data-node="industry:4"] .et-socket');
  await shot('earth_tech_hover_held');
  await hover('[data-node="society:2"] .et-socket');
  const unk = await card();
  check(/\?\? \(a building\)/.test(unk) && /1,100 pts/.test(unk), `an unseen node's card: ?? with its kind and threshold: ${unk}`);
  await shot('earth_tech_hover_unknown');
  await hover('[data-node="industry:1"] .et-socket');
  const got = await card();
  check(/Gave Blueprint: Prefab Habitat · year 21\d\d, day \d+/.test(got), `a reached node's card: what it gave and when: ${got}`);
  await shot('earth_tech_hover_reached');
  await hover('[data-node="industry:3"] .et-socket', -7);
  const wait = await card();
  check(/holds for this timeline/.test(wait), `the waiting branch's card says the pick holds: ${wait}`);
  await shot('earth_tech_hover_branch');
  await away();

  // 3. The breakdown: folded, then open.
  check(!(await exists('[data-testid="et-breakdown"] .fold-body')), 'the income breakdown starts folded');
  await click('[data-testid="et-breakdown"] .fold-head');
  await settle();
  const bd = await text('[data-testid="et-breakdown"]');
  check(/Nationalist rank 8/.test(bd) && /Humanist rank −3.*negative gives nothing/.test(bd) && /× Rationalist multiplier/.test(bd) && /Research labs/.test(bd), 'the breakdown lists Focus by rank and Active by source, then the multiplier');
  const rows = await evaluate(`document.querySelectorAll('[data-testid="et-breakdown"] .et-bycat tbody tr').length`);
  check(rows === 4, `each category's total: ${rows} rows`);
  await evaluate(`document.querySelector('[data-testid="et-breakdown"]').scrollIntoView()`);
  await settle();
  await shot('earth_tech_breakdown');
  await evaluate(`document.querySelector('.takeover-body')?.scrollTo(0, 0)`);

  // 4. An emblem toggles; a pick clears the dot; the later timeline.
  await click('[data-testid="et-emblem-society"]');
  await settle();
  check((await evaluate(`document.querySelector('[data-testid="et-emblem-society"]').dataset.checked`)) === '1', 'clicking an unlit emblem lights it');
  await click('[data-testid="et-emblem-society"]');
  await settle();
  await press('[data-node="industry:3"] .et-socket', 7);
  check((await evaluate(`document.querySelector('[data-node="industry:3"]').dataset.pick`)) === '1', 'a click on a part picks it (Regolith Glass)');
  check(!(await dot()), 'with no branch waiting the green dot goes');
  const ind = await evaluate(`[...document.querySelectorAll('[data-category="industry"] .et-togo')].map((e) => e.textContent).join()`);
  check(/to go$/.test(ind), `Industry's next node moves on: ${ind}`);
  await shot('earth_tech_picked');
  await click('.takeover [data-scenario="later"]');
  await settle();
  check((await evaluate(`document.querySelector('[data-node="industry:3"]').dataset.pick`)) === '0', 'the later timeline arrives with its Industry pick made');
  check((await evaluate(`document.querySelector('[data-node="space:3"]').dataset.state`)) === 'waiting' && (await dot()), 'the later timeline: Space 1,200 waits, the dot is back');
  check((await evaluate(`document.querySelectorAll('.et-n.et-seen').length`)) > 0, 'a later timeline names nodes seen before');
  await shot('earth_tech_later');
  // Mid-retirement still shows the timeline it ends: its pick holds (diff review, 220).
  await click('.takeover [data-scenario="retiring"]');
  await settle();
  await click('.nav-tile[data-nav="earth_tech"]');
  await waitFor(`!!document.querySelector('[data-view="earth-tech"]')`, 'the Earth Tech view', 3000);
  await settle();
  check((await evaluate(`document.querySelector('[data-node="industry:3"]').dataset.pick`)) === '0', 'mid-retirement from the later timeline keeps its pick');
  await click('.takeover [data-scenario="later"]');
  await settle();
  await click('[data-testid="mock-max-ideology"]');
  await settle();
  check(/^60%/.test(await text('[data-testid="et-focus"]')), 'ideology 20/20/20: Focus at 60%');
  await click('[data-testid="mock-max-ideology"]');
  await click('[data-testid="et-emblem-industry"]');
  await click('[data-testid="et-emblem-space"]');
  await settle();
  check(await exists('[data-testid="et-hint"]'), 'nothing checked: the hint');
  await shot('earth_tech_nothing_checked');
  await click('[data-testid="et-emblem-industry"]');
  await click('[data-testid="et-emblem-space"]');

  // 5. 1280 x 800, dark.
  await send('Emulation.setDeviceMetricsOverride', { width: 1280, height: 800, deviceScaleFactor: 1, mobile: false });
  await evaluate(`document.documentElement.dataset.theme = 'dark'`);
  await click('.takeover [data-scenario="first"]');
  await settle();
  await shot('earth_tech_first_1280_dark');
  await hover('[data-node="industry:3"] .et-socket', -7);
  await shot('earth_tech_branch_1280_dark');
  await away();
  const over = await evaluate(`(() => { const b = document.querySelector('.takeover-body'); return b ? b.scrollWidth - b.clientWidth : 0; })()`);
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
