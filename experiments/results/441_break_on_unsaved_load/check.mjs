// 441's browser check against a `vite preview` (HH_URL): a `load` line held back by its tab's
// unsaved edits pauses the game on that line (Settings' Break on load failure).
// From Act 2's timeline-4 checkpoint (day 0): tab B holds `idle`, saved to the Library as
// "Bee" and then edited; tab A is `load "Bee" into B` / `idle`.
// 1. Played: paused on Programs, tab A, the load line framed; its notice and reason; the line
//    amber (skipped), its outcome done.
// 2. Resumed: no second break while the edits stay.
// 3. In one pause B is saved and edited again: it breaks again.
// 3b. B emptied and written again in one pause: it breaks again.
// 4. A Text draft typed in B while the game runs (B saved, so only the draft holds tab A's
//    `load {introspect; idle} into B` back): the break moves Programs from B to A and its notice stands.
// 5. The setting off, after a reload: amber, and play goes on.
// Run from web/: HH_URL=http://localhost:<port>/ node ../experiments/results/441_break_on_unsaved_load/check.mjs
// Output: out/441_break_on_unsaved_load/check/ (screenshots, log.txt).
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check');
const out = resolve(here, '../../../out/441_break_on_unsaved_load/check');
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
const NOTICE = 'Paused: load skipped — Program B has unsaved edits.';

const b = await launch({ width: 1400, height: 950, emulate: true, profileRoot: resolve(out, 'profile'), portBase: 9300 });
const page = driver(b, { url, settle: 700, readyMs: 30000 });
const { evaluate } = b;
let n = 0;
const shot = async (what) => capture(b, resolve(out, `${String(++n).padStart(2, '0')}-${what}.png`));

const state = () =>
  evaluate(`(() => {
    const cur = document.querySelector('[data-testid="block-editor"] .line.current, [data-testid="text-editor"] .te-cline.te-break');
    const v = window.hhDebug.view();
    return {
      speed: window.hhDebug.screens().speed,
      day: v.day,
      notice: document.getElementById('notice')?.textContent?.replace(/\\s*×\\s*$/, '') ?? null,
      programs: !!document.querySelector('[data-takeover="programs"]'),
      tab: Number(document.querySelector('[data-testid="block-editor"], [data-testid="text-editor"]')?.dataset.program ?? -1),
      framed: cur ? (cur.dataset.line != null ? Number(cur.dataset.line) : cur.textContent) : null,
      breakRow: !!document.querySelector('[data-load-break]'),
      why: document.querySelector('[data-testid="load-break-why"]')?.textContent ?? null,
      load: v.programs[0].results[0]?.kind ?? null,
      outcome: v.programs[0].results[0]?.outcome ?? null,
      unsavedB: v.programs[1].unsaved,
    };
  })()`);

/** Until the game pauses or `ms` passes; the state then. */
async function untilPaused(ms) {
  const end = Date.now() + ms;
  while (Date.now() < end) {
    await sleep(200);
    if ((await evaluate('window.hhDebug.screens().speed')) === 0) break;
  }
  await sleep(500);
  return state();
}
async function play(ms = 15000) {
  await page.speed(1);
  return untilPaused(ms);
}

/** Opens tab `i` in Text mode, the view already on Programs. */
async function textTab(i) {
  if (!(await page.exists('[data-testid="text-editor"]'))) await page.click('[data-testid="mode-text"]', 'text mode');
  await sleep(200);
  const at = await evaluate(`Number(document.querySelector('[data-testid="text-editor"]').dataset.program)`);
  if (at !== i) await evaluate(`[...document.querySelectorAll('.te-tabs [role="tab"]')][${i}].click()`);
  await sleep(300);
}
/** Writes tab `i`'s lines as text while paused (they apply on their own). */
async function write(i, lines) {
  await textTab(i);
  await page.setValue('[data-testid="text-editor-area"]', [...lines, ''].join('\n'));
  await sleep(1200);
}
/** The open tab saved to its source, Bee: the Library row's Save (once on the source row). */
async function save() {
  const i = await evaluate(`window.hhDebug.view().library.findIndex((l) => l.name === 'Bee')`);
  await page.click(`[data-testid="loadout-overwrite-${i}"]`, 'save to Bee');
  await sleep(500);
}
const blocks = () => page.click('[data-testid="mode-blocks"]', 'blocks mode');
const close = () => page.click('.nav-tile[data-nav="programs"]', 'close Programs (its tile)');
const heldBreak = (s, k) => {
  check(s.speed === 0, `${k}: paused`);
  check(s.programs && s.tab === 0 && s.breakRow, `${k}: Programs open on tab A, the load line framed (${s.framed})`);
  check(s.notice === NOTICE, `${k}: the notice (${s.notice})`);
  check(s.why === 'Program B has unsaved edits', `${k}: the reason beside the line (${s.why})`);
  check(s.load === 'skipped' && s.outcome === 'done', `${k}: the line amber and done (${s.load}, ${s.outcome})`);
};

try {
  await page.load();
  await page.namedCheckpoint('act2_timeline4');
  await page.clearModals();
  await page.speed(0);
  await page.panel('programs');
  await write(1, ['idle']);
  await page.setValue('[data-testid="loadout-name"]', 'Bee');
  await sleep(200);
  await page.click('[data-testid="loadout-save-new"]', 'save B as Bee');
  await sleep(500);
  const src = await evaluate(`(() => { const v = window.hhDebug.view(); return { source: v.library[v.programs[1].source]?.name ?? null, unsaved: v.programs[1].unsaved }; })()`);
  check(src.source === 'Bee' && !src.unsaved, `setup: B saved as Bee (${JSON.stringify(src)})`);
  await write(1, ['idle', 'idle']);
  await write(0, ['load "Bee" into B', 'idle']);
  await blocks();
  await close();
  await sleep(300);
  check((await state()).unsavedB, 'setup: B has unsaved edits');

  const s1 = await play();
  say(`1: ${JSON.stringify(s1)}`);
  await shot('held-back');
  heldBreak(s1, '1');

  const s2 = await play(7000);
  say(`2: ${JSON.stringify(s2)}`);
  check(s2.speed === 1 && s2.day >= s1.day + 4, `2: plays on past the same line (day ${s1.day} → ${s2.day})`);
  check(s2.unsavedB, '2: the edits still stand');
  await page.speed(0);

  await page.panel('programs');
  await textTab(1);
  await save();
  check(!(await state()).unsavedB, '3: B saved');
  await write(1, ['idle', 'idle', 'idle']);
  check((await state()).unsavedB, '3: B edited again, in the same pause');
  await blocks();
  const s3 = await play();
  say(`3: ${JSON.stringify(s3)}`);
  heldBreak(s3, '3');

  // 3b. Emptied (its edits discarded, its source kept) and written again, in the same pause.
  await write(1, []);
  await write(1, ['introspect']);
  await blocks();
  const s3b = await play();
  say(`3b: ${JSON.stringify(s3b)}`);
  heldBreak(s3b, '3b');

  // 4. The draft: B saved, the game running, its Text editor typed in. Tab A loads other lines
  // (B holding Bee is done, not held back), with idle days first to type in.
  await write(0, ['load {introspect; idle} into B', 'idle', 'idle', 'idle', 'idle', 'idle']);
  await textTab(1);
  await save();
  check(!(await state()).unsavedB, '4: B saved');
  await page.speed(1);
  await page.setValue('[data-testid="text-editor-area"]', ['idle', 'introspect', ''].join('\n'));
  const s4 = await untilPaused(15000);
  say(`4: ${JSON.stringify(s4)}`);
  await shot('draft-text');
  heldBreak(s4, '4');

  // 5. Off.
  await page.panel('menu');
  await page.click('[data-testid="break-on-load"]', 'break on load failure off');
  await page.load();
  await page.clearModals();
  await page.speed(0);
  const before = await state();
  check(before.unsavedB, '5: B still has unsaved edits');
  const s5 = await play(7000);
  say(`5: ${JSON.stringify(s5)}`);
  check(s5.speed === 1 && s5.day >= before.day + 4 && s5.notice === null, `5: plays on (day ${before.day} → ${s5.day})`);
  check(s5.load === 'skipped', `5: the line amber (${s5.load})`);
  await page.speed(0);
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
