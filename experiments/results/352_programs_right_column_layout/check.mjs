// 352's browser check, against a `vite preview` (HH_URL), cheats on: the Programs view's
// right column is Variables, Library, All instructions (top to bottom), the main area only
// the program; Variables a table with an add row, scrolling past ~6 rows; the Library's
// save box on top, rows with Load and a "…" menu (Overwrite, Rename, Delete); both fold to
// a counted header. Both modes. Shots to out/352_programs_right_column_layout/shots.
// Run from web/:  HH_URL=http://localhost:64004/ node ../experiments/results/352_programs_right_column_layout/check.mjs
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check352');
const out = resolve(here, '../../../out/352_programs_right_column_layout');
const shots = resolve(out, 'shots');
mkdirSync(shots, { recursive: true });
const b = await launch({ width: 1280, height: 900, emulate: true, profileRoot: resolve(out, 'profile'), portBase: 9870 });
const { evaluate } = b;
const page = driver(b, { url, settle: 700, readyMs: 30000 });
const { waitFor, click, exists, load, panel, setValue } = page;
let failed = false;
const check = (ok, what) => {
  if (!ok) failed = true;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
};
const shot = (name) => capture(b, resolve(shots, `${name}.png`));
const settle = () => sleep(400);

/** The view's layout: the right column's children in order, and what the main area holds. */
const layout = () =>
  evaluate(`(() => {
    const side = document.querySelector('.te-main > .te-side');
    const kids = side ? [...side.children].map((c) => c.dataset.testid ?? c.className) : null;
    const main = document.querySelector('.te-main > :first-child');
    const editor = document.querySelector('[data-testid="block-editor"], [data-testid="text-editor"]');
    const strays = editor ? [...editor.querySelectorAll('[data-testid="variables-panel"], [data-testid="library"], [data-testid="instructions"]')].filter((e) => !side?.contains(e)).length : -1;
    const r = (sel) => { const e = document.querySelector(sel); if (!e) return null; const x = e.getBoundingClientRect(); return { l: Math.round(x.left), t: Math.round(x.top), b: Math.round(x.bottom), h: Math.round(x.height) }; };
    return { kids, main: main?.className ?? null, strays, side: r('.te-side'), ins: r('[data-testid="instructions"]'), vars: r('[data-testid="variables-panel"]'), lib: r('[data-testid="library"]'), scroll: r('.variables-scroll') };
  })()`);

try {
  await load();
  await settle();
  // The act's scene and the story's first pages, read away (344's check).
  for (let i = 0; i < 40; i++) {
    if (await exists('[data-testid="scene"]')) await click('[data-testid="scene"]');
    else if (await exists('[data-testid="story-next"]')) await click('[data-testid="story-next"]');
    else break;
    await sleep(600);
  }
  await evaluate(`document.querySelector('#speeds button[data-speed="0"]')?.click()`);
  await panel('commands');
  await click('[data-testid="add-cloud_compute"]');
  await click('[data-testid="add-idle"]');
  await settle();
  await click('[data-testid="open-editor"]');
  await waitFor(`!!document.querySelector('[data-testid="mode-text"]')`, 'the Programs view', 8000);
  await click('[data-testid="mode-blocks"]');
  await settle();
  // Eight variables: past the ~6 rows the table shows before it scrolls.
  for (let i = 0; i < 8; i++) {
    await setValue('.variable-new-name', `VAR_${String.fromCharCode(65 + i)}`);
    await setValue('.variable-new-value', String(i * 10));
    await click('[data-testid="variable-add"]');
    await sleep(80);
  }
  await setValue('[data-testid="loadout-name"]', 'Seller');
  await click('[data-testid="loadout-save-new"]');
  await settle();
  for (const mode of ['blocks', 'text']) {
    await click(`[data-testid="mode-${mode}"]`);
    await settle();
    const l = await layout();
    console.log(`note ${mode}: ${JSON.stringify(l)}`);
    check(JSON.stringify(l.kids) === JSON.stringify(['variables-panel', 'library', 'instructions']), `${mode}: the right column is Variables, Library, All instructions: ${l.kids}`);
    check(l.strays === 0, `${mode}: nothing of the three outside the right column`);
    check(/block-main|te-editor/.test(l.main ?? ''), `${mode}: the main area is the program: ${l.main}`);
    check(!!l.vars && !!l.lib && !!l.ins && l.vars.b <= l.lib.t && l.lib.b <= l.ins.t, `${mode}: stacked top to bottom`);
    check(!!l.ins && !!l.side && Math.abs(l.ins.b - l.side.b) <= 2, `${mode}: All instructions fills to the column's foot`);
    const rows = await evaluate(`document.querySelectorAll('.variables-table tbody tr').length`);
    const sc = await evaluate(`(() => { const e = document.querySelector('.variables-scroll'); return e ? e.scrollHeight > e.clientHeight : null; })()`);
    check(rows === 8 && sc === true, `${mode}: 8 variable rows, the table scrolls on its own (${rows}, ${sc})`);
    await shot(`${mode}`);
  }
  // The "…" menu.
  await click('[data-testid="loadout-menu-0"]');
  await settle();
  const items = await evaluate(`[...document.querySelectorAll('[data-loadout="0"] [role="menuitem"]')].map((e) => e.textContent.trim())`);
  check(['Overwrite', 'Rename', 'Delete'].every((x) => items.includes(x)), `the … menu: ${items}`);
  const lines = await evaluate(`document.querySelector('[data-loadout="0"] .loadout-lines')?.textContent ?? ''`);
  check(/2 lines/.test(lines), `the row's line count: ${lines}`);
  await shot('menu');
  // A press outside the row closes the menu; Rename (from the menu) focuses its box.
  // A real press (the driver's click is element.click(), no pointerdown) on the filter box.
  const at = await evaluate(`(() => { const r = document.querySelector('[data-testid="instructions-filter"]').getBoundingClientRect(); return { x: r.left + 20, y: r.top + r.height / 2 }; })()`);
  for (const type of ['mousePressed', 'mouseReleased']) await b.send('Input.dispatchMouseEvent', { type, x: at.x, y: at.y, button: 'left', clickCount: 1 });
  await settle();
  check(!(await evaluate(`!!document.querySelector('.loadout-menu')`)), 'a press outside closes the … menu');
  await click('[data-testid="loadout-menu-0"]');
  await click('[data-testid="loadout-rename-0"]');
  await settle();
  check(await evaluate(`document.activeElement?.classList.contains('loadout-rename') ?? false`), 'Rename focuses the name box');
  // Fold both.
  await click('[data-testid="variables-fold"]');
  await click('[data-testid="library-fold"]');
  await settle();
  const heads = await evaluate(`[...document.querySelectorAll('.te-side .pv-head')].map((h) => h.querySelector('.pv-title').textContent.trim() + ' ' + h.querySelector('.pv-count').textContent.trim())`);
  check(JSON.stringify(heads) === JSON.stringify(['Variables 8', 'Library 1/12']) || (heads[0] === 'Variables 8' && /^Library 1\/\d+$/.test(heads[1])), `folded headers: ${heads}`);
  check(!(await evaluate(`!!document.querySelector('.variables-table, .library-list')`)), 'folded: no table or list');
  await shot('folded');
  await click('[data-testid="variables-fold"]');
  await click('[data-testid="library-fold"]');
} catch (e) {
  check(false, `ran: ${String(e.stack ?? e).slice(0, 400)}`);
  await shot('error').catch(() => {});
}
for (const x of b.errors ?? []) check(false, `page error: ${String(x).slice(0, 300)}`);
await b.close?.();
console.log(failed ? 'FAILED' : 'all ok');
process.exit(failed ? 1 : 0);
