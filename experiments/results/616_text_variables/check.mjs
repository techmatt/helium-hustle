// 616's browser check, against a `vite preview` of this tree's build (from the repo root, ~20 s):
//
//   HH_URL=http://localhost:PORT/ node experiments/results/616_text_variables/check.mjs
//
// Text: Matt's program reads with no red or amber note and loads its tab; the typo warning, its one-letter fix by a
// real click; the texts' color, a completion, a hover. Blocks: a condition's text box and variable pick, a `var`
// line's text box. The Variables panel: a text added, edited, one refused. Shots: out/616_text_variables/shots.
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, q, sleep } from '../../../web/scripts/cdp.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const out = resolve(root, 'out/616_text_variables');
const shots = resolve(out, 'shots');
mkdirSync(shots, { recursive: true });
let failed = 0;
const check = (name, ok, note = '') => {
  if (!ok) failed++;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note !== '' ? `: ${note}` : ''}`);
};
const b = await launch({ width: 1280, height: 900, emulate: true, profileRoot: resolve(out, 'profile') });
const { evaluate } = b;
const d = driver(b, { url: pageUrl('check616') });
const view = (js) => evaluate(`((v) => (${js}))(window.hhDebug.view())`);
const AREA = `document.querySelector('[data-testid="text-editor-area"]')`;
const text = () => evaluate(`${AREA}.value`);
const notes = () => evaluate(`[...document.querySelectorAll('.te-notes .te-row')].map((n) => ({ text: n.textContent.trim(), fix: n.matches('[data-testid="line-fix"]'), warns: n.classList.contains('te-note-warns'), bad: /te-note-(red|amber|warns)/.test(n.className), tip: n.dataset.tip ?? '' }))`);
const middle = (sel, nth = 0) => evaluate(`(() => { const e = [...document.querySelectorAll(${q(sel)})].at(${nth}); if (!e) return null; e.scrollIntoView({ block: 'center' }); const r = e.getBoundingClientRect(); return [r.x + Math.min(20, r.width / 2), r.y + r.height / 2]; })()`);
const press = async (sel, nth = 0) => {
  const at = await middle(sel, nth);
  if (!at) throw new Error(`nothing at ${sel} (${nth})`);
  await d.clickAt(...at);
  await sleep(400);
};
/** `text` typed over a field, then Enter. */
const fill = async (sel, value) => {
  await press(sel);
  await evaluate(`document.activeElement.select()`);
  await d.type(`${value}\n`);
  await sleep(500);
};
const pick = async (sel, value) => {
  await evaluate(`(() => { const e = document.querySelector(${q(sel)}); e.value = ${q(value)}; e.dispatchEvent(new Event('change', { bubbles: true })); })()`);
  await sleep(500);
};
const variable = (name) => view(`v.variables.find((x) => x.name === ${q(name)})?.current?.text`);
const line = (k) => view(`v.programs[0].entries[${k}]`);
const notice = () => evaluate(`document.querySelector('#notice')?.textContent ?? ''`);

try {
  await d.load();
  await d.cheats();
  await d.namedCheckpoint('mid_act2');
  await d.clearModals();
  await d.speed(0);
  await d.completeResearch();

  // The two saved programs, then Matt's.
  await d.writeProgram(0, 'var ACTIVE_IDEOLOGY = humanist\nidle\nidle');
  await d.saveProgram('PhaseB');
  await d.writeProgram(0, 'idle\nidle\nidle');
  await d.saveProgram('PhaseC');
  const his = 'var ACTIVE_GOAL = "max ideology"\nvar NEXT = "PhaseB"\n\nif ACTIVE_GOAL = "max ideology":\n  fund ACTIVE_IDEOLOGY\nif run day > 200:\n  NEXT = "PhaseC"\nload NEXT into B';
  await d.writeProgram(0, his);
  let n = await notes();
  check("Matt's program has no red or amber note", n.length === 8 && n.every((r) => !r.bad), JSON.stringify(n.filter((r) => r.bad)));
  const colored = await evaluate(`[...document.querySelectorAll('.syn-text')].map((e) => e.textContent)`);
  check('its texts are colored', ['"max ideology"', '"PhaseB"', '"PhaseC"'].every((t) => colored.includes(t)), JSON.stringify(colored.slice(0, 8)));
  await capture(b, resolve(shots, 'text.png'));

  // The warning and its fix.
  await d.writeProgram(0, 'var ACTIVE_GOAL = "max ideology"\nif ACTIVE_GOAL = "max ideolgy":\n  idle');
  n = await notes();
  check('a typo shows the line put right, in amber', n[1].warns && n[1].fix && n[1].text === '⚠ if ACTIVE_GOAL = "max ideology":', JSON.stringify(n[1]));
  check('its hover says why', n[1].tip.includes('Nothing sets ACTIVE_GOAL to "max ideolgy".'), n[1].tip);
  await capture(b, resolve(shots, 'typo.png'));
  await press('.te-notes .te-row', 1);
  await sleep(500);
  check('a click puts it right', (await text()).includes('if ACTIVE_GOAL = "max ideology":') && (await notes()).every((r) => !r.bad), await text());
  await d.writeProgram(0, 'var ACTIVE_GOAL = "max ideology"\nif ACTIVE_GOAL = "build ships":\n  idle');
  n = await notes();
  check('one with no close text says the warning', !n[1].fix && n[1].warns && n[1].text === '⚠ Nothing sets ACTIVE_GOAL to "build ships".', JSON.stringify(n[1]));

  // Blocks, on that program: the warning, then the condition by its text box and its variable pick.
  await d.click('[data-testid="mode-blocks"]', 'Blocks');
  await sleep(400);
  const slot = await evaluate(`document.querySelector('.block-lines [data-line-warning]')?.textContent`);
  const room = await evaluate(`(() => { const e = document.querySelector('.block-lines .line-status.warns'); return e.scrollWidth <= e.clientWidth; })()`);
  check('Blocks warns in the slot, uncut at 1280', slot === '⚠ never true' && room, String(slot));
  await capture(b, resolve(shots, 'blocks.png'));
  await fill('.block-lines .clause-text', 'Max Ideology');
  check('the text box sets the condition', (await line(1)).when.first.text === 'Max Ideology', JSON.stringify(await line(1)));
  check('and the warning goes', (await evaluate(`document.querySelector('.block-lines [data-line-warning]') === null`)) === true);
  await fill('.block-lines .variable-start', 'Build, then Fight');
  check("the var line's box sets the start", (await line(0)).value.text === 'Build, then Fight' && (await variable('ACTIVE_GOAL')) === 'Build, then Fight', JSON.stringify(await line(0)));

  // The panel: Text is the last type; a new one starts empty.
  const row = '[data-variable="NEXT_STEP"]';
  await fill('.variable-new-name', '');
  await pick('.variable-new-type', 'text');
  const box = await evaluate(`document.querySelector('.variable-new-value').value`);
  check('a new text starts empty', box === '', box);
  await d.setValue('.variable-new-name', 'NEXT_STEP');
  await press('[data-testid="variable-add"]');
  check('Add writes it', (await variable('NEXT_STEP')) === '', JSON.stringify(await view('v.programs[0].entries.slice(0, 2)')));
  await fill(`${row} .variable-start`, 'PhaseC');
  check('its start is a text box', (await variable('NEXT_STEP')) === 'PhaseC');
  check('Now shows it in quotes', (await evaluate(`document.querySelector(${q(`${row} .variable-current`)}).textContent`)) === '"PhaseC"');
  await fill(`${row} .variable-start`, 'a "b"');
  check('a quote is refused, and says so', (await variable('NEXT_STEP')) === 'PhaseC' && /double quote/.test(await notice()), await notice());
  // Another text variable on the right.
  await pick('.block-lines [data-testid="clause-text-of"]', 'NEXT_STEP');
  const at = await view(`v.programs[0].entries.findIndex((e) => e.op === 'if')`);
  check('the condition takes another variable', (await line(at)).when.first.var === 'NEXT_STEP', JSON.stringify(await line(at)));
  check('and has no text box then', (await evaluate(`document.querySelector('.block-lines .clause-text') === null`)) === true);
  await capture(b, resolve(shots, 'panel.png'));
  await pick('.variable-type', 'text');
  check('no page errors', b.errors.length === 0, b.errors.join('; '));

  // The day it runs: tab B holds PhaseB.
  await d.click('[data-testid="mode-text"]', 'Text');
  await d.writeProgram(0, 'var NEXT = "PhaseB"\nload NEXT into B\nidle');
  await d.jump(2);
  check('load NEXT into B loads it', (await view('v.programs[1].entries.length')) === 3, JSON.stringify(await view('v.programs[0].outcomes')));
  check('no page errors at the end', b.errors.length === 0, b.errors.join('; '));
} catch (e) {
  failed++;
  console.log(`FAIL ${e.stack}`);
  await capture(b, resolve(shots, 'failed.png'));
}
await b.close();
console.log(failed ? 'FAILED' : 'PASSED');
process.exit(failed ? 1 : 0);
