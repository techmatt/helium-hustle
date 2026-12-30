// 224's browser check and screenshots, against a `vite preview` (HH_URL): Earth Tech made real
// (the engine's `View.earth_tech` behind the 220 view) and the Cortex's queued build. Cheats on,
// paused. First scenario `cortex` (1,500 Insight; it runs no timeline, so Earth Tech says so):
// part 5 below. Then 1.6's saved checkpoint, its quest completed and a day played (the calendar
// starts), or with a stale checkpoint Set current quest's scout to 1.7: parts 1 to 4.
//   1. The `earth_lab` tile reads Earth Tech and opens the view as a takeover: four tracks
//      (Fringe locked, its emblem disabled), the three tiles, the nothing-ticked hint.
//   2. The funnel to 50% (− / +), Industry ticked, 20 days: the funnel's Earth Tech a day and
//      Industry's rate above the others'.
//   3. A research boost (cheat) and the funnel at 100% to Industry until its 1,300 "Pick one"
//      waits: the nav's green dot, then a pick clears it.
//   4. Dark theme (data-theme only: a screenshot, not a contrast read).
//   5. The Cortex: every point spent, one removed (pending: stays lit, marked), one added with
//      no point free now (queued), a split switched; the header's queued line; hover cards.
// Shots (HH_SHOTS, default out/224_earth_tech_real/shots/), copied to the shared screenshots folder as
// 224_<name>.png. Run from web/: HH_URL=http://localhost:60241/ node ../experiments/results/224_earth_tech_real/check.mjs
import { copyFileSync, existsSync, mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check');
const out = resolve(here, '../../../out/224_earth_tech_real');
const shots = process.env.HH_SHOTS ?? resolve(here, '../../../out/224_earth_tech_real/shots');
const shared = process.env.HH_SHARED_SHOTS; // 253: opt-in; else shots stay in out/ (docs/rulings/ui.md)
mkdirSync(shots, { recursive: true });
const b = await launch({ width: 1920, height: 1080, profileRoot: resolve(out, 'profile') });
const { evaluate, send } = b;
const { waitFor, exists, click, setValue, load, debugMenu, cheats } = driver(b, { url, settle: 700 });
const failures = [];
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures.push(what);
};
const shot = async (name) => {
  const file = resolve(shots, `${name}.png`);
  await capture(b, file);
  if (shared && existsSync(dirname(shared))) copyFileSync(file, `${shared}/224_${name}.png`);
};
const settle = () => sleep(400);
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
const press = async (sel, button = 'left', dx = 0) => {
  const c = await hover(sel, dx);
  for (const type of ['mousePressed', 'mouseReleased']) await send('Input.dispatchMouseEvent', { type, x: c.x + dx, y: c.y, button, clickCount: 1 });
  await sleep(300);
};
const away = async () => {
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 5, y: 5 });
  await sleep(250);
};
const text = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.textContent ?? null`);
const card = () => evaluate(`[...document.querySelectorAll('.et-card')].find((e) => getComputedStyle(e).display !== 'none')?.textContent ?? null`);
const dot = () => exists('.nav-tile[data-nav="earth_lab"] [data-testid="et-waiting-dot"]');
const day = () => evaluate(`Number(document.getElementById('day')?.dataset.day ?? -1)`);
const clearModals = async () => {
  for (let i = 0; i < 30; i++) {
    if (await exists('[data-testid="scene"]')) await key('Escape');
    else if (await exists('[data-testid="story-next"]')) await click('[data-testid="story-next"]');
    else if (await exists('[data-testid="continue"]')) await click('[data-testid="continue"]');
    else break;
    await settle();
  }
};
/** Jumps `days` days, boredom held at 0 first so no run retires on the way. */
const jump = async (days) => {
  await evaluate(`window.hhDebug.cheat({ kind: 'set_boredom', amount: '0' })`);
  await evaluate(`window.hhDebug.jump(${days})`);
  await settle();
  await clearModals();
};
const openEarthTech = async () => {
  if (!(await exists('[data-takeover="earth_lab"]'))) await click('.nav-tile[data-nav="earth_lab"]');
  await waitFor(`!!document.querySelector('[data-takeover="earth_lab"] [data-view="earth-tech"]')`, 'the Earth Tech view', 3000);
  await settle();
};

try {
  await load();
  await settle();
  await clearModals();
  await debugMenu();
  await setValue('#scenario', 'cortex');
  await click('#start-scenario');
  await waitFor(`/^Year \\d/.test(document.getElementById('day')?.textContent ?? '')`, 'the scenario', 10000);
  await settle();
  await clearModals();
  await click('#speeds button[data-speed="0"]');
  await cheats();
  await settle();
  await clearModals();
  // The scenario runs no timeline (Act 2's quests done by hand, no calendar): its Earth Tech
  // view is the "no timeline" line. The Cortex's part plays here; Earth Tech's on a real Act 2.
  await openEarthTech();
  check(/no timeline is running/.test((await text('[data-view="earth-tech"]')) ?? ''), 'no timeline: the view says so');
  await key('Escape');
  await settle();
  await cortexPart();

  // Act 2 for real: 1.6's checkpoint, its quest completed (the reveal starts the calendar), or
  // when the checkpoint is stale the scout's play to 1.7.
  await key('Escape');
  await cheats();
  const label = await evaluate(`[...document.querySelectorAll('#set-quest option')].find((o) => o.value === 'qdeep_space_telescope')?.textContent ?? ''`);
  console.log(`1.6 in Set current quest: ${label}`);
  if (/checkpoint/.test(label) && !/stale/.test(label)) {
    await setValue('#set-quest', 'qdeep_space_telescope');
    await sleep(4000);
    await waitFor(`/^Year \\d/.test(document.getElementById('day')?.textContent ?? '')`, 'the checkpoint', 20000);
    await settle();
    await clearModals();
    await evaluate(`window.hhDebug.cheat({ kind: 'complete_quest' })`);
  } else {
    await setValue('#set-quest', 'qcountdown');
    await sleep(1000);
    await waitFor(`document.getElementById('pilot-status')?.dataset.running !== '1'`, 'the scout to 1.7', 600000);
  }
  await settle();
  await clearModals();
  await evaluate(`document.querySelector('#speeds button[data-speed="0"]')?.click()`);
  // The calendar starts at the day's end (hh-core timeline::tick): one day.
  await jump(1);
  await waitFor(`!!document.querySelector('[data-testid="calendar-strip"]')`, 'the calendar', 10000);
  await earthTechPart();
} catch (e) {
  failures.push(String(e?.stack ?? e));
  console.log(`FAIL ${e?.stack ?? e}`);
  await shot('error').catch(() => {});
} finally {
  await b.close();
}
console.log(failures.length ? `${failures.length} failed` : 'all ok');
process.exit(failures.length ? 1 : 0);

async function earthTechPart() {
  // 1. The tile and the fresh view.
  check((await text('.nav-tile[data-nav="earth_lab"]'))?.includes('Earth Tech'), 'the earth_lab tile reads Earth Tech');
  check(!(await exists('.nav-tile[data-nav="earth_tech"]')), 'no cheats-only Earth Tech mock tile');
  await openEarthTech();
  const rows = await evaluate(`[...document.querySelectorAll('.et-row')].map((r) => r.dataset.category)`);
  check(rows.join() === 'industry,space,society,fringe', `four tracks: ${rows}`);
  check(await evaluate(`document.querySelector('[data-testid="et-emblem-fringe"]').disabled`), 'Fringe is locked: its emblem is disabled');
  check(/Opens with/.test((await text('.et-row[data-category="fringe"] .et-rate')) ?? ''), `Fringe says what opens it: ${await text('.et-row[data-category="fringe"] .et-rate')}`);
  check(await exists('[data-testid="et-hint"]'), 'nothing ticked: the hint shows');
  check(!(await exists('[data-testid="mock-bar"]')), 'no MOCK strip');
  check(/Placeholder: numbers/.test(await evaluate(`document.querySelector('.et-card')?.textContent ?? ''`)), 'the hover card marks placeholder numbers');
  check(/No upgrades on this track yet/.test((await text('.et-row[data-category="fringe"]')) ?? ''), 'Fringe has no upgrades yet');
  const soc0 = await evaluate(`document.querySelector('.et-row[data-category="society"] .et-n')?.dataset.node ?? null`);
  check(soc0 === 'introspection', `Society's first upgrade is Introspection: ${soc0}`);
  check(!(await exists('[data-takeover-button="cortex"]')), 'no Cortex button before Introspection');
  await shot('earth_tech_fresh');

  // 2. The funnel at 50% to Industry.
  for (let i = 0; i < 5; i++) await click('[data-testid="et-funnel-up"]');
  await settle();
  check((await text('[data-testid="et-funnel"]')) === '50%', `the funnel steps to 50%: ${await text('[data-testid="et-funnel"]')}`);
  await click('[data-testid="et-emblem-industry"]');
  await settle();
  check((await evaluate(`document.querySelector('[data-testid="et-emblem-industry"]').dataset.checked`)) === '1', 'Industry ticked');
  check(await exists('[data-testid="et-targets"]'), 'the targets line replaces the hint');
  const d0 = await day();
  await jump(20);
  check((await day()) >= d0 + 20, `20 days played: ${d0} -> ${await day()}`);
  await openEarthTech();
  const funnelRate = await text('[data-testid="et-funnel-rate"]');
  const ind = Number.parseFloat((await text('[data-testid="et-rate-industry"]')) ?? '0');
  const spc = Number.parseFloat((await text('[data-testid="et-rate-space"]')) ?? '0');
  check(Number.parseFloat(funnelRate ?? '0') > 0, `the funnel makes Earth Tech: ${funnelRate}`);
  check(ind > spc, `Industry's rate beats Space's: ${ind} vs ${spc}`);
  await hover('.et-row[data-category="industry"] .et-n:first-of-type .et-socket');
  await shot('earth_tech_funnel50');
  await away();
  await click('[data-testid="et-breakdown"] button');
  await settle();
  check(await exists('[data-testid="et-breakdown"] [data-source="tracks"]'), 'the breakdown opens: by source and by track');
  await evaluate(`document.querySelector('[data-testid="et-breakdown"]').scrollIntoView()`);
  await shot('earth_tech_breakdown');
  await click('[data-testid="et-breakdown"] button');
  await evaluate(`document.querySelector('[data-view="earth-tech"]').scrollIntoView()`);

  // 3. A "Pick one": a research boost and the funnel at 100% to Industry.
  await evaluate(`window.hhDebug.cheat({ kind: 'boost', production: '1', research: '50', boredom: '1' })`);
  for (let i = 0; i < 5; i++) await click('[data-testid="et-funnel-up"]');
  await settle();
  let waiting = false;
  for (let i = 0; i < 40 && !waiting; i++) {
    await jump(15);
    waiting = await exists('.et-row[data-category="industry"] [data-state="waiting"]');
    if (!waiting) await openEarthTech();
    waiting = await exists('.et-row[data-category="industry"] [data-state="waiting"]');
  }
  await openEarthTech();
  check(waiting, `Industry's Pick one waits (${await text('[data-testid="et-points-industry"]')})`);
  if (waiting) {
    check(await dot(), "the nav's green dot shows while it waits");
    const sock = '.et-row[data-category="industry"] [data-state="waiting"] .et-socket';
    const behind = await text('.et-row[data-category="industry"] [data-testid="et-togo"]');
    check(/waits for the pick at 1,300/.test(behind ?? ''), `the next upgrade waits for the pick, whatever its points: ${behind}`);
    await hover(sock, -8);
    check(/Click to pick/.test((await card()) ?? ''), `hovering a part offers the pick: ${await card()}`);
    await shot('earth_tech_pick_waiting');
    const id = await evaluate(`document.querySelector('.et-row[data-category="industry"] [data-state="waiting"]').dataset.node`);
    await press(sock, 'left', -8);
    await settle();
    const picked = await evaluate(`document.querySelector('[data-node="${id}"]')?.dataset.pick ?? ''`);
    check(picked !== '', `a click picks a part: ${picked}`);
    // The dot follows the engine's `waiting`: past 1,600 already, Power's pick waits next.
    const still = await exists('[data-state="waiting"]');
    check((await dot()) === still, `the green dot shows only while a pick waits (another waits: ${still})`);
    await hover(`[data-node="${id}"] .et-socket`);
    check(/Reached \d{4}, day \d+/.test((await card()) ?? ''), `the card dates it: ${await card()}`);
    await shot('earth_tech_picked');
    await away();
  }
  // Society's Introspection (50 points, kept for good) opens the Cortex: Society's passive
  // alone gets there (0.5 a day), 80 days on.
  await jump(80);
  await openEarthTech();
  await evaluate(`document.activeElement?.blur?.()`);
  const intro = await evaluate(`document.querySelector('[data-node="introspection"]')?.dataset.state ?? null`);
  check(intro === 'reached', `Society's Introspection is reached: ${intro} (${await text('[data-testid="et-points-society"]')})`);
  await hover('[data-node="introspection"] .et-socket');
  const introCard = (await text('[data-node="introspection"] .et-card')) ?? '';
  check(/Kept for good/.test(introCard) && /Cortex/.test(introCard), `its card: ${introCard}`);
  await shot('earth_tech_introspection');
  await away();
  check(await exists('[data-takeover-button="cortex"]'), 'the Cortex button shows once Introspection is reached');

  // 4. Dark.
  await evaluate(`document.documentElement.dataset.theme = 'dark'`);
  await settle();
  await shot('earth_tech_dark');
  await evaluate(`document.documentElement.dataset.theme = 'light'`);
  await settle();
  await key('Escape');
  await settle();
}

async function cortexPart() {
  // 5. The Cortex's queued build.
  await click('[data-takeover-button="cortex"]');
  await waitFor(`!!document.querySelector('[data-testid="cortex"]')`, 'the Cortex view', 3000);
  await settle();
  const tp = async () => Number(await text('#cortex-tp'));
  // Spend every point: buyable plain nodes by their disc, splits by their first part.
  for (let i = 0; i < 80 && (await tp()) > 0; i++) {
    const hit = await evaluate(`(() => {
      const n = [...document.querySelectorAll('.cx-node[data-state="buyable"], .cx-node[data-state="partial"]')][0];
      if (!n) return null;
      const t = n.querySelector('[data-part="0"]') ?? n.querySelector('.cx-disc');
      t.dispatchEvent(new MouseEvent('click', { bubbles: true }));
      return n.dataset.node;
    })()`);
    if (!hit) break;
    await sleep(120);
  }
  check((await tp()) === 0, `every point spent: ${await tp()} free`);
  // Remove a removable owned node: pending, it stays lit.
  // The first owned plain node whose removal isn't blocked (a blocked one only flashes why).
  const owned = await evaluate(`[...document.querySelectorAll('.cx-node[data-state="owned"]:not(.cx-split)')].map((n) => n.dataset.node).reverse()`);
  let removed = null;
  for (const id of owned) {
    await evaluate(`document.querySelector('[data-node="${id}"]').dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true }))`);
    await sleep(150);
    if ((await evaluate(`document.querySelector('[data-node="${id}"]').dataset.pending`)) === 'removing') {
      removed = id;
      break;
    }
  }
  await settle();
  const rem = removed && (await evaluate(`(() => { const e = document.querySelector('[data-node="${removed}"]'); return { pending: e.dataset.pending, owned: e.classList.contains('cx-owned') || e.classList.contains('cx-partial') }; })()`));
  check(rem?.pending === 'removing' && rem.owned, `a removal is pending and stays lit: ${removed} ${JSON.stringify(rem)}`);
  check(/Queued for your next retirement/.test((await text('[data-testid="cortex-queued"]')) ?? ''), `the header says what is queued: ${await text('[data-testid="cortex-queued"]')}`);
  // Add another with no point free now: queued.
  const added = await evaluate(`(() => {
    const n = [...document.querySelectorAll('.cx-node[data-state="buyable"]:not(.cx-split)')].find((x) => x.dataset.node !== ${JSON.stringify(removed)});
    if (!n) return null;
    n.querySelector('.cx-disc').dispatchEvent(new MouseEvent('click', { bubbles: true }));
    return n.dataset.node;
  })()`);
  await settle();
  check(!!added && (await evaluate(`document.querySelector('[data-node="${added}"]').dataset.pending`)) === 'adding', `an addition with no point free now is queued: ${added}`);
  // Switch a split, if one is owned.
  const split = await evaluate(`document.querySelector('.cx-node.cx-split[data-state="owned"]')?.dataset.node ?? null`);
  if (split) {
    await evaluate(`document.querySelector('[data-node="${split}"] [data-part="1"]').dispatchEvent(new MouseEvent('click', { bubbles: true }))`);
    await settle();
    check((await evaluate(`document.querySelector('[data-node="${split}"]').dataset.pending`)) === 'switching', `a split's switch is queued: ${split}`);
  }
  await shot('cortex_pending');
  if (removed) {
    await hover(`[data-node="${removed}"]`);
    const tip = await text('[data-testid="cortex-tip"]');
    check(/Removing at your next retirement: works until then/.test(tip ?? ''), `the removal's tip: ${tip}`);
    await shot('cortex_tip_removing');
  }
  if (added) {
    await hover(`[data-node="${added}"]`);
    const tip = await text('[data-testid="cortex-tip"]');
    check(/Adding: waits for a free point or your next retirement/.test(tip ?? ''), `the addition's tip: ${tip}`);
    await shot('cortex_tip_adding');
  }
  await away();
  await evaluate(`document.documentElement.dataset.theme = 'dark'`);
  await settle();
  await shot('cortex_pending_dark');
  await evaluate(`document.documentElement.dataset.theme = 'light'`);
  await key('Escape');
  await settle();
}
