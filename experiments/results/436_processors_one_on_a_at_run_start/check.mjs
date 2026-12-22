// 436: the done-when's first row, in the browser, against `vite preview` (HH_URL):
//   1. with the +3 processors talent (logic-root) held, a retirement starts the new run with
//      Processors showing one on Program A and three free;
//   2. a startup program whose first line is `assign processors A 4` has four on A once that
//      line has run.
// From the `cortex` scenario (the Cortex open, one free point), Cheats on (Bootstrap holds).
//   HH_URL=http://localhost:62350/ node experiments/results/436_processors_one_on_a_at_run_start/check.mjs
// Prints PASS/FAIL lines; exits 1 on any FAIL.
import { resolve } from 'node:path';
import { launch, driver, sleep, q, pageUrl } from '../../../web/scripts/cdp.mjs';

const url = pageUrl('check', 'node experiments/results/436_processors_one_on_a_at_run_start/check.mjs');
let failed = 0;
const say = (...a) => console.log(a.map((x) => (typeof x === 'string' ? x : JSON.stringify(x))).join(' '));
const check = (ok, what, evidence = '') => {
  if (!ok) failed++;
  say(ok ? 'PASS' : 'FAIL', what, evidence);
};

// `afterRetirement: null`: the page's own default (Pause), so a new run stands on its day 0.
const b = await launch({ width: 1600, height: 900, emulate: true, profileRoot: resolve('out/436_processors_one_on_a_at_run_start/profile'), afterRetirement: null });
const d = driver(b, { url, settle: 700 });
const ev = (expr) => b.evaluate(expr);

/** What the engine holds and what the page shows of it. */
const seats = async () => {
  await d.panel('programs');
  await sleep(200);
  return ev(`(() => { const v = window.hhDebug.view(); const row = document.querySelector('tr[data-res="processors"]');
    return { run: v.run, day: v.day, processors: v.processors, free: v.processors_free, tabs: v.programs.map((p) => p.processors),
      resources: row ? row.textContent.replace(/\\s+/g, ' ').trim() : null,
      tab: (document.querySelector('[data-testid="programs-proc-count"]')?.textContent ?? '').replace(/\\s+/g, ' ').trim() }; })()`);
};
/** A retirement by hand (the Retirement panel's Retire, confirmed); then Continue, paused. */
const retire = async () => {
  await d.clearModals();
  await d.speed(0);
  await d.panel('retirement');
  await d.click('[data-testid="retire"]', 'Retire');
  await d.click('[data-testid="retire-confirm"]', 'Yes, retire');
  await d.waitFor(`!!document.querySelector('[data-testid="summary"]')`, 'the run summary', 15000);
  await sleep(400);
  await d.click('[data-testid="continue"]', 'the run summary Continue');
  await sleep(300);
  await d.clearModals();
  await d.speed(0);
};

try {
  await d.load();
  await d.debugMenu();
  await d.speed(0);
  await d.setValue('#scenario', 'cortex');
  await d.click('#start-scenario', 'start the cortex scenario');
  await sleep(700);
  await d.clearModals();
  await d.speed(0);

  // The talent: logic-root, bought on the Cortex's tree with the free point.
  await d.click('[data-nav="cortex"]', 'open the Cortex');
  await sleep(500);
  const node = await ev(`(() => { const e = document.querySelector('[data-testid="cortex"] [data-node="logic-root"]'); if (!e) return null; const r = e.getBoundingClientRect(); return { x: r.x + r.width / 2, y: r.y + r.height / 2 }; })()`);
  if (!node) throw new Error('no logic-root node on the tree');
  for (const type of ['mouseMoved', 'mousePressed', 'mouseReleased'])
    await b.send('Input.dispatchMouseEvent', { type, x: node.x, y: node.y, button: 'left', clickCount: 1 });
  await sleep(400);
  await ev(`document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))`);
  await sleep(300);
  const held = await ev(`JSON.stringify(window.hhDebug.view().cortex?.nodes?.filter((n) => n.id === 'logic-root').map((n) => ({ owned: n.owned ?? n.active ?? n.state })) ?? null)`);
  // 376: a talent bought while paused is a draft, committed when time runs again.
  await d.speed(1);
  await d.waitFor(`window.hhDebug.view().day >= 1`, 'a day played', 15000);
  await d.speed(0);
  await d.clearModals();
  const before = await seats();
  say('NOTE', 'after buying logic-root in the scenario', { held, ...before });

  // 1. A retirement: the new run has one Data Center and the talent's three.
  await retire();
  let s = await seats();
  check(s.processors === 4, 'the new run has four processors (a Data Center and the talent\'s three)', s);
  check(s.day === 0 && s.tabs[0] === 1 && s.tabs.slice(1).every((n) => n === 0) && s.free === 3, 'after the retirement: one on Program A, three free (engine)', s);
  check(/1 \/ 4/.test(s.resources ?? '') && /3 free/.test(s.resources ?? ''), 'the Resources panel\'s Processors row reads 1 / 4, 3 free', s.resources);
  check(/1 assigned/.test(s.tab) && /3 free/.test(s.tab), 'Program A\'s tab reads 1 assigned (3 free)', s.tab);

  // 2. A startup program whose first line is `assign processors A 4`.
  check(await ev(`window.hhDebug.view().startup_open`), 'Bootstrap holds (Cheats on)');
  await d.panel('programs');
  await d.click('.prog-tabs button[data-program="0"]', 'Program A');
  if (!(await d.exists('[data-testid="text-editor"]'))) await d.click('[data-testid="mode-text"]', 'Text mode');
  await d.waitFor(`!!document.querySelector('[data-testid="text-editor"]')`, 'the Text editor', 3000);
  await d.setValue('[data-testid="text-editor-area"]', 'assign processors A 4\nidle');
  await sleep(500);
  if (await d.exists('[data-testid="text-editor-apply"]:not([disabled])')) await d.click('[data-testid="text-editor-apply"]', 'Apply');
  await sleep(300);
  const typed = await ev(`JSON.stringify(window.hhDebug.program(0).entries)`);
  check(/assign_processors/.test(typed) && /idle/.test(typed), 'Program A holds the two lines', typed);
  if ((await ev(`document.querySelector('[data-testid="library"]')?.dataset.open`)) !== 'true') await d.click('[data-testid="library-fold"]', 'open the Library');
  await sleep(150);
  await d.setValue('#loadout-name', '436 start');
  await d.click('[data-testid="loadout-save-new"]', 'save 436 start');
  await sleep(300);
  const slot = await ev(`window.hhDebug.view().library.map((l) => l.name).indexOf('436 start')`);
  check(slot >= 0, 'saved to the Library', slot);
  if (!(await d.exists(`[data-testid="loadout-startup-${slot}"]`))) await d.click(`[data-testid="loadout-menu-${slot}"]`, 'its row menu');
  await sleep(100);
  await d.click(`[data-testid="loadout-startup-${slot}"]`, 'mark it startup');
  await sleep(300);
  check((await ev(`window.hhDebug.view().startup`)) === slot, 'marked startup');

  await retire();
  s = await seats();
  const lines = await ev(`JSON.stringify(window.hhDebug.program(0).entries)`);
  check(/assign_processors/.test(lines), 'the new run: the startup program is in Program A', lines);
  check(s.day === 0 && s.tabs[0] === 1 && s.free === 3, 'before its first line runs: one on A, three free', s);
  await d.speed(1);
  await d.waitFor(`window.hhDebug.view().day >= 1`, 'day 1', 15000);
  await d.speed(0);
  await sleep(300);
  s = await seats();
  check(s.tabs[0] === 4 && s.free === 0, `once the line has run (day ${s.day}): four on A, none free (engine)`, s);
  check(/4 \/ 4/.test(s.resources ?? '') && /4 assigned/.test(s.tab), 'the page shows four on A', { resources: s.resources, tab: s.tab });
} catch (e) {
  failed++;
  say('FAIL', 'the check stopped:', String(e?.stack ?? e));
} finally {
  await b.close();
}
say(failed ? `FAILED: ${failed}` : 'ALL PASS');
process.exit(failed ? 1 : 0);
