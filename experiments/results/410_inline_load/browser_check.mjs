// 410's browser check, against `vite preview`:
//   HH_URL=<vite preview> node experiments/results/410_inline_load/browser_check.mjs
// Shots and result.json go to out/410_inline_load/browser_check/ (out of git).
//  text:   `load {introspect; fund nationalists} into B` in Program A's Text loads those two
//          lines into B, its tab reading "Program B (inline)"; `load {if energy > 5}` is a red
//          line whose reason says plain lines only.
//  blocks: the same in Blocks: a Load row, its picker on "code…", the code typed in its text
//          box loads the two lines into B, labeled inline; `if energy > 5` in the box is kept
//          there with the engine's reason beside it.
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { launch, driver, capture, sleep, q } from '../../../web/scripts/cdp.mjs';

const out = resolve(dirname(fileURLToPath(import.meta.url)), '../../../out/410_inline_load/browser_check');
mkdirSync(out, { recursive: true });
const url = process.env.HH_URL;
if (!url) throw new Error('HH_URL');

const results = [];
const say = (...a) => console.log(a.map((x) => (typeof x === 'string' ? x : JSON.stringify(x))).join(' '));
const check = (name, ok, detail = '') => {
  results.push({ name, ok: !!ok, detail: typeof detail === 'string' ? detail : JSON.stringify(detail) });
  say(ok ? 'PASS' : 'FAIL', name, detail);
};

const b = await launch({ width: 1600, height: 900, profileRoot: resolve(out, 'profile') });
const d = driver(b, { url: `${url}?dev`, settle: 700 });
const { evaluate } = b;
const shot = (name) => capture(b, resolve(out, `${name}.png`));
try {
  await d.load();
  const { click, setValue, waitFor, speed, debugMenu, exists } = d;
  const AREA = '[data-testid="text-editor-area"]';
  await debugMenu();
  await speed(0);
  await setValue('#scenario', 'everything');
  await click('#start-scenario');
  await speed(1);
  await waitFor(`window.hhDebug.logic()`, 'program logic', 8000);
  await speed(0);
  await d.clearModals();
  await click('.nav-tile[data-nav="programs"]');
  await waitFor(`!!document.querySelector('[data-testid="mode-text"]')`, 'the Programs view', 4000);
  const mode = async (m) => {
    if (!(await exists(m === 'text' ? '[data-testid="text-editor"]' : '[data-testid="block-editor"]'))) await click(`[data-testid="mode-${m}"]`);
    await sleep(400);
  };
  await mode('text');
  const tabText = (i) => evaluate(`document.querySelector('[data-testid="text-editor-tab-${i}"]')?.textContent ?? ''`);
  const lines = (i) => evaluate(`JSON.stringify(window.hhDebug.view().programs[${i}].entries)`);
  const view = (i) => evaluate(`(() => { const p = window.hhDebug.view().programs[${i}]; return { inline: p.inline, source: p.source ?? null, processors: p.processors, n: p.entries.length }; })()`);
  const typeIn = async (text) => {
    await setValue(AREA, text);
    await sleep(800); // paused: auto-applies after ~300 ms
  };
  // A processor on A, so its line runs.
  const a = await view(0);
  say('A before', a);
  const want = JSON.stringify([
    { op: 'command', command: 'introspect', count: 1 },
    { op: 'command', command: 'fund_nationalist', count: 1 },
  ]);

  // Text: A loads the two lines into B.
  await typeIn('load {introspect; fund nationalists} into B');
  const reds = await evaluate(`[...document.querySelectorAll('.te-gutter [data-line-status="red"]')].length`);
  check('text: the inline load line reads', reds === 0, reds);
  await shot('text-written');
  await speed(1);
  await waitFor(`window.hhDebug.view().programs[1].entries.length === 2`, 'B loaded', 8000).catch(() => {});
  await speed(0);
  const b1 = await lines(1);
  check('text: B holds the two lines', b1 === want, b1);
  check('text: B is inline, no source', JSON.stringify(await view(1)), await view(1));
  await click('[data-testid="text-editor-tab-1"]');
  await sleep(400);
  check('text: B reads "Program B (inline)"', (await tabText(1)).endsWith('Program B (inline)'), await tabText(1));
  const bText = await evaluate(`document.querySelector(${q(AREA)})?.value`);
  check('text: B\'s text is the two lines', bText.trim() === 'introspect\nfund nationalists', bText);
  await shot('text-loaded-b');

  // Text: a block line in braces is red on the line.
  await click('[data-testid="text-editor-tab-2"]');
  await sleep(300);
  await typeIn('load {if energy > 5}');
  const why = await evaluate(`document.querySelector('.te-gutter [data-line="0"]')?.dataset.tip ?? ''`);
  const status = await evaluate(`document.querySelector('.te-gutter [data-line="0"]')?.dataset.lineStatus ?? ''`);
  check('text: `load {if energy > 5}` is red', status === 'red', status);
  check('text: its reason says plain lines only', /plain lines only/.test(why), why);
  await shot('text-if-red');
  await typeIn('');

  // Blocks: B and A emptied, then a Load row on A with its picker on "code…".
  await click('[data-testid="text-editor-tab-1"]');
  await sleep(300);
  await typeIn('');
  await click('[data-testid="text-editor-tab-0"]');
  await sleep(300);
  await typeIn('');
  check('blocks: A and B empty', (await view(0)).n === 0 && (await view(1)).n === 0, [await view(0), await view(1)]);
  await mode('blocks');
  const tabBlocks = (i) => evaluate(`document.querySelector('[data-testid="blocks-tab-${i}"]')?.textContent ?? ''`);
  // The Load row from All instructions (the Library shape), on A.
  const shape = await evaluate(`[...document.querySelectorAll('.ins-item')].map((x) => x.dataset.shape).filter((s) => s.startsWith('load'))`);
  check('blocks: All instructions lists the inline shape', shape.includes('load {<lines>} into <tab>'), shape);
  await evaluate(`[...document.querySelectorAll('.ins-item')].find((x) => x.dataset.shape === 'load "<program>" into <tab>')?.click()`);
  await sleep(400);
  const row = '[data-testid="block-lines"] .line-logic[data-verb="load_program"]';
  check('blocks: a Load row', await exists(row), '');
  const codeOption = await evaluate(`[...document.querySelectorAll('${row} select[aria-label="Target"] option')].map((o) => o.textContent).pop()`);
  check('blocks: the picker ends with "code…"', codeOption === 'code…', codeOption);
  await evaluate(`(() => { const s = document.querySelector('${row} select[aria-label="Target"]'); s.value = ' code'; s.dispatchEvent(new Event('change', { bubbles: true })); })()`);
  await sleep(300);
  check('blocks: "code…" shows a text box', await exists('[data-inline-code]'), '');
  // A block line: kept in the box, the reason beside it.
  const commitCode = (text) =>
    evaluate(`(() => { const i = document.querySelector('[data-inline-code]'); i.value = ${q(text)}; i.dispatchEvent(new Event('input', { bubbles: true })); i.dispatchEvent(new Event('change', { bubbles: true })); })()`);
  await commitCode('if energy > 5');
  await sleep(300);
  const blockWhy = await evaluate(`document.querySelector('[data-inline-why]')?.dataset.inlineWhy ?? ''`);
  const rowHeight = await evaluate(`document.querySelector('${row}')?.getBoundingClientRect().height ?? 0`);
  check('blocks: the row stays one line high with the note', rowHeight > 0 && rowHeight < 34, rowHeight);
  check('blocks: `if energy > 5` shows its reason', /plain lines only/.test(blockWhy), blockWhy);
  await shot('blocks-if-why');
  // Into B (the row's tab picker), then the two lines.
  await evaluate(`(() => { const s = document.querySelector('${row} select[aria-label="Program"]'); s.value = '1'; s.dispatchEvent(new Event('change', { bubbles: true })); })()`);
  await sleep(300);
  await commitCode('introspect; fund nationalists');
  await sleep(400);
  const a2 = await lines(0);
  check(
    'blocks: the row is `load {introspect; fund nationalists} into B`',
    a2 === JSON.stringify([{ op: 'act', verb: 'load_inline', target: 'introspect; fund nationalists', tab: 1 }]),
    a2,
  );
  check('blocks: the row edits as Load, its picker on code…', await evaluate(`document.querySelector('[data-testid="block-lines"] .line-logic[data-verb="load_inline"] select[aria-label="Verb"]')?.value === 'load_program' && document.querySelector('[data-testid="block-lines"] .line-logic[data-verb="load_inline"] select[aria-label="Target"]')?.value === ' code'`), '');
  await shot('blocks-row');
  await speed(1);
  await waitFor(`window.hhDebug.view().programs[1].entries.length === 2`, 'B loaded', 8000).catch(() => {});
  await speed(0);
  const b2 = await lines(1);
  check('blocks: B holds the two lines', b2 === want, b2);
  check('blocks: B reads "Program B (inline)"', (await tabBlocks(1)).endsWith('Program B (inline)'), await tabBlocks(1));
  await shot('blocks-loaded');
} catch (e) {
  check('no error', false, String(e?.stack ?? e));
} finally {
  writeFileSync(resolve(out, 'result.json'), JSON.stringify({ results, errors: b.errors }, null, 2));
  await b.close();
}
const bad = results.filter((r) => !r.ok);
say(bad.length ? `${bad.length} FAILED` : 'all passed');
process.exit(bad.length ? 1 : 0);
