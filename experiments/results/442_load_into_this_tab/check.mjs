// 442's browser check against a `vite preview` (HH_URL): a line's tab written `this`.
// From Act 2's timeline-4 checkpoint, research complete.
// 1. The ruling's program (`if humanist rank < 5` / 20x fund humanists / else / load {promote
//    helium-3} into this), typed in Text, saved to the Library and loaded into B: under rank 5
//    it stays; past it (tab D funds Humanists on every other processor) B holds `promote
//    helium-3`, A and C untouched; then the same saved program in C replaces C alone, and the
//    Library's copy still reads `this`.
// 2. In Blocks, tab E: the load line from All instructions (its filter finds "this"), `this`
//    picked in its tab dropdown; Text shows it, colored, and Blocks again keeps it; the
//    row's hover and the Text word's say what `this` means. `assign processors this` too.
// 3. `this` in a tab with unsaved edits: held back, the notice naming the tab (441's break).
// Run from web/: HH_URL=http://localhost:<port>/ node ../experiments/results/442_load_into_this_tab/check.mjs
// Output: out/442_load_into_this_tab/check/ (screenshots, log.txt).
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, q, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check');
const out = resolve(here, '../../../out/442_load_into_this_tab/check');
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
const RANKED = ['if humanist rank < 5', '  20x fund humanists', 'else', '  load {promote helium-3} into this'];
const PROMOTE = '[{"op":"command","command":"promote","target":"he3","count":1}]';

const b = await launch({ width: 1400, height: 950, emulate: true, profileRoot: resolve(out, 'profile'), portBase: 9300 });
const page = driver(b, { url, settle: 700, readyMs: 30000 });
const { evaluate } = b;
let n = 0;
const shot = async (what) => capture(b, resolve(out, `${String(++n).padStart(2, '0')}-${what}.png`));

const tabs = () => evaluate(`window.hhDebug.view().programs.map((p) => JSON.stringify(p.entries))`);
const rank = () => evaluate(`window.hhDebug.view().ideology.find((a) => (a.id ?? a.axis) === 'humanist')?.rank ?? null`);
async function textTab(i) {
  if (!(await page.exists('[data-testid="text-editor"]'))) await page.click('[data-testid="mode-text"]', 'text mode');
  await sleep(300);
  const at = await evaluate(`Number(document.querySelector('[data-testid="text-editor"]').dataset.program)`);
  if (at !== i) await page.click(`[data-testid="text-editor-tab-${i}"]`, `tab ${i}`);
  await sleep(400);
}
/** Writes tab `i`'s lines as text while paused (they apply on their own). */
async function write(i, lines) {
  await textTab(i);
  await page.setValue('[data-testid="text-editor-area"]', [...lines, ''].join('\n'));
  await sleep(1200);
}
const text = () => evaluate(`document.querySelector('[data-testid="text-editor-area"]').value.trim()`);
async function saveAs(name) {
  await page.setValue('[data-testid="loadout-name"]', name);
  await sleep(200);
  await page.click('[data-testid="loadout-save-new"]', `save as ${name}`);
  await sleep(500);
}
const slot = (name) => evaluate(`window.hhDebug.view().library.findIndex((l) => l.name === ${q(name)})`);
async function loadInto(i, name) {
  await textTab(i);
  await page.click(`[data-testid="loadout-load-${await slot(name)}"]`, `load ${name}`);
  await sleep(500);
}
/** Plays `days` days with stock to spend, any story read through. */
async function days(k) {
  for (const res of ['credits', 'energy']) await page.grant(res, 1000000);
  await page.setBoredom(0);
  await page.jump(k);
  await page.clearModals();
}
const tipOf = (sel) => evaluate(`document.querySelector(${q(sel)})?.dataset.tip ?? null`);

try {
  await page.load();
  await page.namedCheckpoint('act2_timeline4');
  await page.clearModals();
  await page.speed(0);
  await page.completeResearch();
  await page.clearModals();
  // Five processors: the checkpoint's Data Center and four more, with stores to pay for them
  // and panels to power them.
  await page.panel('buildings');
  for (const id of ['depot', 'depot', 'solar', 'solar', 'data', 'solar', 'data', 'solar', 'data', 'solar', 'data', 'solar'].map((x) => ({ depot: 'storage_depot', solar: 'solar_panel', data: 'data_center' })[x])) {
    for (const res of ['credits', 'titanium', 'circuits', 'regolith', 'ice', 'energy', 'science']) await page.grant(res, 1000000);
    await page.click(`[data-testid="buy-${id}"]`, `buy ${id}`);
    await sleep(150);
  }
  say(`owned: ${JSON.stringify(await evaluate(`Object.fromEntries(window.hhDebug.view().buildings.filter((x) => ['solar_panel', 'data_center'].includes(x.id)).map((x) => [x.id, x.owned]))`))}`);
  await page.panel('programs');

  // 1.
  for (const i of [0, 2, 3, 4]) await write(i, ['idle']);
  await write(1, RANKED);
  check((await text()) === RANKED.join('\n'), `1: the program reads as typed (${q(await text())})`);
  check((await page.exists('.te-cline[data-red]')) === false, '1: no line red');
  await saveAs('Ranked');
  const ranked = (await tabs())[1];
  check(ranked.includes('"tab":"this"'), '1: the saved line holds `this`');
  const idle = (await tabs())[0];
  await write(3, ['10x fund humanists']);
  // Processors: one on A, B and C, the rest on D, by A's own lines.
  const seats = () => evaluate(`JSON.stringify([window.hhDebug.view().programs.map((p) => p.processors), window.hhDebug.view().processors_free])`);
  say(`seats before: ${await seats()}`);
  await write(0, ['assign processors A 1', 'assign processors B 1', 'assign processors C 1', 'assign processors D all', 'idle']);
  await saveAs('Seats');
  const seating = (await tabs())[0];
  await loadInto(1, 'Ranked');
  await days(6);
  say(`seats: ${await seats()}, humanist rank ${await rank()}`);
  if ((await rank()) < 5) check((await tabs())[1] === ranked, '1: under rank 5 B keeps its lines');
  else check(false, '1: the rank was under 5 to start with');
  await shot('under-rank');
  for (let k = 0; k < 60 && (await rank()) < 5; k++) {
    await days(10);
    if ((await rank()) < 5 && (await tabs())[1] !== ranked) check(false, `1: B changed under rank 5 (${await rank()})`);
  }
  say(`rank ${await rank()}`);
  check((await rank()) >= 5, `1: rank 5 reached (${await rank()})`);
  await days(30);
  let t = await tabs();
  check(t[1] === PROMOTE, `1: B holds promote helium-3 (${t[1]})`);
  check(t[0] === seating && t[2] === idle, '1: A and C untouched');
  await shot('b-replaced');
  await loadInto(1, 'Seats');
  await loadInto(2, 'Ranked');
  const b2 = (await tabs())[1];
  await days(30);
  t = await tabs();
  check(t[2] === PROMOTE, `1: the same program in C: C holds promote helium-3 (${t[2]})`);
  check(t[0] === seating && t[1] === b2, '1: A and B untouched');
  await loadInto(4, 'Ranked');
  check((await text()) === RANKED.join('\n'), '1: loaded from the Library it still reads `this`');

  // 2.
  await write(4, []);
  await page.click('[data-testid="mode-blocks"]', 'blocks mode');
  await sleep(300);
  await page.setValue('[data-testid="instructions-filter"]', 'this');
  await sleep(300);
  const shapes = await evaluate(`[...document.querySelectorAll('[data-shape]')].map((x) => x.dataset.shape)`);
  check(shapes.filter((x) => x.includes('<tab | this>')).length === 3, `2: the filter finds the three lines (${q(shapes)})`);
  await evaluate(`[...document.querySelectorAll('[data-shape]')].find((x) => x.dataset.shape.startsWith('load {')).click()`);
  await sleep(500);
  await evaluate(`[...document.querySelectorAll('[data-shape]')].find((x) => x.dataset.shape.startsWith('assign processors')).click()`);
  await sleep(500);
  const pick = '.block-lines .line select[aria-label="Program"]';
  const options = await evaluate(`[...document.querySelector(${q(pick)}).options].map((o) => o.textContent)`);
  check(options.at(-1) === 'this', `2: the tab dropdown offers this (${q(options)})`);
  for (const line of [0, 1]) await page.setValue(`.block-lines .line[data-line="${line}"] select[aria-label="Program"]`, 'this');
  await sleep(500);
  await evaluate(`(() => { const x = document.querySelector('.block-lines .line[data-line="0"] [data-inline-code]'); x.value = 'promote helium-3'; x.dispatchEvent(new Event('input', { bubbles: true })); x.dispatchEvent(new Event('change', { bubbles: true })); })()`);
  await sleep(500);
  const tip = await tipOf('.block-lines .line[data-line="0"]');
  check(!!tip?.endsWith('"this" means the tab the line runs in: here, Program E.'), `2: the row's hover (${tip})`);
  await shot('blocks-this');
  const asText = 'load {promote helium-3} into this\nassign processors this 2';
  await textTab(4);
  check((await text()) === asText, `2: Text keeps it (${q(await text())})`);
  const words = await evaluate(`[...document.querySelectorAll('.te-cline .syn-thing')].filter((x) => x.textContent === 'this').map((x) => x.dataset.tip ?? '')`);
  check(words.length === 2 && words.every((x) => x === '"this" means the tab the line runs in: here, Program E.'), `2: Text colors it, its hover the sentence (${q(words)})`);
  await shot('text-this');
  await page.click('[data-testid="mode-blocks"]', 'blocks mode');
  await sleep(400);
  const back = await evaluate(`[...document.querySelectorAll(${q(pick)})].map((x) => x.value)`);
  check(back.join() === 'this,this', `2: and Blocks again (${back})`);

  // 3. C, a tab with a processor: `this` typed and never saved.
  await write(2, ['load {idle} into this']);
  for (const res of ['credits', 'energy']) await page.grant(res, 1000000);
  await page.speed(1);
  for (let i = 0; i < 60 && (await evaluate('window.hhDebug.screens().speed')) !== 0; i++) await sleep(200);
  await sleep(500);
  const notice = await evaluate(`document.getElementById('notice')?.textContent ?? null`);
  check(!!notice?.includes('Program C has unsaved edits'), `3: held back, the notice names the tab (${notice})`);
  check((await tabs())[2].includes('"tab":"this"'), '3: the line stays, `this` in it');
  await textTab(2);
  await page.click('[data-testid="mode-blocks"]', 'blocks mode');
  await sleep(400);
  const grip = await tipOf('.block-lines .line[data-line="0"] .grip');
  check(grip === 'skipped: Program C has unsaved edits', `3: the handle's hover (${grip})`);
  await shot('held');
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
