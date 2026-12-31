// 607's browser check, against a `vite preview` (HH_URL), after `npm run build` (~30 s):
//   HH_URL=http://localhost:<port>/ node experiments/results/607_variables_multiply_and_divide/check.mjs
// (a) In Text, a program sets a variable from a reading, divides it by 3 and builds up to it. (b) The same program
// made in Blocks alone: the instruction list and the rows' Edit button. (c) Both survive a save to the
// Library, a reload and a load. (d) A division by a variable at 0 fails with its reason, in both modes; a typed `/ 0` is
// red. Shots: out/607_variables_multiply_and_divide/shots.
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, q, sleep } from '../../../web/scripts/cdp.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const out = resolve(root, 'out/607_variables_multiply_and_divide');
const shots = resolve(out, 'shots');
mkdirSync(shots, { recursive: true });

let failed = 0;
const check = (name, ok, note = '') => {
  if (!ok) failed++;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note !== '' ? `: ${note}` : ''}`);
};

const b = await launch({ width: 1280, height: 900, emulate: true, profileRoot: resolve(out, 'profile'), portBase: 9360 });
const { evaluate } = b;
const d = driver(b, { url: pageUrl('check607'), settle: 500 });
const view = (js) => evaluate(`((v) => (${js}))(window.hhDebug.view())`);
const variable = (name) => view(`Number(v.variables.find((x) => x.name === ${q(name)})?.current)`);
const owned = (id) => view(`v.buildings.find((x) => x.id === ${q(id)}).owned`);
const area = () => evaluate(`document.querySelector('[data-testid="text-editor-area"]').value`);
const rows = () => evaluate(`[...document.querySelectorAll('.block-lines .line')].map((l) => l.querySelector('.line-main').innerText.replace(/\\s+/g, ' ').trim())`);
/** The middle of an element, for a real click. */
const press = async (sel, nth = 0) => {
  const at = await evaluate(`(() => { const e = [...document.querySelectorAll(${q(sel)})].at(${nth}); if (!e) return null; e.scrollIntoView({ block: 'center' }); const r = e.getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; })()`);
  if (!at) throw new Error(`nothing at ${sel} (${nth})`);
  await d.clickAt(...at);
  await sleep(250);
};
/** Blocks row `row`'s Edit button, then `text` typed over its line. */
const editRow = async (row, text) => {
  await press(`.block-lines .line[data-line="${row}"] [data-testid="line-edit"]`);
  await evaluate(`document.activeElement.select()`);
  await d.type(text);
};
const insert = async (shape) => press(`[data-testid="instructions"] [data-shape=${q(shape)}]`);

const inText = ['var THIRD = 0', 'THIRD = free land', 'THIRD = THIRD / 3', 'build solar panel up to THIRD'].join('\n') + '\n';

try {
  await d.load();
  await d.cheats();
  await d.namedCheckpoint('mid_act2');
  await d.autoStory();
  await d.clearModals();
  await d.speed(0);

  // (a) Text, on tab A with a processor.
  await d.writeProgram(0, inText);
  check('Text: every line reads', (await evaluate(`document.querySelectorAll('[data-testid="text-editor"] [data-line-status="red"]').length`)) === 0);
  await capture(b, resolve(shots, 'text.png'));
  const land = await evaluate(`Number(document.querySelector('[data-res="land"]').innerText.match(/\\d+/)[0])`);
  const before = await owned('solar_panel');
  const { processors } = await view(`v.programs[0]`);
  check('tab A has a processor', processors > 0, `${processors}`);
  const seen = [];
  for (const res of ['credits', 'energy', 'regolith', 'titanium']) await d.grant(res, 5000);
  for (let i = 0; i < 3; i++) {
    await d.jump(1);
    seen.push([await variable('THIRD'), await view(`v.programs[0].outcomes`)]);
  }
  check('Text: the variable is a third of the reading', seen.at(-1)[0] === Math.floor((land * 1e6) / 3) / 1e6, `free land ${land}, ${JSON.stringify(seen)}`);
  check('Text: the build line ran', (await owned('solar_panel')) > before, `${before} -> ${await owned('solar_panel')}, up to ${Math.floor(seen.at(-1)[0])}`);
  await d.saveProgram('Text Third');

  // (b) Blocks alone, on tab B.
  await d.click('[data-testid="mode-blocks"]', 'Blocks');
  await d.programTab(1);
  while ((await rows()).length > 0) {
    const n = (await rows()).length;
    await press(`.block-lines .line .line-buttons button`, -1);
    if ((await rows()).length >= n) break;
  }
  check('Blocks: an empty tab', (await rows()).length === 0, JSON.stringify(await rows()));
  await insert('var <NAME> = <value>');
  await evaluate(`(() => { const i = document.querySelector('.block-lines .variable-line-name'); i.focus(); i.select(); })()`);
  await d.type('SHARE\n');
  await sleep(300);
  await insert('<variable> = <value>');
  const first = await rows();
  check('Blocks: the list added both lines', first.length === 2, JSON.stringify(first));
  await capture(b, resolve(shots, 'blocks-row.png'));
  await editRow(1, 'SHARE = free land');
  await capture(b, resolve(shots, 'blocks-open.png'));
  await d.type('\n');
  await sleep(300);
  await insert('<variable> = <value>');
  await editRow(2, 'SHARE = SHARE / 0\n');
  await sleep(200);
  const why = await evaluate(`document.querySelector('.block-lines [data-inline-why]')?.dataset.inlineWhy ?? null`);
  check('Blocks: a typed / 0 stays in the box, with why', /divided by 0/.test(why ?? ''), why);
  await capture(b, resolve(shots, 'blocks-red.png'));
  await evaluate(`document.querySelector('.block-lines input[data-line-text]').select()`);
  await d.type('SHARE = SHARE / 3\n');
  await sleep(300);
  await insert('<variable> = <value>');
  await editRow(3, 'build solar panel up to SHARE\n');
  await sleep(300);
  await capture(b, resolve(shots, 'blocks-done.png'));
  check('Blocks: its rows', (await rows()).length === 4, JSON.stringify(await rows()));
  // Escape leaves a line as it was.
  await editRow(2, 'idle');
  await d.press('Escape');
  await sleep(200);
  check('Blocks: Escape leaves the line, and the view open', /SHARE = SHARE \/ 3/.test((await rows())[2] ?? ''), JSON.stringify(await rows()));
  await d.openText();
  const made = await area();
  check('Blocks: the same program as Text writes it', made.trim() === inText.replaceAll('THIRD', 'SHARE').trim(), JSON.stringify(made));
  await d.saveProgram('Blocks Share');

  // Refused text applies on Enter once it reads; a line put in above takes no open box with it.
  await d.click('[data-testid="mode-blocks"]', 'Blocks');
  await editRow(2, 'SHARE = SHARE / LATER\n');
  await evaluate(`(() => { const i = document.querySelector('.variable-new-name'); i.value = 'LATER'; i.dispatchEvent(new Event('input', { bubbles: true })); })()`);
  await sleep(100);
  await evaluate(`[...document.querySelectorAll('button')].find((x) => x.innerText.trim() === 'Add').click()`);
  await sleep(300);
  const shifted = await rows();
  check('Blocks: no box is open on the line that took the row', !(await evaluate(`!!document.querySelector('.block-lines input[data-line-text]')`)) && shifted.length === 5, JSON.stringify(shifted));
  await editRow(3, 'SHARE = SHARE / LATER\n');
  await sleep(300);
  check('Blocks: it reads now', /SHARE = SHARE \/ LATER/.test((await rows())[3]));
  await editRow(3, 'SHARE = SHARE / 3\n');
  await sleep(200);
  await press('.block-lines .line[data-line="1"] .line-buttons button', -1);
  await d.openText();
  check('Blocks: back as it was', (await area()).trim() === made.trim(), JSON.stringify(await area()));

  // (c) A reload, then each loaded back from the Library.
  await sleep(1500);
  await d.load();
  await d.openText();
  await d.programTab(0);
  check('reload: the Text program', (await area()).trim() === inText.trim(), JSON.stringify(await area()));
  await d.programTab(1);
  check('reload: the Blocks program', (await area()).trim() === made.trim(), JSON.stringify(await area()));
  check('reload: the Library holds both', await view(`['Text Third', 'Blocks Share'].every((n) => v.library.some((l) => l.name === n))`));

  // (d) A division by a variable at 0.
  await d.speed(0);
  await d.writeProgram(0, 'var TOTAL = 6\nvar STEP = 0\nTOTAL = TOTAL / STEP\nTOTAL = TOTAL / 0\n');
  const red = await evaluate(`[...document.querySelectorAll('[data-testid="text-editor"] [data-line-status="red"]')].map((e) => e.innerText)`);
  check('Text: a typed / 0 is red', red.length > 0 && red.every((t) => !/STEP/.test(t)), JSON.stringify(red));
  await d.jump(1);
  const said = await view(`JSON.stringify(v.programs[0].says[2])`);
  check('a division by 0 fails, saying why', (await view(`v.programs[0].outcomes[2]`)) === 'failed' && /divide_zero/.test(said), said);
  check('... and leaves the variable', (await variable('TOTAL')) === 6);
  const notes = await evaluate(`document.querySelector('[data-testid="text-editor"]').innerText`);
  check('Text shows the reason', /STEP is 0, and nothing can be divided by 0/.test(notes));
  await capture(b, resolve(shots, 'zero-text.png'));
  await d.click('[data-testid="mode-blocks"]', 'Blocks');
  await sleep(300);
  check('Blocks shows it too', /STEP is 0/.test(await evaluate(`document.querySelector('.block-lines').outerHTML`)));
  await capture(b, resolve(shots, 'zero-blocks.png'));
  check('no page errors', b.errors.length === 0, b.errors.join(' | '));
} catch (e) {
  failed++;
  console.log('FAIL', e.stack);
  await capture(b, resolve(shots, 'error.png')).catch(() => {});
} finally {
  await b.close();
}
console.log(failed ? `${failed} failed` : 'all ok');
process.exit(failed ? 1 : 0);
