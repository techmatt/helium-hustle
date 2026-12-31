// 624's browser check, against a `vite preview` of this tree's build (from the repo root; under a minute):
//
//   HH_URL=http://localhost:PORT/ node experiments/results/624_rename_button_on_saved_rows/check.mjs
//
// In the Library, the talents library and the Menu's saves: the row's buttons in order, one press on Rename opens
// the name box, "…" without Rename, and with 40-character names in a scrolling list every row on one line, at 1280
// (the narrowest window supported) and 1200 (where the page stops shrinking). Screenshots go to out/.
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, q, sleep } from '../../../web/scripts/cdp.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const out = resolve(root, 'out/624_rename_button_on_saved_rows');
mkdirSync(out, { recursive: true });
let failed = false;
const check = (name, ok, note = '') => {
  if (!ok) failed = true;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note === '' ? '' : `: ${note}`}`);
};
const HEIGHT = 800;
const b = await launch({ width: 1280, height: HEIGHT, emulate: true, profileRoot: resolve(out, 'profile') });
const { evaluate } = b;
const d = driver(b, { url: pageUrl('check624') });
const shot = (name) => capture(b, resolve(out, `${name}.png`));
const LONG = (n) => `Wide Moments With Many Wandering Wo ${n}`.padEnd(40, 'W');
const real = async (sel) => {
  const at = await evaluate(`(() => {
    const e = document.querySelector(${q(sel)});
    if (!e) return null;
    e.scrollIntoView({ block: 'nearest' });
    const r = e.getBoundingClientRect();
    return [r.left + r.width / 2, r.top + r.height / 2];
  })()`);
  if (!at) throw new Error(`nothing at ${sel}`);
  await d.clickAt(at[0], at[1]);
  await sleep(120);
};
const buttons = (sel) => evaluate(`[...document.querySelectorAll(${q(`${sel} button`)})].map((x) => x.textContent.trim()).join()`);

/** Every row of `list` on one line, whole inside it, the long names cut with room left. */
const fits = async (what, list) => {
  const rows = await evaluate(`(() => {
    const ul = document.querySelector(${q(list)});
    const right = ul.getBoundingClientRect().left + ul.clientLeft + ul.clientWidth;
    return [...ul.querySelectorAll('.loadout-row')].map((row) => {
      const kids = [...row.children].map((e) => ({ e, r: e.getBoundingClientRect() }));
      const name = row.querySelector('.loadout-name');
      const oneLine = kids.every(({ e, r }) => r.height < 26 && e.scrollHeight <= e.clientHeight + 3 && Math.abs(r.top + r.height / 2 - (kids[0].r.top + kids[0].r.height / 2)) < 3);
      const apart = kids.every(({ r }, i) => i === 0 || r.left >= kids[i - 1].r.right - 0.5);
      const uncut = kids.every(({ e, r }) => e === name || (e.scrollWidth <= e.clientWidth + 1 || getComputedStyle(e).display === 'inline'));
      return { ok: oneLine && apart && uncut && kids.at(-1).r.right <= right + 0.5, name: Math.round(name.getBoundingClientRect().width), cut: name.scrollWidth > name.clientWidth, dots: getComputedStyle(name).textOverflow, text: row.textContent };
    });
  })()`);
  const bar = await evaluate(`(() => { const u = document.querySelector(${q(list)}); return u.scrollHeight > u.clientHeight; })()`);
  const bad = rows.filter((r) => !r.ok || r.name < 40 || (r.text.includes('Wandering') && r.cut && r.dots !== 'ellipsis'));
  check(`${what}: ${rows.length} rows on one line, nothing cut but names`, rows.length > 0 && bad.length === 0, `name ${Math.min(...rows.map((r) => r.name))}px at least, ${rows.filter((r) => r.cut).length} cut${bar ? ', scrolling' : ''}${bad.length ? ` ${JSON.stringify(bad.slice(0, 2))}` : ''}`);
};
/** The hover of a long name gives it whole. */
const hoverWhole = async (what, sel, name) => {
  await evaluate(`document.querySelector(${q(sel)}).scrollIntoView({ block: 'nearest' })`);
  await d.hover(sel, 700);
  // The row's own text is one hit; the card's is another.
  const seen = await evaluate(`[...document.querySelectorAll('body *')].filter((e) => e.children.length === 0 && e.textContent.includes(${q(name)}) && !e.closest('.loadout-row') && e.getClientRects().length > 0).length`);
  check(`${what}: a cut name's hover gives it whole`, seen > 0);
  await d.clickAt(2, 2).catch(() => {});
};
/** Rename from the row itself, with "…" open first: it closes, and the box takes the row. */
const renames = async (what, row, menu, rename, expect, left) => {
  check(`${what}: the row's buttons`, (await buttons(`${row} .loadout-row`)) === expect, await buttons(`${row} .loadout-row`));
  await real(menu);
  check(`${what}: "…" lists`, (await buttons(`${row} .loadout-menu`)) === left, await buttons(`${row} .loadout-menu`));
  await real(rename);
  const box = await evaluate(`(() => { const x = document.activeElement; return x?.classList.contains('loadout-rename') && x.closest(${q(row)}) ? [x.value, x.selectionStart, x.selectionEnd] : null; })()`);
  check(`${what}: one press on Rename opens the box, the name selected`, box !== null && box[0].length > 0 && box[1] === 0 && box[2] === box[0].length, JSON.stringify(box));
  check(`${what}: no button or menu beside the box`, (await buttons(row)) === '', await buttons(row));
  await d.press('Escape');
  await sleep(120);
  check(`${what}: Esc gives the row back`, (await buttons(`${row} .loadout-row`)) === expect);
};
/** With the row above's "…" open, a press on a lower row's Rename held as a hand holds it: the open strip must not go
 * (and the row move up from under the press) before the button is let go. Then Tab still closes an open one. */
const pressedBelow = async (what, menu, rename, row) => {
  await real(menu);
  const at = await evaluate(`(() => { const r = document.querySelector(${q(rename)}).getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()`);
  const mouse = (type) => b.send('Input.dispatchMouseEvent', { type, ...at, button: 'left', clickCount: 1 });
  await mouse('mousePressed');
  await sleep(150);
  await mouse('mouseReleased');
  await sleep(150);
  check(`${what}: one press on Rename below an open "…" opens the box and closes the menu`, (await d.exists(`${row} .loadout-rename`)) && !(await d.exists('.loadout-menu')));
  await d.press('Escape');
  await sleep(120);
  if (await d.exists('.loadout-menu')) await real(menu);
  await real(menu);
  await evaluate(`document.querySelector(${q(`${row} button`)}).focus()`);
  await sleep(120);
  check(`${what}: focus leaving the row closes its menu`, !(await d.exists('.loadout-menu')));
};
const widths = async (go) => {
  for (const width of [1200, 1280]) {
    await b.send('Emulation.setDeviceMetricsOverride', { width, height: HEIGHT, deviceScaleFactor: 1, mobile: false });
    await sleep(250);
    await go(width);
  }
};

await d.load();
await d.namedCheckpoint('mid_act2');
await d.clearModals();
await d.speed(0);
await d.editSave(`(g) => { g.run.programs.forEach((p) => { p.entries = []; p.processors = 0; }); for (const f of ['cortex', 'metaprogramming']) if (!g.career.flags.includes(f)) g.career.flags = [...g.career.flags, f].sort(); }`);
await d.clearModals();

// The Library: enough programs to scroll, the widest row marked startup.
await d.writeProgram(0, Array(12).fill('idle').join('\n'));
for (let i = 0; i < 12; i++) await d.saveProgram(LONG(i));
const LIB = '[data-testid="library"] .library-list';
await real('[data-testid="loadout-menu-0"]');
const marks = await d.exists('[data-testid="loadout-startup-0"]');
check('the Library: Startup is offered', marks);
if (marks) await real('[data-testid="loadout-startup-0"]');
else await real('[data-testid="loadout-menu-0"]');
await renames('the Library', '[data-loadout="1"]', '[data-testid="loadout-menu-1"]', '[data-testid="loadout-rename-1"]', 'Rename,Load,…', marks ? 'Startup,Delete' : 'Delete');
await pressedBelow('the Library', '[data-testid="loadout-menu-1"]', '[data-testid="loadout-rename-3"]', '[data-loadout="3"]');
await hoverWhole('the Library', '[data-loadout="1"] .loadout-name', LONG(1));
await d.writeProgram(0, 'idle\nidle');
await widths(async (w) => {
  await fits(`the Library at ${w}`, LIB);
  await real('[data-testid="loadout-load-0"]');
  const asks = await evaluate(`document.querySelector('[data-testid="loadout-load-0"]').textContent`);
  await fits(`the Library at ${w}, its startup row's Load reading "${asks}"`, LIB);
  check('it asks', asks === 'Discard edits?');
  await shot(`library_${w}`);
  await real('[data-testid="library"] label');
});

// The talents library, scrolling, and in planner mode.
await d.closeTakeover('programs');
await d.panel('cortex');
for (let i = 0; i < 9; i++) {
  await d.setValue('[data-testid="talents-name"]', LONG(i));
  await sleep(80);
  await d.click('[data-testid="talents-save-new"]', `save ${i}`);
  await sleep(100);
}
const TAL = '.cx-talents-list';
await renames('the talents', '[data-setup="0"]', '[data-testid="talents-menu-0"]', '[data-testid="talents-rename-0"]', 'Rename,Load,Overwrite,…', 'Delete');
await pressedBelow('the talents', '[data-testid="talents-menu-0"]', '[data-testid="talents-rename-1"]', '[data-setup="1"]');
await hoverWhole('the talents', '[data-testid="talents-name-0"]', LONG(0));
await widths(async (w) => {
  await fits(`the talents at ${w}`, TAL);
  await shot(`talents_${w}`);
});
await d.click('#cortex-planner', 'planner mode');
await sleep(300);
await fits('the talents in planner mode', TAL);
await d.click('#cortex-planner', 'planner mode off');
await d.closeTakeover('cortex');

// The Menu's saves, and its autosaves.
await d.menuTab('saves');
for (let i = 0; i < 3; i++) {
  await d.setValue('[data-testid="save-name"]', LONG(i));
  await sleep(100);
  await d.click('[data-testid="save-new"]', `save ${i}`);
  await d.waitFor(`!!document.querySelector('[data-save-name=${q(LONG(i))}]')`, `save ${i} listed`);
}
const ROW = `[data-testid="saves"] [data-save-name="${LONG(1)}"]`;
await renames('the saves', ROW, `${ROW} [data-testid="save-menu"]`, `${ROW} [data-testid="save-rename"]`, 'Rename,Load,Overwrite,…', 'Export,Delete');
// Newest first: row 0 is above row 2.
await pressedBelow('the saves', '[data-save-row="0"] [data-testid="save-menu"]', '[data-save-row="2"] [data-testid="save-rename"]', '[data-save-row="2"]');
await hoverWhole('the saves', `${ROW} .save-name`, LONG(1));
const autos = await evaluate(`[...document.querySelectorAll('[data-testid="autosaves"] .loadout-row')].map((r) => [...r.querySelectorAll('button')].map((x) => x.textContent.trim()).join())`);
check('an autosave gains no Rename', autos.length > 0 && autos.every((x) => x === 'Load,…'), JSON.stringify(autos));
await widths(async (w) => {
  await fits(`the saves at ${w}`, '[data-testid="saves"] .library-list');
  if (autos.length) await fits(`the autosaves at ${w}`, '[data-testid="autosaves"] .library-list');
  await shot(`saves_${w}`);
});

check('no page errors', b.errors.length === 0, b.errors.join('; '));
await b.close();
console.log(failed ? 'FAILED' : 'PASSED');
process.exit(failed ? 1 : 0);
