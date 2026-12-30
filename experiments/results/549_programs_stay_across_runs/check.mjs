// 549's browser check against a `vite preview` (HH_URL): a new run keeps every program tab. From
// Mid-Act 2, two Library programs, "Start" marked as the startup:
//   A. Program A edited without saving, B from "Side", a retirement by hand: A keeps the edit with a
//      yellow light giving the reason, B its program, the startup not loaded; a reload changes nothing;
//   B. the same with A saved: the startup is in A, B unchanged;
//   C. a Text draft not applied yet, typed while the clock runs, through a forced retirement: the text
//      is still in the box, the startup held back; the same through a fall.
// Run from web/: HH_URL=http://localhost:<port>/ node ../experiments/results/549_programs_stay_across_runs/check.mjs
// Output: out/549_programs_stay_across_runs/check/. About a minute.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const out = resolve(here, '../../../out/549_programs_stay_across_runs/check');
mkdirSync(out, { recursive: true });
const log = [];
let failures = 0;
const say = (s) => {
  console.log(s);
  log.push(s);
};
const check = (ok, what) => {
  say(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures++;
};

const b = await launch({ width: 1600, height: 950, emulate: true, profileRoot: resolve(out, 'profile'), portBase: 9100 });
const page = driver(b, { url: pageUrl('check'), settle: 700, readyMs: 30000 });
const { evaluate } = b;
const { click, speed, clearModals, waitFor, panel, exists } = page;
const AREA = '[data-testid="text-editor-area"]';
const REASON = 'Program A has unsaved edits';
// 581: a light's hover is rows and what fills them.
const held = (status) => JSON.stringify(status?.tip ?? '').includes('"line.load_held","vars":{"program":{"text":"Program A"}');

const START = 'idle\nsell cloud compute';
const SIDE = '2x idle\nsell cloud compute';
const EDIT = '3x idle\nsell cloud compute';
const DRAFT = '4x idle\nsell cloud compute';

/** Tab `i` as the engine holds it, its text, light and the light's hover (the right column's dot). */
const tab = async (i) => {
  const p = await evaluate(`(() => { const p = window.hhDebug.program(${i}); const v = window.hhDebug.view();
    return { lines: p.entries.map((e) => (e.count > 1 ? e.count + 'x ' : '') + (e.command ?? e.op)).join('; '), source: p.source == null ? null : v.library[p.source].name, unsaved: p.unsaved, draft: p.draft, processors: p.processors, entry: p.entry, status: p.status }; })()`);
  return p;
};
const run = () => evaluate(`window.hhDebug.view().run`);
const hovers = () => evaluate(`[...document.querySelectorAll('[data-tip]')].map((e) => ({ tip: e.dataset.tip, cls: e.className, id: e.dataset.testid ?? '' })).filter((x) => x.tip.includes(${JSON.stringify(REASON)}))`);
const area = async (i) => {
  await page.openText();
  await page.programTab(i);
  return evaluate(`document.querySelector('${AREA}').value`);
};
const startup = async (name) => {
  const i = await evaluate(`window.hhDebug.view().library.findIndex((l) => l.name === ${JSON.stringify(name)})`);
  await click(`[data-testid="loadout-menu-${i}"]`);
  await click(`[data-testid="loadout-startup-${i}"]`);
  await sleep(200);
};
const retire = async () => {
  await panel('retirement');
  await click('[data-testid="retire"]');
  await click('[data-testid="retire-confirm"]');
  await waitFor(`!!document.querySelector('[data-testid="summary"]')`, 'the retirement', 8000);
  await clearModals();
  await speed(0);
};
/** Types `text` over the open tab while the clock runs, with no Apply. */
const draftRunning = async (text) => {
  await page.openText();
  await page.programTab(0);
  await speed(1);
  await evaluate(`(() => { const a = document.querySelector('${AREA}'); a.focus(); a.select(); document.execCommand('insertText', false, ${JSON.stringify(text)}); })()`);
  await waitFor(`window.hhDebug.program(0).draft`, 'the engine to hear of the draft', 5000);
};

try {
  await page.load();
  await page.namedCheckpoint('mid_act2');
  await page.autoStory();
  await clearModals();
  await speed(0);
  if (!(await evaluate(`window.hhDebug.view().meta_open`))) await page.completeResearch();
  check(await evaluate(`window.hhDebug.view().meta_open`), 'Metaprogramming is open');
  check((await evaluate(`window.hhDebug.view().programs.length`)) >= 2, 'two programs or more');

  await page.writeProgram(1, SIDE);
  await page.saveProgram('Side');
  await page.writeProgram(0, START);
  await page.saveProgram('Start');
  await startup('Start');

  // A
  await page.writeProgram(0, EDIT);
  const wasA = await tab(0);
  const wasB = await tab(1);
  check(wasA.source === 'Start' && wasA.unsaved && wasB.source === 'Side' && !wasB.unsaved, `before: A ${JSON.stringify(wasA)}, B ${JSON.stringify(wasB)}`);
  const r0 = await run();
  await retire();
  check((await run()) > r0, `a new run: ${r0} to ${await run()}`);
  const a = await tab(0);
  const bb = await tab(1);
  check(a.lines === wasA.lines && a.source === 'Start' && a.unsaved, `A: the edit is still there: ${JSON.stringify(a)}`);
  check((await area(0)).trim() === EDIT, 'A: and in the text box');
  check(bb.lines === wasB.lines && bb.source === 'Side' && !bb.unsaved && bb.processors === 0, `A: B still has its program, no processors: ${JSON.stringify(bb)}`);
  check(a.processors === 1, 'A: one processor on Program A');
  const why = await hovers();
  check(JSON.stringify(a.status).includes('yellow') && why.length > 0, `A: a yellow light giving the reason: ${JSON.stringify(why)}`);
  await capture(b, resolve(out, 'A-held.png'));
  await click('.nav-tile[data-nav="programs"]');
  await sleep(300);
  await capture(b, resolve(out, 'A-held-side.png'));
  await sleep(1200);
  await page.load();
  await page.autoStory();
  const again = await tab(0);
  check(again.lines === a.lines && again.unsaved && (await hovers()).length > 0, `A: the same after a reload: ${JSON.stringify(again)}`);

  // B
  await page.openText();
  await page.programTab(0);
  await page.saveProgram('Mine');
  const saved = await tab(0);
  check(!saved.unsaved && !held(saved.status) && (await hovers()).length === 0, `B: saved, the reason goes: ${JSON.stringify(saved)}`);
  await retire();
  const s = await tab(0);
  const sb = await tab(1);
  check(s.source === 'Start' && !s.unsaved && (await area(0)).trim() === START, `B: the startup is in A: ${JSON.stringify(s)}`);
  check(sb.lines === wasB.lines && sb.source === 'Side' && !sb.unsaved, `B: B unchanged: ${JSON.stringify(sb)}`);
  check((await hovers()).length === 0, 'B: no such reason');

  // C: a forced retirement
  await draftRunning(DRAFT);
  const rc = await run();
  await page.setBoredom(await evaluate(`Number(document.querySelector('tr[data-res="boredom"]')?.dataset.cap ?? 1000)`));
  await speed(10);
  // The speed buttons apply a draft first (391), so it is typed again over the running clock.
  if (!(await evaluate(`window.hhDebug.program(0).draft`)) && !(await exists('[data-testid="summary"]'))) {
    await evaluate(`(() => { const a = document.querySelector('${AREA}'); a.focus(); a.select(); document.execCommand('insertText', false, ${JSON.stringify(`${DRAFT}\nidle`)}); })()`);
  }
  await waitFor(`!!document.querySelector('[data-testid="summary"]')`, 'the forced retirement', 20000);
  const typed = await evaluate(`document.querySelector('${AREA}')?.value ?? null`);
  await clearModals();
  await speed(0);
  check((await run()) > rc, 'C: the run was retired');
  const c = await tab(0);
  say(`     typed ${JSON.stringify(typed)}, the tab now ${JSON.stringify(c)}`);
  check((await area(0)).trim() === typed.trim() && typed.startsWith('4x'), `C: the draft is still in the box: ${JSON.stringify(await area(0))}`);
  check(c.unsaved && c.source === 'Start' && c.status.light === 'yellow' && held(c.status), 'C: the startup did not load over it, a yellow light giving the reason');
  await capture(b, resolve(out, 'C-forced.png'));

  // C: a fall
  await page.toArrival({ days: 0 });
  await page.writeProgram(0, START);
  await draftRunning(DRAFT);
  const tl = await evaluate(`window.hhDebug.view().run`);
  // The cheat left the arrival a few days off: the clock brings it with the box still open.
  await waitFor(`!!window.hhDebug.screens().fall || window.hhDebug.view().run !== ${tl}`, 'the arrival', 40000);
  say(`     screens ${JSON.stringify(await evaluate(`window.hhDebug.screens()`))}`);
  await clearModals();
  for (let i = 0; i < 4 && (await evaluate(`!!window.hhDebug.screens().fall`)); i++) await clearModals();
  await speed(0);
  const f = await tab(0);
  check(f.unsaved && f.source === 'Start' && f.status.light === 'yellow' && held(f.status), `C: after the fall, a yellow light giving the reason: ${JSON.stringify(f)}`);
  check((await area(0)).trim() === DRAFT, `C: the draft is still in the box after the fall: ${JSON.stringify(await area(0))}`);
  await capture(b, resolve(out, 'C-fall.png'));
} catch (e) {
  check(false, String(e.stack ?? e).slice(0, 700));
  await capture(b, resolve(out, 'error.png')).catch(() => {});
} finally {
  if (b.errors?.length) check(false, `page errors: ${JSON.stringify(b.errors).slice(0, 500)}`);
  b.close();
}
say(failures ? `${failures} failed` : 'all ok');
writeFileSync(resolve(out, 'log.txt'), `${log.join('\n')}\n`);
process.exit(failures ? 1 : 0);
