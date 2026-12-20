// 416's browser check against a `vite preview` (HH_URL): a failed `load` line and a `break`
// line pause the game and land on Programs with the line framed; the hands-off marker stands.
// From Act 2's timeline-4 checkpoint (day 0, Act 2, so the marker shows), tab A gets, on day 0
// (no program edit by the challenge's rule):
//   load "nope" into B   (fails: no saved program of that name)
//   break
//   idle
// 1. Played at 1x: the load fails, the game pauses on Programs, the load row framed as the
//    current line with its reason, the notice "Paused: load failed — …"; the marker unchanged.
// 2. Resumed: the `break` pauses ("Paused: break"), its row framed; the marker still there.
// 3. Resumed again: the same load line fails again but does not break (once per line); the
//    `break` breaks again (every time).
// 4. Text mode while paused on a break: its text line is framed too.
// 5. Setting off, a reload, tab A rewritten to just the failing load: it runs on, no pause.
// Run from web/: HH_URL=http://localhost:<port>/ node ../experiments/results/416_break_on_load_failure/check.mjs
// Output: out/416_break_on_load_failure/check/ (screenshots, log.txt).
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check');
const out = resolve(here, '../../../out/416_break_on_load_failure/check');
mkdirSync(out, { recursive: true });
const failures = [];
const log = [];
const say = (s) => {
  console.log(s);
  log.push(s);
};
const check = (ok, what) => {
  say(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures.push(what);
};

const PROGRAM = ['load "nope" into B', 'break', 'idle', ''].join('\n');

const b = await launch({ width: 1400, height: 950, emulate: true, profileRoot: resolve(out, 'profile'), portBase: 9300 });
const page = driver(b, { url, settle: 700, readyMs: 30000 });
const { evaluate } = b;
let n = 0;
const shot = async (what) => capture(b, resolve(out, `${String(++n).padStart(2, '0')}-${what}.png`));

/** What the page shows now: speed, notice, the marker, the open view and the framed row. */
const state = () =>
  evaluate(`(() => {
    const cur = document.querySelector('[data-testid="block-editor"] .line.current, [data-testid="text-editor"] .te-cline.te-break');
    return {
      speed: window.hhDebug.screens().speed,
      day: window.hhDebug.view().day,
      handsOff: window.hhDebug.view().achievements.hands_off_days,
      marker: document.querySelector('[data-testid="hands-off"]')?.textContent ?? null,
      notice: document.getElementById('notice')?.textContent?.replace(/\\s*×\\s*$/, '') ?? null,
      programs: !!document.querySelector('[data-takeover="programs"]'),
      tab: Number(document.querySelector('[data-testid="block-editor"], [data-testid="text-editor"]')?.dataset.program ?? -1),
      framed: cur ? (cur.dataset.line != null ? Number(cur.dataset.line) : cur.textContent) : null,
      framedIsBreakRow: !!document.querySelector('[data-load-break]'),
      why: document.querySelector('[data-testid="load-break-why"]')?.textContent ?? null,
    };
  })()`);

/** Plays at 1x until the game pauses (a break) or `ms` passes; the state then. */
async function playUntilPaused(ms = 15000) {
  await page.speed(1);
  const end = Date.now() + ms;
  while (Date.now() < end) {
    await sleep(200);
    if ((await evaluate('window.hhDebug.screens().speed')) === 0) break;
  }
  await sleep(500);
  return state();
}

try {
  await page.load();
  await page.namedCheckpoint('act2_timeline4');
  await page.clearModals();
  await page.speed(0);
  const v0 = await evaluate('(() => { const v = window.hhDebug.view(); return { day: v.day, procs: v.programs[0].processors, handsOff: v.achievements.hands_off_days, setting: localStorage.getItem("hh-break-on-load") }; })()');
  say(`start: ${JSON.stringify(v0)}`);
  // Tab A as text, typed while paused on day 0: it applies itself.
  await page.panel('programs');
  if (!(await page.exists('[data-testid="text-editor"]'))) await page.click('[data-testid="mode-text"]', 'text mode');
  await page.setValue('[data-testid="text-editor-area"]', PROGRAM);
  await sleep(1500);
  const entries = await evaluate('JSON.stringify(window.hhDebug.program(0).entries)');
  say(`tab A: ${entries}`);
  if ((await evaluate('window.hhDebug.program(0).processors')) === 0) say('tab A has no processors');
  const s0 = await state();
  check(s0.handsOff != null, `marker before play: ${s0.marker}`);
  // Back to Blocks (the mode a break opens in is the last used), the view closed.
  await page.click('[data-testid="mode-blocks"]', 'blocks mode');
  await page.click('.nav-tile[data-nav="programs"]', 'close Programs (its tile)');
  await sleep(300);

  // 1. The load fails.
  const s1 = await playUntilPaused();
  say(`1: ${JSON.stringify(s1)}`);
  await shot('load-failed');
  check(s1.speed === 0, '1: paused');
  check(s1.programs && s1.tab === 0, '1: Programs open on tab A');
  check(s1.framed === 0 && s1.framedIsBreakRow, '1: the load line framed as the current line');
  check(s1.notice === 'Paused: load failed — no saved program named "nope".', `1: the notice (${s1.notice})`);
  check(s1.why === 'no saved program named "nope"', `1: the reason beside the line (${s1.why})`);
  check(s1.handsOff != null && s1.marker !== null, `1: hands-off marker stands (${s1.marker})`);

  // 2. Resumed: the break.
  const s2 = await playUntilPaused();
  say(`2: ${JSON.stringify(s2)}`);
  await shot('break');
  check(s2.speed === 0 && s2.programs && s2.framed === 1, '2: paused on the break line, framed');
  check(s2.notice === 'Paused: break', `2: the notice (${s2.notice})`);
  check(s2.why === null, '2: no reason beside a break');
  check(s2.handsOff != null && s2.handsOff > s1.handsOff, `2: marker still counting (${s1.handsOff} → ${s2.handsOff})`);

  // 3. Resumed: the load fails again without breaking; the break breaks again.
  const s3 = await playUntilPaused();
  say(`3: ${JSON.stringify(s3)}`);
  check(s3.speed === 0 && s3.framed === 1 && s3.notice === 'Paused: break', '3: the next pause is the break again, not the load (once per line)');
  const res0 = await evaluate('window.hhDebug.program(0).results[0]?.kind ?? null');
  check(res0 === 'failed', `3: the load line did fail again this pass (${res0})`);
  check(s3.handsOff != null && s3.handsOff > s2.handsOff, `3: marker still counting (${s3.handsOff})`);

  // 4. Text mode on the break.
  await page.click('[data-testid="mode-text"]', 'text mode');
  await sleep(500);
  const t4 = await evaluate(`(() => { const c = document.querySelector('.te-cline.te-break'); return c ? c.textContent : null; })()`);
  await shot('break-text');
  check(t4 !== null && t4.trim() === 'break', `4: Text frames the break line (${t4})`);
  await page.click('[data-testid="mode-blocks"]', 'blocks mode');

  // 5. Setting off: a failing load runs on.
  await page.panel('menu');
  await page.click('[data-testid="break-on-load"]', 'break on load failure off');
  const off = await evaluate('localStorage.getItem("hh-break-on-load")');
  check(off === '0', `5: setting saved off (${off})`);
  await page.load();
  await page.clearModals();
  await page.speed(0);
  check((await evaluate('document.querySelector(\'[data-testid="break-on-load"]\')?.checked ?? "no menu"')) !== true, '5: setting still off after a reload');
  await page.panel('programs');
  await page.click('[data-testid="mode-text"]', 'text mode');
  await page.setValue('[data-testid="text-editor-area"]', ['load "nope2" into B', 'idle', ''].join('\n'));
  await sleep(1500);
  await page.click('[data-testid="mode-blocks"]', 'blocks mode');
  await page.click('.nav-tile[data-nav="programs"]', 'close Programs (its tile)');
  const before5 = await evaluate('window.hhDebug.view().day');
  const s5 = await playUntilPaused(6000);
  say(`5: ${JSON.stringify(s5)}`);
  const kind5 = await evaluate('window.hhDebug.program(0).results[0]?.kind ?? null');
  const after5 = await evaluate('window.hhDebug.view().day');
  check(s5.speed !== 0 && !s5.programs && after5 > before5 + 2, `5: still playing (day ${before5} → ${after5}), no Programs`);
  check(kind5 === 'failed', `5: the load did fail (${kind5})`);
  await page.speed(0);
  await shot('setting-off');
} catch (e) {
  failures.push(String(e?.stack ?? e));
  say(`error: ${e?.stack ?? e}`);
  await shot('error').catch(() => {});
} finally {
  say(`page errors: ${JSON.stringify(b.errors)}`);
  say(failures.length ? `FAILED: ${failures.length}` : 'all ok');
  writeFileSync(resolve(out, 'log.txt'), log.join('\n') + '\n');
  await b.close();
  process.exit(failures.length ? 1 : 0);
}
