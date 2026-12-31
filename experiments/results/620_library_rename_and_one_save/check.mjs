// 620's browser check, against a `vite preview` of this tree's build (from the repo root):
//
//   HH_URL=http://localhost:PORT/ node experiments/results/620_library_rename_and_one_save/check.mjs
//
// The prompt's five done-when lines, with real clicks and keys, then what goes with them: a Text draft through a
// rename, the warning's click-to-fix, the list's order. Screenshots go to out/.
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, q, sleep } from '../../../web/scripts/cdp.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const out = resolve(root, 'out/620_library_rename_and_one_save');
mkdirSync(out, { recursive: true });
let failed = false;
const check = (name, ok, note = '') => {
  if (!ok) failed = true;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note === '' ? '' : `: ${note}`}`);
};
const b = await launch({ width: 1600, height: 1000, emulate: true, profileRoot: resolve(out, 'profile') });
const { evaluate } = b;
const d = driver(b, { url: pageUrl('check620') });
const view = (path) => evaluate(`window.hhDebug.view().${path}`);
const shot = (name) => capture(b, resolve(out, `${name}.png`));
const slot = (name) => view(`library.findIndex((l) => l.name === ${q(name)})`);
const lines = (i) => view(`library[${i}].entries.map((e) => e.code ?? e.target ?? e.op).join(' ')`);
const area = () => evaluate(`document.querySelector('[data-testid="text-editor-area"]').value`);
const text = (sel) => evaluate(`document.querySelector(${q(sel)})?.textContent.trim() ?? null`);
const value = (sel) => evaluate(`document.querySelector(${q(sel)})?.value ?? null`);
/** A real click on the center of `sel`. */
const real = async (sel, opts) => {
  const at = await evaluate(`(() => {
    const e = document.querySelector(${q(sel)});
    if (!e) return null;
    e.scrollIntoView({ block: 'nearest' });
    const r = e.getBoundingClientRect();
    return [r.left + r.width / 2, r.top + r.height / 2];
  })()`);
  if (!at) throw new Error(`nothing at ${sel}`);
  await d.clickAt(at[0], at[1], opts);
  await sleep(150);
};
const buttons = (row) => evaluate(`[...document.querySelectorAll(${q(`${row} button`)})].map((x) => x.textContent.trim()).join()`);
const heightOf = (sel) => evaluate(`document.querySelector(${q(sel)}).getBoundingClientRect().height`);
const NAME = '[data-testid="loadout-name"]';
const SAVE = '[data-testid="loadout-save-new"]';
const NOTE = '[data-testid="text-editor"] [data-line-warning]';
/** Opens the rename box of the row at `row` by its "…" and Rename. */
const openRename = async (row, menu, item) => {
  await real(menu);
  await real(item);
  const box = await evaluate(`(() => { const x = document.activeElement; return x?.classList.contains('loadout-rename') ? [x.value, x.selectionStart, x.selectionEnd] : null; })()`);
  check(`${row}: the box opens with the name selected`, box !== null && box[1] === 0 && box[2] === box[0].length && box[0].length > 0, JSON.stringify(box));
  check(`${row}: no other button of the row shows`, (await buttons(row)) === '', await buttons(row));
};
const renameProgram = (i) => openRename(`[data-loadout="${i}"]`, `[data-testid="loadout-menu-${i}"]`, `[data-testid="loadout-rename-${i}"]`);

await d.load();
await d.namedCheckpoint('mid_act2');
await d.clearModals();
await d.speed(0);
await d.editSave(`(g) => { g.run.programs.forEach((p) => { p.entries = []; p.processors = 0; }); g.run.programs[0].processors = 1; if (!g.career.flags.includes('cortex')) g.career.flags = [...g.career.flags, 'cortex'].sort(); }`);
await d.clearModals();

// Three programs, and A (saved as Director), which loads one of them.
await d.writeProgram(0, 'idle\nidle');
await d.saveProgram('PhaseB');
await d.writeProgram(0, 'idle\nidle\nidle');
await d.saveProgram('PhaseC');
await d.writeProgram(0, 'load "PhaseB" into B\nload {idle; load "phaseb" into B} into C\nidle');
await d.saveProgram('Director');
const [pb, pc, dir] = [await slot('PhaseB'), await slot('PhaseC'), await slot('Director')];
await shot('library');

// 1 and 2. The rename.
const height = await heightOf(`[data-loadout="${pb}"]`);
await renameProgram(pb);
const grown = await heightOf(`[data-loadout="${pb}"]`);
check('the row keeps its height as it is renamed', Math.abs(grown - height) < 1.5, `${height} to ${grown}`);
await shot('renaming');
await d.type('Phase2');
const before = await lines(pb);
await real('[data-testid="library"] label');
check('1. a press elsewhere keeps the new name, the lines untouched', (await view(`library[${pb}].name`)) === 'Phase2' && (await lines(pb)) === before, `${await view(`library[${pb}].name`)}, ${await lines(pb)}`);
check('2. A names the new name', (await area()) === 'load "Phase2" into B\nload {idle; load "Phase2" into B} into C\nidle', JSON.stringify(await area()));
check('2. so does the saved program', (await lines(dir)) === 'Phase2 idle; load "Phase2" into B command', await lines(dir));
check('2. A is not marked unsaved', (await view('programs[0].unsaved')) === false && (await evaluate(`document.querySelector('[data-loadout="${dir}"]').className`)).includes('source-clean'));
await d.jump(1);
await d.clearModals();
check('2. the next pass loads it', (await view('programs[1].source')) === pb, String(await view('programs[1].source')));

// Esc, a blank name, a held one.
await renameProgram(pb);
await d.type('Nope');
await d.press('Escape');
await sleep(200);
check('Esc cancels, and the view stays', (await view(`library[${pb}].name`)) === 'Phase2' && (await d.exists('[data-testid="text-editor"]')));
await renameProgram(pb);
await d.press('Backspace');
await d.press('Enter', { text: '\r' });
await sleep(200);
check('a blank name changes nothing', (await view(`library[${pb}].name`)) === 'Phase2' && !(await d.exists('.loadout-rename')));
await renameProgram(pb);
await d.type('PhaseC');
await d.press('Enter', { text: '\r' });
await sleep(200);
check('a held name is refused, saying so', (await view(`library[${pb}].name`)) === 'Phase2' && (await d.noticeText()).includes('already named "PhaseC"'), await d.noticeText());

// The Text draft: typed while the game runs, so not applied; renamed with the rest.
await d.speed(1);
await evaluate(`(() => { const a = document.querySelector('[data-testid="text-editor-area"]'); a.focus(); a.setSelectionRange(a.value.length, a.value.length); document.execCommand('insertText', false, '\\nload   "Phase2" into D'); })()`);
await sleep(300);
await renameProgram(pb);
await d.type('PhaseB');
await d.press('Enter', { text: '\r' });
await sleep(300);
check('an open draft takes the name, still a draft', (await area()).endsWith('\nload   "PhaseB" into D') && (await area()).startsWith('load "PhaseB" into B') && (await view('programs[0].entries.length')) === 3, JSON.stringify(await area()));
// The same once a program's own pause (a `breakpoint`) stops the game: the rename doesn't apply it.
await d.speed(0);
await sleep(600);
await d.clearModals();
await d.writeProgram(0, 'load "PhaseB" into B\nbreakpoint\nidle');
await d.speed(1);
await evaluate(`(() => { const a = document.querySelector('[data-testid="text-editor-area"]'); a.focus(); a.setSelectionRange(a.value.length, a.value.length); document.execCommand('insertText', false, '\\nload "PhaseB" into D'); })()`);
await d.waitFor(`document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed === '0'`, 'the breakpoint');
await sleep(300);
await renameProgram(pb);
await d.type('PhaseX');
await d.press('Enter', { text: '\r' });
await sleep(1200);
check('a draft held at a breakpoint is renamed, not applied', (await area()).endsWith('\nload "PhaseX" into D') && (await view('programs[0].entries.length')) === 3, JSON.stringify(await area()));
await renameProgram(pb);
await d.type('PhaseB');
await d.press('Enter', { text: '\r' });
await sleep(300);
await d.clearModals();

// 4. Load over unsaved edits asks once.
const LOAD = (i) => `[data-testid="loadout-load-${i}"]`;
check('A has unsaved edits', (await view('programs[0].unsaved')) === true);
await real(LOAD(pc));
check('4. (Load) over unsaved edits a first press asks', (await text(LOAD(pc))) === 'Discard edits?' && (await view('programs[0].source')) === dir, await text(LOAD(pc)));
await shot('discard');
await real('[data-testid="library"] label');
check('a press elsewhere disarms it', (await text(LOAD(pc))) === 'Load', await text(LOAD(pc)));
await real(LOAD(pc));
await sleep(3300);
check('so do 3 seconds', (await text(LOAD(pc))) === 'Load', await text(LOAD(pc)));
await real(LOAD(pc));
await real(LOAD(pc));
check('5. a second press loads', (await view('programs[0].source')) === pc && (await area()).trimEnd() === 'idle\nidle\nidle', JSON.stringify(await area()));
await real(LOAD(pb));
check('5. over a clean tab Load loads at once', (await view('programs[0].source')) === pb && (await area()).trimEnd() === 'idle\nidle', JSON.stringify(await area()));

// 4. One place to save.
check('4. the box reads the source', (await value(NAME)) === 'PhaseB' && (await text(SAVE)) === 'Save', `${await value(NAME)}, ${await text(SAVE)}`);
await d.writeProgram(0, 'idle\nidle\nidle\nidle');
check('it still does over an edit', (await value(NAME)) === 'PhaseB' && (await view('programs[0].unsaved')) === true, await value(NAME));
await real(SAVE);
check('4. Save updates the source', (await view(`library[${pb}].entries.length`)) === 4 && (await view('programs[0].unsaved')) === false && (await view('library.length')) === 3);
await real(NAME, { clicks: 3 });
await d.type('PhaseC');
check("4. another program's name turns it to Replace", (await text(SAVE)) === 'Replace', await text(SAVE));
await shot('replace');
await real(SAVE);
check('4. one press replaces it', (await view(`library[${pc}].entries.length`)) === 4 && (await view('programs[0].source')) === pc && (await view('library.length')) === 3 && (await text(SAVE)) === 'Save');
await real(NAME, { clicks: 3 });
await d.type('phase10');
check('a name of no program reads Save', (await text(SAVE)) === 'Save');
await real(SAVE);
check('4. a new name adds a program, now the source', (await view('library.length')) === 4 && (await view('library[3].name')) === 'phase10' && (await view('programs[0].source')) === 3 && (await value(NAME)) === 'phase10');
await d.programTab(3);
check('the box follows the tab', /^Program D, run \d+$/.test(await value(NAME)), await value(NAME));
await d.programTab(0);
check('and back', (await value(NAME)) === 'phase10', await value(NAME));
check('no Save on a row', (await buttons(`[data-loadout="${pb}"]`)) === 'Load,…', await buttons(`[data-loadout="${pb}"]`));

// 3. The warning.
await d.writeProgram(0, 'load "Nothing" into B\nidle');
check('3. a name nothing is saved under is warned of', (await text(NOTE)) === '⚠ No saved program is named "Nothing".', await text(NOTE));
await shot('warning_text');
await evaluate(`document.querySelector('[data-testid="mode-blocks"]').click()`);
await sleep(400);
const chip = await text('.block-lines [data-line="0"] .line-status');
check('3. in Blocks too', chip === '⚠ not saved', String(chip));
const picker = await evaluate(`[...document.querySelectorAll('.block-lines [data-line="0"] select')].map((s) => [...s.options].map((o) => o.textContent.trim())).find((o) => o.includes('PhaseB'))`);
check('5. the Blocks picker lists by name', JSON.stringify(picker?.filter((x) => /^(Director|[Pp]hase)/.test(x))) === '["Director","phase10","PhaseB","PhaseC"]', JSON.stringify(picker));
await shot('warning_blocks');
await evaluate(`document.querySelector('[data-testid="mode-text"]').click()`);
await sleep(400);
await d.saveProgram('Nothing');
check('3. it goes once one is saved', (await text(NOTE)) === null, String(await text(NOTE)));
await d.writeProgram(0, 'load "Nothin" into B\nidle');
check('one letter off: the fix is offered', (await text('[data-testid="line-fix"]')) === '⚠ load "Nothing" into B', await text('[data-testid="line-fix"]'));
await real('[data-testid="line-fix"]');
await sleep(500);
check('and a click takes it', (await area()) === 'load "Nothing" into B\nidle' && (await text(NOTE)) === null, JSON.stringify(await area()));

// 5. The order.
const listed = () => evaluate(`[...document.querySelectorAll('[data-testid="library"] [data-loadout] .loadout-name')].map((x) => x.textContent.trim()).join()`);
await d.writeProgram(0, 'idle');
await d.saveProgram('Phase2');
const nothing = await slot('Nothing');
await real(`[data-testid="loadout-menu-${nothing}"]`);
await real(`[data-testid="loadout-startup-${nothing}"]`);
check('5. startup first, then by name, numbers by size', (await listed()) === 'Nothing,Director,Phase2,phase10,PhaseB,PhaseC', await listed());
await shot('order');

// 1. The Talents library and the Menu's saves.
await d.writeProgram(0, 'load talents "Main"\nidle');
await d.closeTakeover('programs');
await d.panel('cortex');
for (const name of ['Main', 'Late']) {
  await d.setValue('[data-testid="talents-name"]', name);
  await sleep(150);
  await d.click('[data-testid="talents-save-new"]', `save ${name}`);
  await sleep(200);
}
const setup = async (to, how) => {
  await openRename('[data-setup="0"]', '[data-testid="talents-menu-0"]', '[data-testid="talents-rename-0"]');
  await d.type(to);
  await how();
  await sleep(250);
  return view('talents[0].name');
};
check('1. a talent setup is renamed by a press elsewhere', (await setup('Early', () => real('.cx-talents-title'))) === 'Early');
check('its line in A too', (await view('programs[0].entries[0].target')) === 'Early');
check('a held name is refused there', (await setup('Late', () => d.press('Enter', { text: '\r' }))) === 'Early');
const told = await evaluate(`[...document.querySelectorAll('[role="status"], #notice, .cx-say, [data-testid="cortex-say"]')].map((x) => { const r = x.getBoundingClientRect(); const at = document.elementFromPoint(r.left + 5, r.top + r.height / 2); return [x.textContent.trim(), !!at && (x.contains(at) || at.contains(x))]; }).filter((x) => x[0])`);
check('saying so on screen', told.some(([t, seen]) => seen && t.includes('already named "Late"')), JSON.stringify(told));
await shot('talents');
await d.closeTakeover('cortex');
await d.menuTab('saves');
for (const name of ['One', 'Two']) {
  await d.setValue('[data-testid="save-name"]', name);
  await sleep(150);
  await d.click('[data-testid="save-new"]', `save ${name}`);
  await sleep(600);
}
const ROW = '[data-save-name="One"]';
await openRename(ROW, `${ROW} [data-testid="save-menu"]`, `${ROW} [data-testid="save-rename"]`);
await d.type('Three');
await real('[data-testid="saves"] h3');
await sleep(500);
const saves = () => evaluate(`[...document.querySelectorAll('[data-testid="saves"] [data-save-name]')].map((x) => x.dataset.saveName).sort().join()`);
check("1. a save is renamed by a press elsewhere", (await saves()) === 'Three,Two', await saves());
await shot('saves');

check('no page errors', b.errors.length === 0, b.errors.join('; '));
await b.close();
console.log(failed ? 'FAILED' : 'PASSED');
process.exit(failed ? 1 : 0);
