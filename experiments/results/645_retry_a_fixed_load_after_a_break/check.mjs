// 645's browser check against a `vite preview` (HH_URL): a `load` line that broke runs again once it is fixed.
// From the mid-Act 2 checkpoint. Tab A has the line under test, tab B lines saved as "Bee", C is where
// A loads. Each case: played till it breaks, fixed by the page's own controls, resumed for one day.
// At the end the actions the page recorded are played over the state they began from, in Node, to the same state.
// Run from web/: HH_URL=http://localhost:<port>/ node ../experiments/results/645_retry_a_fixed_load_after_a_break/check.mjs
// Output: out/645_retry_a_fixed_load_after_a_break/check/ (log.txt, a screenshot of each notice, and on an error).
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';
import { m } from '../../../web/scripts/engine.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check');
const out = resolve(here, '../../../out/645_retry_a_fixed_load_after_a_break/check');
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
const FIXED = 'Fixed: this line runs again when you resume.';
const missing = (name) => `Paused: load failed — no saved program named "${name}".`;

const b = await launch({ width: 1400, height: 950, emulate: true, profileRoot: resolve(out, 'profile'), portBase: 9300 });
const page = driver(b, { url, settle: 700, readyMs: 30000 });
const { evaluate } = b;

const state = () =>
  evaluate(`(() => {
    const v = window.hhDebug.view();
    const a = v.programs[0];
    return {
      speed: window.hhDebug.screens().speed,
      day: v.day,
      notice: document.getElementById('notice')?.textContent?.replace(/\\s*×\\s*$/, '') ?? null,
      entry: a.entry,
      ran: a.outcomes.map((o, i) => (o ? i : -1)).filter((i) => i >= 0),
      c: v.programs[2].entries.length,
      framed: document.querySelector('[data-load-break]')?.dataset.line ?? null,
      textFramed: !!document.querySelector('.te-cline.te-break'),
      why: document.querySelector('[data-testid="load-break-why"]')?.textContent ?? null,
    };
  })()`);
const act = (action) => evaluate(`window.hhDebug.act(${JSON.stringify(action)})`);

const mode = async (to) => {
  await page.panel('programs');
  if (!(await page.exists(to === 'text' ? '[data-testid="text-editor"]' : '[data-testid="block-editor"]'))) await page.click(`[data-testid="mode-${to}"]`, `${to} mode`);
  await sleep(150);
};
async function textTab(i) {
  await mode('text');
  const at = await evaluate(`Number(document.querySelector('[data-testid="text-editor"]').dataset.program)`);
  if (at !== i) await evaluate(`[...document.querySelectorAll('.te-tabs [role="tab"]')][${i}].click()`);
  await sleep(200);
}
/** Types tab `i`'s whole text, which applies itself while paused. */
async function write(i, lines) {
  await textTab(i);
  await page.setValue('[data-testid="text-editor-area"]', [...lines, ''].join('\n'));
  await sleep(700);
}
/** Tab A's lines and an empty C, through the engine, then played until it breaks. */
async function breakOn(lines, { b: inB = null } = {}) {
  await page.speed(0);
  await act({ type: 'set_program', program: 2, entries: [] });
  if (inB) await write(1, inB);
  await write(0, lines);
  await mode('blocks');
  await page.speed(1);
  for (const end = Date.now() + 9000; Date.now() < end; await sleep(60)) if ((await evaluate('window.hhDebug.screens().speed')) === 0) break;
  await sleep(250);
  return state();
}
/** Resumes by the space key and stops after the next day. */
async function oneDay() {
  const from = (await state()).day;
  await evaluate(`document.activeElement?.blur?.()`);
  await evaluate(`window.dispatchEvent(new KeyboardEvent('keydown', { key: ' ', code: 'Space', bubbles: true })), true`);
  for (const end = Date.now() + 4000; Date.now() < end; await sleep(30)) if (await evaluate(`window.hhDebug.view().day > ${from} || window.hhDebug.view().run_day > 1e9`)) break;
  if ((await evaluate('window.hhDebug.screens().speed')) !== 0) await page.speed(0);
  await sleep(150);
  return state();
}
/** The game as saved, and every action of its list. */
async function saved() {
  await sleep(1300);
  await act({ type: 'set_program_draft', program: 4, draft: false });
  await sleep(300);
  return evaluate(`(async () => {
    const s = JSON.parse(localStorage.getItem('hh.save'));
    if (!s.actionsKey) return { state: s.state, actions: s.actions };
    const db = await new Promise((ok, no) => { const r = indexedDB.open('helium-hustle'); r.onsuccess = () => ok(r.result); r.onerror = () => no(r.error); });
    const store = db.transaction('actions').objectStore('actions');
    const get = (r) => new Promise((ok, no) => { r.onsuccess = () => ok(r.result); r.onerror = () => no(r.error); });
    const keys = await get(store.getAllKeys());
    const list = [];
    for (const k of keys.filter((k) => String(k).startsWith(s.actionsKey + '#')).sort()) { const t = await get(store.get(k)); list.push(...JSON.parse(typeof t === 'string' ? t : t.text)); }
    db.close();
    return { state: s.state, actions: [...list.slice(0, s.actionsStored), ...s.actionsTail] };
  })()`);
}

try {
  await page.load();
  await page.namedCheckpoint('mid_act2');
  await page.clearModals();
  await page.speed(0);
  await write(1, ['idle', 'idle']);
  await page.setValue('[data-testid="loadout-name"]', 'Bee');
  await sleep(150);
  await page.click('[data-testid="loadout-save-new"]', 'save B as Bee');
  await sleep(300);
  const from = await saved();

  // 1. The name corrected in Text; the notice both ways.
  let s = await breakOn(['load "Nope" into C', 'idle', 'idle']);
  check(s.notice === missing('Nope') && s.speed === 0 && s.framed === '0', `1: breaks (${s.notice}), framed ${s.framed}`);
  await capture(b, resolve(out, 'paused.png'));
  await write(0, ['load "Bee" into C', 'idle', 'idle']);
  s = await state();
  check(s.notice === FIXED && s.textFramed && s.why === null, `1: fixed in Text (${s.notice}), framed ${s.textFramed}, reason ${s.why}`);
  await capture(b, resolve(out, 'fixed.png'));
  await write(0, ['load "Nope" into C', 'idle', 'idle']);
  s = await state();
  check(s.notice === missing('Nope') && s.why !== null, `1: undone (${s.notice})`);
  await write(0, ['load "Bee" into C', 'idle', 'idle']);
  s = await oneDay();
  check(s.c === 2 && s.ran.join() === '0' && s.entry === 1, `1: it ran, alone (${JSON.stringify(s)})`);
  s = await oneDay();
  check(s.ran.join() === '1' && s.entry === 2, '1: then the line after it');

  // 2. The same by Blocks' program picker.
  s = await breakOn(['load "Nope" into C', 'idle', 'idle']);
  const picked = await evaluate(`(() => {
    for (const el of document.querySelectorAll('[data-testid="block-editor"] [data-line="0"] select')) {
      const o = [...el.options].find((x) => x.textContent.trim() === 'Bee');
      if (o) { el.value = o.value; el.dispatchEvent(new Event('change', { bubbles: true })); return true; }
    }
    return false;
  })()`);
  await sleep(300);
  s = await state();
  check(picked && s.notice === FIXED && s.framed === '0', `2: fixed in Blocks (${s.notice}), framed ${s.framed}`);
  s = await oneDay();
  check(s.c === 2 && s.entry === 1, '2: it ran');

  // 3. A program saved under the missing name.
  s = await breakOn(['load "Later" into C', 'idle', 'idle']);
  check(s.notice === missing('Later'), `3: breaks (${s.notice})`);
  await textTab(1);
  await page.setValue('[data-testid="loadout-name"]', 'Later');
  await sleep(150);
  await page.click('[data-testid="loadout-save-new"]', 'save B as Later');
  await sleep(300);
  s = await state();
  check(s.notice === FIXED, `3: saved (${s.notice})`);
  s = await oneDay();
  check(s.c === 2 && s.entry === 1, '3: it ran');

  // 4. Held back by the other tab's unsaved edits, then saved.
  s = await breakOn(['load "Bee" into B', 'idle', 'idle'], { b: ['idle', 'idle', 'idle'] });
  check(s.notice === 'Paused: load skipped — Program B has unsaved edits.', `4: held back (${s.notice})`);
  await textTab(1);
  await page.setValue('[data-testid="loadout-name"]', 'Mine');
  await sleep(150);
  await page.click('[data-testid="loadout-save-new"]', 'save B as Mine');
  await sleep(300);
  s = await state();
  check(s.notice === FIXED, `4: saved (${s.notice})`);
  s = await oneDay();
  check((await evaluate('window.hhDebug.view().programs[1].entries.length')) === 2 && s.entry === 1, '4: it ran');

  // 5. Nothing changed: the next line. Another action meanwhile leaves the notice up.
  s = await breakOn(['load "Nope" into C', 'idle', 'idle']);
  await act({ type: 'set_program', program: 3, entries: [] });
  await act({ type: 'set_program_draft', program: 3, draft: false });
  s = await state();
  check(s.notice === missing('Nope'), `5: the notice stands through another action (${s.notice})`);
  s = await oneDay();
  check(s.ran.join() === '1' && s.entry === 2 && s.notice === null, `5: on to the next line (${JSON.stringify(s)})`);

  // 6. A wrong correction breaks again with its new reason; that one left, play goes on.
  s = await breakOn(['load "Gone" into C', 'idle', 'idle']); // Not case 5's lines: those broke already.
  check(s.notice === missing('Gone'), `6: breaks (${s.notice})`);
  await write(0, ['load "Wrong" into C', 'idle', 'idle']);
  check((await state()).notice === FIXED, '6: changed');
  s = await oneDay();
  check(s.notice === missing('Wrong') && s.speed === 0, `6: breaks again (${s.notice})`);
  s = await oneDay();
  check(s.ran.join() === '1', '6: and then goes on');

  // 7. In an `until done:` whose pointer has gone round, and as a program's last line.
  s = await breakOn(['until done:', '  idle', '  load "Nope" into C', 'idle']);
  check(s.entry === 1, `7: the pointer has left the line (${s.entry})`);
  await write(0, ['until done:', '  idle', '  load "Bee" into C', 'idle']);
  s = await oneDay();
  check(s.c === 2 && s.ran.includes(2) && !s.ran.includes(1) && s.entry === 1, `7: until done (${JSON.stringify(s)})`);
  s = await breakOn(['idle', 'load "Nope" into C']);
  check(s.entry === 0, '7: last line, the pointer at the top');
  await write(0, ['idle', 'load "Bee" into C']);
  s = await oneDay();
  check(s.c === 2 && s.ran.join() === '1' && s.entry === 0, `7: last line (${JSON.stringify(s)})`);

  // 7b. Resumed and paused again before a day is played: the break still stands, and can still be fixed.
  s = await breakOn(['load "Lost" into C', 'idle', 'idle']);
  await page.speed(1);
  await page.speed(0);
  check((await state()).notice === missing('Lost') && (await state()).day === s.day, `7b: paused again the same day (${(await state()).notice})`);
  await write(0, ['load "Bee" into C', 'idle', 'idle']);
  check((await state()).notice === FIXED, '7b: fixed');
  s = await oneDay();
  check(s.c === 2 && s.entry === 1, '7b: it ran');

  // 7c. Resumed unfixed, then fixed with the game running: on to the next line.
  s = await breakOn(['load "Adrift" into C', 'idle', 'idle']);
  await page.speed(1);
  await act({ type: 'edit_program', program: 0, from: [0, 1, 2], entries: await evaluate(`window.hhDebug.view().programs[0].entries.map((e, i) => (i ? e : { ...e, target: 'Bee' }))`) });
  check((await state()).day === s.day, '7c: changed before the next day');
  await sleep(1100);
  await page.speed(0);
  s = await state();
  check(s.c === 0 && s.ran.join() !== '0', `7c: not run again (${JSON.stringify(s)})`);

  // 8. The page's own log, played over the state it began from.
  const to = await saved();
  const played = to.actions.slice(from.actions.length);
  const retries = played.filter((a) => a.action.type === 'retry_line').length;
  const tickOf = (g) => JSON.parse(g).tick;
  let g = from.state;
  for (const a of played) {
    if (a.tick > tickOf(g)) g = m.advance(g, a.tick - tickOf(g));
    g = m.apply(g, JSON.stringify(a.action));
  }
  const end = tickOf(to.state);
  if (end > tickOf(g)) g = m.advance(g, end - tickOf(g));
  check(retries === 8, `8: ${retries} retry_line actions in the log (one for each fix, the wrong one too)`);
  check(g === to.state, `8: ${played.length} actions to tick ${end} replay to the same state`);
} catch (e) {
  failures.push(String(e?.stack ?? e));
  say(`error: ${e?.stack ?? e}`);
  await capture(b, resolve(out, 'error.png')).catch(() => {});
} finally {
  check(b.errors.length === 0, `page errors: ${JSON.stringify(b.errors)}`);
  say(failures.length ? `FAILED: ${failures.length}` : 'all ok');
  writeFileSync(resolve(out, 'log.txt'), log.join('\n') + '\n');
  await b.close();
  process.exit(failures.length ? 1 : 0);
}
