// 268's browser check, against a `vite preview` (HH_URL): Earth Tech's 12 shared rows. 1.6's
// checkpoint, its quest completed and a day played (the calendar starts), or with a stale
// checkpoint Set current quest's scout to 1.7; then 150,000 Earth Tech granted and a day
// played, so the three open tracks reach into their rows (Society its Axiom node, row 8).
//   1. Four tracks of 12 slots each (nodes plus empty slots), every slot k at the same x in
//      every track and under the shared scale's mark k; the scale's 12 marks; no threshold
//      under a node.
//   2. Empty slots: one in Society (row 3), two in Fringe (rows 5 and 7).
//   3. The Society Axiom's hover card: "Axiom", its row, "+ add-on".
// Shots go to out/268_earth_tech_row_grid/shots (the executor's own checks; CLAUDE.md,
// Screenshots). Run from web/: HH_URL=http://localhost:PORT/ node ../experiments/results/268_earth_tech_row_grid/check.mjs
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check');
const out = resolve(here, '../../../out/268_earth_tech_row_grid');
const shots = process.env.HH_SHOTS ?? resolve(out, 'shots');
mkdirSync(shots, { recursive: true });
const b = await launch({ width: 1920, height: 1080, profileRoot: resolve(out, 'profile') });
const { evaluate, send } = b;
const { waitFor, exists, click, setValue, load, cheats, grant } = driver(b, { url, settle: 700 });
const failures = [];
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures.push(what);
};
const shot = (name) => capture(b, resolve(shots, `${name}.png`));
const settle = () => sleep(400);
const key = (k) => evaluate(`window.dispatchEvent(new KeyboardEvent('keydown', { key: ${JSON.stringify(k)}, bubbles: true }))`);
const clearModals = async () => {
  for (let i = 0; i < 30; i++) {
    if (await exists('[data-testid="scene"]')) await key('Escape');
    else if (await exists('[data-testid="story-next"]')) await click('[data-testid="story-next"]');
    else if (await exists('[data-testid="continue"]')) await click('[data-testid="continue"]');
    else break;
    await settle();
  }
};
const jump = async (days) => {
  await evaluate(`window.hhDebug.cheat({ kind: 'set_boredom', amount: '0' })`);
  await evaluate(`window.hhDebug.jump(${days})`);
  await settle();
  await clearModals();
};

try {
  await load();
  await settle();
  await clearModals();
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
  await jump(1);
  await waitFor(`!!document.querySelector('[data-testid="calendar-strip"]')`, 'the calendar', 10000);
  await grant('earth_tech_points', 150000);
  await jump(1);
  await key('Escape');
  if (!(await exists('[data-takeover="earth_lab"]'))) await click('.nav-tile[data-nav="earth_lab"]');
  await waitFor(`!!document.querySelector('[data-takeover="earth_lab"] [data-view="earth-tech"]')`, 'the Earth Tech view', 3000);
  await settle();

  // 1. The grid: each track's slots by row, their x centers, and the scale's.
  const grid = await evaluate(`(() => {
    const cx = (e) => { const r = e.getBoundingClientRect(); return Math.round((r.left + r.width / 2) * 10) / 10; };
    const rows = [...document.querySelectorAll('.et-rows .et-row')].map((row) => {
      const slots = [...row.querySelectorAll('.et-chain > .et-n, .et-chain > .et-slot-empty')].map((e) => ({
        empty: e.classList.contains('et-slot-empty'),
        row: e.dataset.slot ? Number(e.dataset.slot) : null,
        id: e.dataset.node ?? null,
        x: cx(e.querySelector('svg') ?? e),
      }));
      return { track: row.dataset.category, slots };
    });
    const marks = [...document.querySelectorAll('.et-scale-mark')].map((e) => ({ text: e.textContent, x: cx(e) }));
    return { rows, marks, nmeta: document.querySelectorAll('.et-chain .et-nmeta').length };
  })()`);
  check(grid.rows.length === 4, `four tracks: ${grid.rows.map((r) => r.track).join(', ')}`);
  for (const r of grid.rows) check(r.slots.length === 12, `${r.track}: 12 slots (${r.slots.length})`);
  check(grid.marks.length === 12, `the shared scale: 12 marks (${grid.marks.map((m) => m.text).join(' ')})`);
  check(grid.nmeta === 0, 'no threshold under a node');
  let worst = 0;
  for (let k = 0; k < 12; k++) {
    const xs = grid.rows.map((r) => r.slots[k]?.x ?? NaN).concat(grid.marks[k]?.x ?? NaN);
    worst = Math.max(worst, Math.max(...xs) - Math.min(...xs));
  }
  check(worst <= 1.5, `slot k lines up across tracks and under scale mark k (worst spread ${worst} px)`);
  // 2. Empty slots where the content leaves rows empty.
  const empties = Object.fromEntries(grid.rows.map((r) => [r.track, r.slots.filter((s) => s.empty).map((s) => s.row)]));
  console.log(`empty slots: ${JSON.stringify(empties)}`);
  check(JSON.stringify(empties.society) === '[3]', 'Society: row 3 empty');
  check(JSON.stringify(empties.fringe) === '[5,7]', 'Fringe: rows 5 and 7 empty');
  check(empties.industry.length === 0 && empties.space.length === 0, 'Industry and Space: no empty slot');
  await shot('grid');
  // 3. The Society Axiom's card.
  const c = await evaluate(`(() => { const s = document.querySelector('.et-n[data-node="society_axiom"] .et-socket');
    if (!s) return null; const r = s.getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()`);
  if (c) {
    await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: c.x, y: c.y });
    await sleep(300);
    const card = await evaluate(`[...document.querySelectorAll('.et-card')].find((e) => getComputedStyle(e).display !== 'none')?.textContent ?? ''`);
    console.log(`card: ${card}`);
    check(/Axiom/.test(card) && /Row 8/.test(card) && /\+ add-on/.test(card), "the Axiom node's card: kind, row, + add-on");
    await shot('axiom_card');
  } else check(false, 'the Society Axiom node is drawn');
  // 4. The first track's cards open downward, clear of the view's top (the scale sits above it).
  const e = await evaluate(`(() => { const s = document.querySelector('.et-n[data-node="electrochemistry"] .et-socket');
    if (!s) return null; const r = s.getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2, bottom: r.bottom }; })()`);
  if (e) {
    await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: e.x, y: e.y });
    await sleep(300);
    const top = await evaluate(`(() => { const c = [...document.querySelectorAll('.et-card')].find((x) => getComputedStyle(x).display !== 'none'); return c ? c.getBoundingClientRect().top : null; })()`);
    check(top !== null && top >= e.bottom - 1, `Industry's card opens below its node (card top ${top}, node bottom ${e.bottom})`);
    await shot('industry_card');
  } else check(false, 'Electrochemistry is drawn');
  // Dark theme, for a look.
  await evaluate(`document.documentElement.dataset.theme = 'dark'`);
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 5, y: 5 });
  await settle();
  await shot('grid_dark');
} catch (e) {
  failures.push(String(e?.stack ?? e));
  console.log(`FAIL ${e?.stack ?? e}`);
  await shot('error').catch(() => {});
} finally {
  await b.close();
}
console.log(failures.length ? `${failures.length} failed` : 'all ok');
process.exit(failures.length ? 1 : 0);
