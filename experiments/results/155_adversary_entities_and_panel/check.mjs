// 155's browser check against a `vite preview` build (HH_URL): the done-when path in the
// page. From scenario `everything` (cheats on), the save is given 1 speculator fund at 1,000
// pressure (one fund's band: the count holds) and Speculator Analysis, then reloaded: the
// left column's Adversaries block and the Speculators card show the count; a program running
// Disrupt Speculators lowers it by one; with the program cleared and no launches, a jump
// ahead lets the pressure fall and the count returns to 0 (the card stays, at 0). The right
// panel: the scene art at its foot, Recent Activity above it cut off with "Show all".
// Shots to SHOTS (default this results folder) and the Drive folder.
//   HH_URL=http://localhost:<port>/ node experiments/results/155_adversary_entities_and_panel/check.mjs
import { copyFileSync, mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const url = pageUrl('check');
const OUT = 'out/155_adversary_entities_and_panel';
const SHOTS = resolve(process.env.SHOTS ?? 'experiments/results/155_adversary_entities_and_panel');
const DRIVE = process.env.HH_SHARED_SHOTS; // 253: opt-in; shots stay in this folder (CLAUDE.md, Screenshots)
mkdirSync(SHOTS, { recursive: true });
const b = await launch({ width: 1440, height: 900, profileRoot: resolve(`${OUT}/profile`) });
const { evaluate } = b;
const d = driver(b, { url, settle: 500 });
const { waitFor, click, setValue, load, debugMenu, cheats, readStory, autoStory, panel, speed, runOnly, exists } = d;
const results = [];
const check = (ok, what) => {
  results.push(`${ok ? 'PASS' : 'FAIL'} ${what}`);
  console.log(`${ok ? 'PASS' : 'FAIL'} ${what}`);
};
const shot = async (name, clip) => {
  const file = resolve(SHOTS, `155_${name}.png`);
  await capture(b, file, clip ? { clip: { ...clip, scale: 1 } } : {});
  try {
    if (DRIVE) copyFileSync(file, `${DRIVE}/155_${name}.png`);
  } catch (e) {
    console.log(`no Drive copy: ${e.message}`);
  }
};
const rect = (sel) => evaluate(`(() => { const r = document.querySelector(${JSON.stringify(sel)})?.getBoundingClientRect(); return r ? { x: r.x, y: r.y, width: r.width, height: r.height } : null; })()`);
const tracker = () => evaluate(`document.querySelector('[data-testid="adversary-tracker"] [data-adversary="speculators"] .adv-row-count')?.textContent ?? null`);
const cardCount = () => evaluate(`(() => { const c = document.querySelector('[data-testid="adversary-speculators"]'); return c ? Number(c.dataset.count) : null; })()`);

try {
  await load(url);
  await readStory();
  await debugMenu();
  await setValue('#scenario', 'everything');
  await click('#start-scenario');
  await sleep(800);
  await autoStory();
  await speed(0);
  await sleep(600);
  // The save, given one fund in its band and Speculator Analysis bought this run.
  const patched = await evaluate(`(() => {
    const save = JSON.parse(localStorage.getItem('hh.save'));
    const st = JSON.parse(save.state);
    st.career.adversaries = { speculators: { pressure: '1000', count: 1 } };
    if (!st.run.research.includes('speculator_analysis')) st.run.research.push('speculator_analysis');
    st.run.research.sort();
    save.state = JSON.stringify(st);
    localStorage.setItem('hh.save', JSON.stringify(save));
    // As if another tab took the career: this one stands down and writes no save on
    // leaving (pagehide), so the reload reads the patched one.
    window.dispatchEvent(new StorageEvent('storage', { key: 'hh.save' }));
    const back = JSON.parse(JSON.parse(localStorage.getItem('hh.save')).state);
    return back.career.adversaries.speculators.count === 1 && back.run.research.includes('speculator_analysis');
  })()`);
  check(patched, 'the save took the patch');
  await load(url);
  await autoStory();
  await speed(0);
  await sleep(600);
  check((await tracker()) === '1 fund', `the left column's Adversaries block shows Speculators at 1 fund: ${await tracker()}`);
  await click('[data-testid="adversary-tracker"] [data-adversary="speculators"]');
  await sleep(300);
  check((await cardCount()) === 1, `the tracker opens the view; the Speculators card counts 1: ${await cardCount()}`);
  const card = await evaluate(`document.querySelector('[data-testid="adversary-speculators"]')?.textContent ?? ''`);
  check(/Every unit of cargo you launch/.test(card) && /Disrupt Speculators drives out one fund/.test(card), 'the card says what draws them and lists the unlocked Disrupt');
  const placeholder = await exists('[data-testid="adv-art-speculators"][data-placeholder]');
  check(placeholder, 'the portrait is the placeholder (no pick yet)');
  const c = await rect('[data-testid="adversary-speculators"]');
  await shot('adversaries_card', c && { x: c.x - 8, y: c.y - 8, width: c.width + 16, height: c.height + 16 });
  await evaluate(`document.querySelector('[data-testid="adversary-tracker"]').scrollIntoView({ block: 'end' })`);
  await sleep(200);
  const l = await rect('[data-testid="adversary-tracker"]');
  await shot('left_tracker', l && { x: l.x - 4, y: l.y - 40, width: l.width + 8, height: l.height + 48 });

  // Disrupt Speculators in program A: the count falls by one on its first run.
  await runOnly('disrupt_speculators', ['x']);
  await speed(1);
  await waitFor(`!!document.querySelector('[data-testid="events-activity"] li[data-kind="adversary_driven_out"]')`, 'a fund driven out', 20000);
  await speed(0);
  await sleep(300);
  await panel('adversaries');
  const after = await cardCount();
  check(after === 0, `Disrupt Speculators drove the fund out: count ${after}`);
  // Two months more of it: a fund keeps coming back while pressure is past the mark, and
  // is driven out again (lines for Recent Activity).
  await cheats();
  await setValue('#cheat-days', '60');
  await click('#cheat-jump');
  await sleep(300);
  await readStory();

  // No program, no launches: the pressure falls and the count stays at 0 (a fund that
  // re-arrives while pressure is still past the mark drifts off again as it falls).
  await click('.prog-tabs button[data-program="0"]', 'program A tab');
  if (await exists('.prog-procs button[title="Clear this program"]')) await click('.prog-procs button[title="Clear this program"]', 'clear program');
  await cheats();
  // In steps, reading any popup on the way (a waiting one refuses the next jump).
  for (let i = 0; i < 8; i++) {
    await setValue('#cheat-days', '120');
    await click('#cheat-jump');
    await sleep(300);
    await readStory();
    if (await exists('[data-testid="summary"]')) break;
    await cheats();
  }
  await speed(0);
  await panel('adversaries');
  await sleep(400);
  const end = await cardCount();
  const pressure = await evaluate(`document.querySelector('[data-testid="adversary-speculators"] .bar-label')?.textContent ?? ''`);
  check(end === 0, `after a long stretch with no launches the count is back to 0 (card kept at 0): ${end}, pressure ${pressure}`);
  check((await tracker()) === null, 'the left block hides once the count is 0 and pressure is not building');
  const lines = await evaluate(`[...document.querySelectorAll('[data-testid="events-activity"] li')].filter((li) => /fund/.test(li.textContent)).map((li) => li.textContent)`);
  writeFileSync(`${OUT}/activity_funds.json`, JSON.stringify(lines, null, 1));

  // The right panel: scene art at the foot, Recent Activity above it cut off.
  const lay = await evaluate(`(() => {
    const c = document.querySelector('.col-right');
    const col = c.getBoundingClientRect();
    const art = document.querySelector('.col-right > .horizon')?.getBoundingClientRect();
    const list = document.querySelector('[data-testid="activity-list"]');
    const lr = list?.getBoundingClientRect();
    // The column's content bottom (it scrolls when even the shortest list can't fit).
    return { colBottom: col.top - c.scrollTop + c.scrollHeight, artTop: art?.top ?? null, artBottom: art?.bottom ?? null, listBottom: lr?.bottom ?? null,
      clipped: list ? list.scrollHeight > list.clientHeight + 1 : null, more: !!document.querySelector('[data-testid="activity-show-all"]'),
      leftArt: !!document.querySelector('.col-left .horizon'), items: list?.children.length ?? 0 };
  })()`);
  check(lay.artBottom !== null && Math.abs(lay.artBottom - lay.colBottom) < 3 && !lay.leftArt, `the scene art sits at the right panel's foot, none in the left column: ${JSON.stringify(lay)}`);
  check(lay.clipped && lay.more && lay.listBottom <= lay.artTop + 1, `Recent Activity is cut off above the art with Show all (${lay.items} lines)`);
  // A taller window: the list grows into the height left, the column needs no scroll, and
  // the art still sits at the foot with Recent Activity's filter just above it.
  await b.send('Emulation.setDeviceMetricsOverride', { width: 1440, height: 1300, deviceScaleFactor: 1, mobile: false });
  await sleep(500);
  const tall = await evaluate(`(() => {
    const c = document.querySelector('.col-right');
    const art = c.querySelector(':scope > .horizon').getBoundingClientRect();
    const fold = document.querySelector('[data-testid="events-activity"]').getBoundingClientRect();
    const list = document.querySelector('[data-testid="activity-list"]');
    return { scrolls: c.scrollHeight > c.clientHeight + 1, gap: Math.round(art.top - fold.bottom), artAtFoot: Math.abs(art.bottom - c.getBoundingClientRect().bottom) < 3,
      listH: Math.round(list.getBoundingClientRect().height), clipped: list.scrollHeight > list.clientHeight + 1 };
  })()`);
  check(!tall.scrolls && tall.artAtFoot && tall.gap < 30 && tall.listH > 150 && tall.clipped, `in a 1300 px window Recent Activity fills the height left above the art: ${JSON.stringify(tall)}`);
  const tr = await rect('.col-right');
  await shot('right_panel_tall', tr);
  await b.send('Emulation.clearDeviceMetricsOverride', {});
  await sleep(500);
  await evaluate(`(() => { const c = document.querySelector('.col-right'); c.scrollTop = c.scrollHeight; })()`);
  await sleep(200);
  const r = await rect('.col-right');
  await shot('right_panel', r);
  await click('[data-testid="activity-show-all"]');
  await sleep(300);
  const open = await evaluate(`(() => { const l = document.querySelector('[data-testid="activity-list"]'); return l.scrollHeight <= l.clientHeight + 1; })()`);
  check(open, 'Show all lets the list run its full length');
  await click('[data-testid="activity-show-all"]');
  await shot('page', null);
} catch (e) {
  check(false, `error: ${e.message}`);
} finally {
  writeFileSync(`${OUT}/check.txt`, results.join('\n') + '\n');
  b.close();
}
