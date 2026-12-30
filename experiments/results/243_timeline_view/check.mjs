// 243's browser check and screenshots, against a `vite preview` (HH_URL): the real Timeline
// view in timeline 1 mid-Act 2, and in timeline 2 with Compare on. Cheats on. Route: 2.1's
// checkpoint (2120, Act 1's runs in its chronicle), played on by the live autoplayer (Skilled,
// Click through, 200x) with a hand retirement from the view's own Retire (two-step) and one
// from the Retirement panel; shots in the 2150s (the view, the retire preview, a chart
// toggle, hover cards); then played to the fall (the battle, the story, the summary clicked
// through) and timeline 2 played on with two retirements to the 2130s, shot with Compare on.
// Run from web/: HH_URL=http://localhost:54948/ node ../experiments/results/243_timeline_view/check.mjs
import { copyFileSync, existsSync, mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check');
const out = resolve(here, '../../../out/243_timeline_view');
const shots = resolve(here, '../../../out/243_timeline_view/shots');
const shared = process.env.HH_SHARED_SHOTS; // 253: opt-in; else shots stay in out/ (docs/rulings/ui.md)
mkdirSync(shots, { recursive: true });
const b = await launch({ width: 1920, height: 1080, profileRoot: resolve(out, 'profile') });
const { evaluate, send } = b;
const { waitFor, exists, click, setValue, load, debugMenu, cheats, panel } = driver(b, { url, settle: 700 });
const failures = [];
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures.push(what);
};
const shot = async (name) => {
  const file = resolve(shots, `${name}.png`);
  await capture(b, file);
  if (shared && existsSync(shared)) copyFileSync(file, `${shared}/243_${name}.png`);
  console.log(`shot ${name}`);
};
const settle = () => sleep(400);
const key = (k) => evaluate(`window.dispatchEvent(new KeyboardEvent('keydown', { key: ${JSON.stringify(k)}, bubbles: true }))`);
const text = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.textContent ?? null`);
const pause = () => evaluate(`document.querySelector('#speeds button[data-speed="0"]')?.click()`);
const year = async () => Number((await text('[data-testid="calendar-year"]')) ?? 0);
const timelineNo = async () => Number(((await text('[data-testid="calendar-strip"]')) ?? '').match(/Timeline (\d+)/)?.[1] ?? -1);
/** Clicks through whatever modal is up: a scene, a story page, a run summary, the arrival's
 * battle, the timeline summary. */
const clearModals = async () => {
  for (let i = 0; i < 60; i++) {
    if (await exists('[data-testid="arrival-continue"]')) {
      await waitFor(`!document.querySelector('[data-testid="arrival-continue"]').disabled`, 'the battle ends', 180000);
      await click('[data-testid="arrival-continue"]');
    } else if (await exists('[data-testid="timeline-summary"]')) await click('[data-testid="continue-timeline"]');
    else if (await exists('[data-testid="scene"]')) await key('Escape');
    else if (await exists('[data-testid="story-next"]')) await click('[data-testid="story-next"]');
    else if (await exists('[data-testid="continue"]')) await click('[data-testid="continue"]');
    else break;
    await settle();
  }
};
/** Jumps `years` calendar years, boredom held at 0 (a jump stops at a big beat). */
const jumpYears = async (years) => {
  const to = (await year()) + years;
  for (let i = 0; i < 40 && (await year()) < to; i++) {
    await evaluate(`window.hhDebug.cheat({ kind: 'set_boredom', amount: '0' })`);
    await evaluate(`window.hhDebug.jump(${Math.min(365, (to - (await year())) * 365)})`);
    await settle();
    await clearModals();
    await pause();
  }
};
/** Plays live to `target` (a year, or with `fall` the next timeline): the live autoplayer
 * (Skilled, Click through) at 200x, so runs earn, ship and retire as a player's do. */
const playTo = async (target, { fall = false, ms = 300000 } = {}) => {
  const from = await timelineNo();
  await evaluate(`(() => { const c = document.getElementById('autoplay-click-through'); if (c && !c.checked) c.click(); })()`);
  if ((await evaluate(`document.getElementById('autoplay')?.dataset.on`)) !== '1') await click('#autoplay-toggle');
  await evaluate(`document.querySelector('#speeds button[data-speed="200"]')?.click()`);
  const done = fall ? `Number((document.querySelector('[data-testid="calendar-strip"]')?.textContent ?? '').match(/Timeline (\\d+)/)?.[1] ?? -1) > ${from}` : `Number(document.querySelector('[data-testid="calendar-year"]')?.textContent ?? 0) >= ${target}`;
  await waitFor(done, fall ? 'the fall' : `the year ${target}`, ms);
  await click('#autoplay-toggle');
  await pause();
  await sleep(800);
  await clearModals();
  await pause();
};
const openTimeline = async () => {
  if (!(await exists('[data-takeover="timeline"]'))) await click('.nav-tile[data-nav="timeline"]');
  await waitFor(`!!document.querySelector('[data-takeover="timeline"] [data-view="timeline"]')`, 'the Timeline view', 3000);
  await sleep(600);
};
const center = (sel) =>
  evaluate(`(() => { const r = document.querySelector(${JSON.stringify(sel)})?.getBoundingClientRect(); return r ? { x: r.left + r.width / 2, y: r.top + r.height / 2 } : null; })()`);
const hover = async (x, y) => {
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x, y });
  await sleep(350);
};
const hoverSel = async (sel) => {
  const c = await center(sel);
  if (!c) return false;
  await hover(c.x, c.y);
  return true;
};
const unhover = () => hover(5, 1070);
/** Retires from the view's own Retire (two clicks). */
const retireFromView = async () => {
  await openTimeline();
  await click('[data-testid="tl-retire"]');
  await click('[data-testid="tl-retire-confirm"]');
  await settle();
  await clearModals();
  await pause();
};

try {
  await load();
  await settle();
  await clearModals();
  await debugMenu();
  await cheats();
  const label = await evaluate(`[...document.querySelectorAll('#set-quest option')].find((o) => o.value === 'qcountdown')?.textContent ?? ''`);
  console.log(`2.1 in Set current quest: ${label}`);
  check(/checkpoint/.test(label) && !/stale/.test(label), '2.1 has a fresh checkpoint');
  await setValue('#set-quest', 'qcountdown');
  await sleep(4000);
  await waitFor(`!!document.querySelector('[data-testid="calendar-strip"]')`, 'the calendar', 30000);
  await settle();
  await clearModals();
  await pause();
  console.log(`start: timeline ${await timelineNo()}, ${await year()}`);

  // Timeline 1: played on, a retirement from the view, more years, one from the panel.
  await playTo(2134);
  await retireFromView();
  await playTo(2146);
  await panel('retirement');
  await click('[data-testid="retire"]');
  await click('[data-testid="retire-confirm"]');
  await settle();
  await clearModals();
  await pause();
  await playTo(2157);
  const y1 = await year();
  console.log(`timeline 1 now ${y1}`);
  check((await timelineNo()) === 1 && y1 >= 2145 && y1 < 2200, `timeline 1 mid-Act 2: ${y1}`);
  await openTimeline();
  await unhover();
  const header = await text('[data-testid="tl-header"]');
  console.log(`header: ${header}`);
  check(/years to arrival \(extrapolated\)/.test(header ?? '') && /retire now: back online \d{4}/.test(header ?? ''), 'the header: years to arrival, retire now');
  check(await exists('[data-testid="tl-act1"]'), "timeline 1's Act 1 band");
  check(/before the calendar/.test((await text('[data-testid="tl-act1"]')) ?? ''), 'the band says "before the calendar"');
  const gaps = await evaluate(`[...document.querySelectorAll('.tl-gap .tl-gap-label')].map((t) => t.textContent)`);
  check(gaps.filter((g) => g === '5 yrs').length >= 2, `calendar gaps labeled with their years: ${gaps.join(', ')}`);
  const runs = await evaluate(`document.querySelectorAll('[data-testid="tl-runs"] tbody tr').length`);
  check(runs >= 4, `the run table: ${runs} runs`);
  check(!(await exists('[data-testid="tl-passes"]')) && !(await exists('[data-testid="tl-past"]')) && !(await exists('[data-testid="tl-compare"]')), 'timeline 1: nothing passes down yet, no past timelines, no Compare');
  check(!(await exists('[data-takeover="timeline"] .muted')), 'no intro paragraph');
  check((await evaluate(`[...document.querySelectorAll('.nav-tile')].filter((t) => /Timeline mock/.test(t.textContent)).length`)) === 0, 'no Timeline mock tile');
  const pinsMain = await evaluate(`[...document.querySelectorAll('[data-testid="tl-pins"] [data-pin], [data-testid="tl-pins"] [data-cluster]')].length`);
  check(pinsMain > 0, `milestones on the row: ${pinsMain} marks`);
  await shot('t1_mid_act2');
  // Details: research and project pins join the row.
  await click('[data-testid="tl-details"]');
  await settle();
  const pinCount = `[...document.querySelectorAll('[data-testid="tl-pins"] [data-pin], [data-testid="tl-pins"] [data-cluster]')].reduce((a, e) => a + Number(e.dataset.cluster ?? 1), 0)`;
  const withDetails = await evaluate(pinCount);
  await click('[data-testid="tl-details"]');
  await settle();
  const without = await evaluate(pinCount);
  await click('[data-testid="tl-details"]');
  await settle();
  check(withDetails > without, `Details adds research and project pins (${without} pins, ${withDetails} with Details)`);
  // A cluster expands on hover.
  if (await hoverSel('[data-testid="tl-pins"] [data-cluster]')) {
    check(await exists('[data-testid="tl-cluster-list"]'), 'a "+N" cluster expands on hover');
    await shot('t1_cluster');
  }
  await click('[data-testid="tl-details"]');
  await unhover();
  // The retire preview: the ghost gap and the header.
  await hoverSel('[data-testid="tl-retire"]');
  check(await exists('[data-testid="tl-ghost"]'), 'hovering Retire draws a ghost gap');
  check(/→/.test((await text('[data-testid="tl-header"]')) ?? ''), `the header previews: ${await text('[data-testid="tl-header"]')}`);
  check(await exists('[data-testid="calendar-retire"]'), 'the calendar strip says when it would be back online');
  await shot('t1_retire_preview');
  await unhover();
  // The ideology chart and a chart point's hover card.
  await click('[data-mode="ideology"]');
  await settle();
  const lines = await evaluate(`document.querySelectorAll('[data-testid="tl-plot"] path[data-line]').length`);
  check(lines === 3, `ideology: three lines (${lines})`);
  const plot = await evaluate(`(() => { const r = document.querySelector('.tl-plot-hit').getBoundingClientRect(); return { x: r.left, y: r.top, w: r.width, h: r.height }; })()`);
  await hover(plot.x + plot.w * 0.4, plot.y + plot.h / 2);
  check(await exists('[data-testid="tl-card"]'), 'a chart point shows a hover card');
  await shot('t1_ideology_hover');
  await unhover();
  // A run in the table lights on the bar; a run's hover card.
  await click('[data-testid="tl-runs"] tbody tr:nth-child(3)');
  check(await exists('[data-testid="tl-run-hl"]'), 'a run clicked in the table lights on the bar');
  await hoverSel('.tl-row.current .tl-run.current');
  check(/Run \d+: this run/.test((await text('[data-testid="tl-card"]')) ?? ''), 'a run hover card');
  await hoverSel('.tl-row.current .tl-gap:not(.act1)');
  check(/Retired \d{4}–\d{4}/.test((await text('[data-testid="tl-card"]')) ?? ''), `a gap hover card: ${(await text('[data-testid="tl-card"]'))?.slice(0, 80)}`);
  await shot('t1_gap_hover');
  await unhover();
  await click('[data-mode="tech"]');

  // The fall: played on to the arrival and its waves.
  await playTo(0, { fall: true, ms: 600000 });
  check((await timelineNo()) === 2, `the fall: timeline ${await timelineNo()}, ${await year()}`);

  // Timeline 2: played on, two retirements from the view, to the 2130s.
  await playTo(2112);
  await retireFromView();
  await playTo(2124);
  await retireFromView();
  await playTo(2134);
  console.log(`timeline 2 now ${await year()}`);
  await openTimeline();
  await unhover();
  check(/observed/.test((await text('[data-testid="tl-header"]')) ?? ''), 'a later timeline: the arrival observed');
  check(!(await exists('[data-testid="tl-act1"]')), 'no Act 1 band in a later timeline');
  const passes = (await text('[data-testid="tl-passes"]')) ?? '';
  console.log(`what passes down: ${passes}`);
  // 324: each record names its source timeline and wave bonus.
  check(/Your credits record is Timeline \d+'s .* credits.*: every new timeline gets ×\d/.test(passes), 'what passes down, in plain words');
  const past = (await text('[data-testid="tl-past"]')) ?? '';
  check(/Timeline 1/.test(past) && /(fell to wave \d+|won at wave \d+), 22\d\d/.test(past), `past timelines with their outcome: ${past.slice(0, 80)}`);
  check(!(await exists('[data-testid="tl-compare-bar"]')), 'Compare off by default');
  await click('[data-testid="tl-compare"]');
  await settle();
  check(await exists('[data-testid="tl-compare-bar"]'), "Compare overlays the best past timeline's bar");
  check((await evaluate(`document.querySelectorAll('.tl-line-cmp').length`)) > 0, "and its chart curve, dashed");
  await shot('t2_compare');
  const plot2 = await evaluate(`(() => { const r = document.querySelector('.tl-plot-hit').getBoundingClientRect(); return { x: r.left, y: r.top, w: r.width, h: r.height }; })()`);
  await hover(plot2.x + plot2.w * 0.2, plot2.y + plot2.h / 2);
  check(/timeline 1:/.test((await text('[data-testid="tl-card"]')) ?? ''), 'a point compares with the best past timeline');
  await shot('t2_compare_hover');
  await unhover();
  await click('[data-mode="fleet"]');
  await settle();
  await shot('t2_compare_fleet');
} catch (e) {
  failures.push(String(e?.stack ?? e));
  console.log(`FAIL ${e?.stack ?? e}`);
  await shot('error').catch(() => {});
} finally {
  console.log(`page errors: ${b.errors.length}`);
  for (const e of b.errors.slice(0, 5)) console.log(`  ${String(e).slice(0, 300)}`);
  b.close();
}
console.log(failures.length ? `${failures.length} failed` : 'all ok');
process.exit(failures.length ? 1 : 0);
