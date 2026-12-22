// 443's browser check against a `vite preview` (HH_URL): an emptied tab is a cleared one, the
// Clear button and its undo, with real key presses.
// 1. A saved program loaded into B, all of it deleted in Text and applied (paused): plain
//    "Program B", no Library row tinted; Ctrl+Z brings the lines and the source back, clean;
//    deleted again, a `load … into B` line loads into it.
// 2. Running, a draft typed over B's lines: Clear empties the tab at once; Ctrl+Z puts the
//    lines and source back at once, the typed text a draft over them. A hand deletion stays a
//    draft, its undo a no-op for the engine. A draft on an empty tab: Clear, then undo.
// 3. Paused: delete, type, undo, undo: the source is back.
// 4. Blocks: Clear and Ctrl+Z; the last line removed by its button and Ctrl+Z; cleared in
//    Blocks, undone in Text; cleared in Text, undone in Blocks.
// 5. The diff review's cases: the same lines pasted back and undone; a redo; a line added from
//    All instructions after Clear, undone; Clear after a hand deletion; a variable changed
//    while its program is cleared; a header line left behind.
// Run from web/: HH_URL=http://localhost:<port>/ node ../experiments/results/443_clear_program_tab/check.mjs
// Output: out/443_clear_program_tab/check/ (screenshots, log.txt).
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, q, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check');
const out = resolve(here, '../../../out/443_clear_program_tab/check');
mkdirSync(out, { recursive: true });
const failures = [];
const log = [];
const say = (s) => {
  console.log(s);
  log.push(s);
};
const b = await launch({ width: 1400, height: 950, emulate: true, profileRoot: resolve(out, 'profile'), portBase: 9300 });
const page = driver(b, { url, settle: 700, readyMs: 30000 });
const { evaluate, send } = b;
const same = (got, want, what) => {
  const ok = JSON.stringify(got) === JSON.stringify(want);
  say(`${ok ? 'ok  ' : 'FAIL'} ${what}${ok ? '' : `\n       got  ${JSON.stringify(got)}\n       want ${JSON.stringify(want)}`}`);
  if (!ok) failures.push(what);
};
let n = 0;
const shot = async (what) => capture(b, resolve(out, `${String(++n).padStart(2, '0')}-${what}.png`));

const AREA = '[data-testid="text-editor-area"]';
/** Ctrl+<letter>, with the browser's own editing command. */
async function ctrl(letter, command) {
  const key = { modifiers: 2, key: letter, code: `Key${letter.toUpperCase()}`, windowsVirtualKeyCode: letter.toUpperCase().charCodeAt(0) };
  await send('Input.dispatchKeyEvent', { type: 'rawKeyDown', ...key, commands: [command] });
  await send('Input.dispatchKeyEvent', { type: 'keyUp', ...key });
}
const undo = () => ctrl('z', 'undo');
const redo = () => ctrl('y', 'redo');
const VALUE = '[data-variable="TARGET"] .variable-initial';
const all = async () => {
  await evaluate(`document.querySelector(${q(AREA)}).focus()`);
  await ctrl('a', 'selectAll');
};
const del = async () => {
  const key = { key: 'Delete', code: 'Delete', windowsVirtualKeyCode: 46 };
  await send('Input.dispatchKeyEvent', { type: 'rawKeyDown', ...key });
  await send('Input.dispatchKeyEvent', { type: 'keyUp', ...key });
};
const type = (text) => send('Input.insertText', { text });
/** Past the paused auto-apply (~0.4 s). */
const settle = () => sleep(600);
const text = () => evaluate(`document.querySelector(${q(AREA)})?.value.trim() ?? null`);
/** Tab B: its label, its program's commands and draft flag, the tinted Library rows. */
const state = () =>
  evaluate(`(() => {
    const p = window.hhDebug.view().programs[1];
    const tab = document.querySelector('[data-testid="text-editor-tab-1"], [data-testid="blocks-tab-1"]');
    return {
      label: tab.textContent.replace(/⚙.*/, '').replace('● ', '').trim(),
      lines: p.entries.map((e) => (e.command ?? e.op) + ' ' + (e.count ?? '')).join('; '),
      draft: p.draft,
      tinted: document.querySelectorAll('.library-list .source-clean, .library-list .source-unsaved').length,
    };
  })()`);
const st = (label, lines, tinted, draft = false) => ({ label, lines, draft, tinted });
const LOADED = st('Program B (Saved)', 'idle 7', 1);
const PLAIN = st('Program B', '', 0);
const mode = async (m) => {
  await page.click(`[data-testid="mode-${m}"]`);
  await sleep(400);
};
const tab = async (i) => {
  await evaluate(`document.querySelector('[data-testid="text-editor-tab-${i}"], [data-testid="blocks-tab-${i}"]').click()`);
  await sleep(400);
};
const clearOff = () => evaluate(`document.querySelector('[data-testid$="-clear"]').disabled`);
const load = async () => {
  await page.click('[data-testid="loadout-load-0"]');
  await settle();
};

try {
  await page.load();
  await page.namedCheckpoint('act2_timeline4');
  await page.clearModals();
  await page.speed(0);
  await page.completeResearch();
  await page.clearModals();
  await page.panel('programs');
  await mode('text');
  await sleep(300);
  await tab(1);
  await page.setValue(AREA, '7x idle');
  await settle();
  await page.setValue('[data-testid="loadout-name"]', 'Saved');
  await sleep(200);
  await page.click('[data-testid="loadout-save-new"]');
  await settle();
  const at = await evaluate(`window.hhDebug.view().library.findIndex((l) => l.name === 'Saved')`);
  say(`library slot ${at}`);
  const loadIt = at === 0 ? load : async () => {
    await page.click(`[data-testid="loadout-load-${at}"]`);
    await settle();
  };

  // 1.
  await loadIt();
  same(await state(), LOADED, '1: loaded');
  await all();
  await del();
  await settle();
  same(await state(), PLAIN, '1: deleted and applied: plain Program B, no row tinted');
  same(await clearOff(), true, '1: Clear is off on the empty tab');
  await shot('emptied');
  await undo();
  await settle();
  same(await state(), LOADED, '1: undo: the lines and the source, no *');
  await shot('undone');
  await all();
  await del();
  await settle();
  same(await state(), PLAIN, '1: deleted again');
  // A's line loads into it.
  await tab(0);
  await page.setValue(AREA, 'load "Saved" into B');
  await settle();
  await page.jump(4);
  await page.clearModals();
  same(await state(), { ...LOADED, tinted: 0 }, '1: a load line loads into the emptied tab (A open: no row tinted)');
  await page.setValue(AREA, 'idle');
  await settle();
  await tab(1);

  // 2.
  await page.speed(1);
  await sleep(300);
  await all();
  await type('5x idle\n3x idle');
  await sleep(500);
  same(await state(), st('Program B (Saved*)', 'idle 7', 1, true), '2: running, typed: a draft');
  await page.click('[data-testid="text-editor-tab-clear"]');
  await sleep(200);
  same([await state(), await text()], [PLAIN, ''], '2: Clear empties the tab at once');
  await shot('cleared-running');
  await undo();
  await sleep(300);
  same([await state(), await text()], [st('Program B (Saved*)', 'idle 7', 1, true), '5x idle\n3x idle'], '2: undo: the lines and source at once, the typed text a draft');
  await all();
  await del();
  await sleep(500);
  same(await state(), st('Program B (Saved*)', 'idle 7', 1, true), '2: deleted by hand while running: still a draft');
  await undo();
  await sleep(300);
  same([await state(), await text()], [st('Program B (Saved*)', 'idle 7', 1, true), '5x idle\n3x idle'], '2: its undo: the draft back');
  await page.speed(0);
  await settle();
  same(await state(), st('Program B (Saved*)', 'idle 5; idle 3', 1), '2: paused: the draft applied, its source kept');
  await page.click('[data-testid="text-editor-tab-clear"]');
  await settle();
  await page.speed(1);
  await sleep(300);
  await type('2x idle');
  await sleep(400);
  same([await state(), await clearOff()], [st('Program B', '', 0, true), false], '2: a draft on an empty tab');
  await page.click('[data-testid="text-editor-tab-clear"]');
  await sleep(300);
  same([await state(), await text()], [PLAIN, ''], '2: Clear drops it');
  await undo();
  await sleep(300);
  same([await state(), await text()], [st('Program B', '', 0, true), '2x idle'], '2: undo: the draft, no source');
  await undo();
  await sleep(300);
  await undo();
  await sleep(300);
  same([await state(), await text()], [st('Program B (Saved*)', 'idle 5; idle 3', 1), '5x idle\n3x idle'], '2: undone past it: the earlier clear');
  await page.speed(0);
  await settle();

  // 3.
  await loadIt();
  await all();
  await del();
  await settle();
  await type('4x idle');
  await settle();
  same(await state(), st('Program B', 'idle 4', 0), '3: written from scratch: no source');
  await undo();
  await undo();
  await settle();
  same(await state(), LOADED, '3: undone twice at once: the source back');
  await all();
  await del();
  await settle();
  await type('4x idle');
  await settle();
  await undo();
  await settle();
  same(await state(), PLAIN, '3: undone once');
  await undo();
  await settle();
  same(await state(), LOADED, '3: and again: the source back');
  await all();
  await type('6x idle');
  await settle();
  same(await state(), st('Program B (Saved*)', 'idle 6', 1), '3: typed over a selection keeps the source');

  // 4.
  await loadIt();
  await mode('blocks');
  await page.click('[data-testid="blocks-tab-clear"]');
  await sleep(300);
  same([await state(), await clearOff()], [PLAIN, true], '4: Blocks: Clear');
  await shot('blocks-cleared');
  await undo();
  await sleep(300);
  same(await state(), LOADED, '4: Blocks: Ctrl+Z');
  const removed = await evaluate(`(() => { const x = [...document.querySelectorAll('.block-lines .line button')].find((e) => /remove|delete/i.test((e.dataset.tip ?? '') + (e.getAttribute('aria-label') ?? '') + (e.title ?? ''))); if (!x) return false; x.click(); return true; })()`);
  await sleep(300);
  same([removed, await state()], [true, PLAIN], '4: Blocks: the last line removed');
  await undo();
  await sleep(300);
  same(await state(), LOADED, '4: Blocks: Ctrl+Z');
  await page.click('[data-testid="blocks-tab-clear"]');
  await sleep(300);
  await mode('text');
  await undo();
  await settle();
  same([await state(), await text()], [LOADED, '7x idle'], '4: cleared in Blocks, undone in Text');
  await page.click('[data-testid="text-editor-tab-clear"]');
  await settle();
  await mode('blocks');
  await undo();
  await sleep(300);
  same(await state(), LOADED, '4: cleared in Text, undone in Blocks');

  // 5.
  await mode('text');
  await loadIt();
  await all();
  await del();
  await settle();
  await type('7x idle');
  await settle();
  same(await state(), st('Program B', 'idle 7', 0), '5: the same lines typed back: no source');
  await undo();
  await settle();
  await undo();
  await settle();
  same(await state(), LOADED, '5: undone twice: the source back');
  await redo();
  await settle();
  same(await state(), PLAIN, '5: redo: cleared again');
  await undo();
  await settle();
  same(await state(), LOADED, '5: and undone again');
  await all();
  await del();
  await settle();
  await type('4x idle');
  for (let k = 0; k < 2; k++) {
    await settle();
    await undo();
  }
  await settle();
  same(await state(), LOADED, '5: delete, type, undone twice');
  await redo();
  await redo();
  await settle();
  // Chromium's second redo gives no text back here, on a bare textarea too.
  same(await state(), PLAIN, '5: two quick redos: cleared again');
  await undo();
  await settle();
  await undo();
  await settle();
  same(await state(), LOADED, '5: undone twice again: the source back');
  await page.click('[data-testid="text-editor-tab-clear"]');
  await settle();
  await evaluate(`document.querySelector('[data-shape="idle"]').click()`);
  await settle();
  same((await state()).lines, 'idle 1', '5: a line from All instructions');
  await undo();
  await settle();
  same(await state(), PLAIN, '5: undone');
  await undo();
  await settle();
  same(await state(), LOADED, '5: undone past it: the source back');
  await page.speed(1);
  await sleep(300);
  await all();
  await del();
  await sleep(300);
  same((await state()).draft, true, '5: running, deleted by hand: a draft');
  await page.click('[data-testid="text-editor-tab-clear"]');
  await sleep(300);
  same(await state(), PLAIN, '5: Clear applies it');
  await undo();
  await sleep(300);
  same(await state(), LOADED, '5: undo at once');
  await page.speed(0);
  await settle();
  const vars = () => evaluate(`JSON.stringify(window.hhDebug.view().variables.map((x) => [x.name, x.initial]))`);
  await page.setValue(AREA, 'TARGET = 5\nbuild solar panel up to TARGET');
  await settle();
  const five = await vars();
  await page.setValue('[data-testid="loadout-name"]', 'Header');
  await sleep(200);
  await page.click('[data-testid="loadout-save-new"]');
  await settle();
  const HEADER = { ...(await state()) };
  say(`header: ${JSON.stringify(HEADER)}, ${five}`);
  await page.click('[data-testid="text-editor-tab-clear"]');
  await settle();
  await evaluate(`(() => { const x = document.querySelector(${q(VALUE)}); x.value = '9'; x.dispatchEvent(new Event('input', { bubbles: true })); x.dispatchEvent(new Event('change', { bubbles: true })); })()`);
  await settle();
  const nine = await vars();
  same(nine !== five, true, `5: TARGET changed (${nine})`);
  await undo();
  await settle();
  same([await state(), await vars(), (await text()).split('\n')[0]], [HEADER, nine, 'TARGET = 9'], '5: undone: clean, TARGET as the panel has it');
  // Its header line left behind, applied while running.
  await page.speed(1);
  await sleep(300);
  await evaluate(`(() => { const a = document.querySelector(${q(AREA)}); a.focus(); a.setSelectionRange(a.value.indexOf('build'), a.value.length); })()`);
  await del();
  await sleep(300);
  await page.speed(3);
  await sleep(300);
  await page.speed(0);
  await settle();
  same(await state(), PLAIN, '5: the header alone left: cleared');
  await undo();
  await settle();
  same(await state(), HEADER, '5: undone');
} catch (e) {
  failures.push(String(e?.stack ?? e));
  say(`error: ${e?.stack ?? e}`);
  await shot('error').catch(() => {});
} finally {
  say(`page errors: ${JSON.stringify(b.errors)}`);
  if (b.errors?.length) failures.push('page errors');
  say(failures.length ? `FAILED: ${failures.length}` : 'all ok');
  writeFileSync(resolve(out, 'log.txt'), log.join('\n') + '\n');
  await b.close();
  process.exit(failures.length ? 1 : 0);
}
