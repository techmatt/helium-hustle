// 615's browser check, against a `vite preview` of this tree's build (from the repo root):
//
//   HH_URL=http://localhost:PORT/ node experiments/results/615_click_to_fix_red_lines/check.mjs
//
// In Text, a red line's note shows its one fix; a real click types it, one real Ctrl+Z takes it back; the 0 of a
// start value nothing gives is selected; the hovers; what a long draft with many red lines costs.
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const out = resolve(root, 'out/615_click_to_fix_red_lines');
mkdirSync(out, { recursive: true });
let failed = false;
const check = (name, ok, note = '') => {
  if (!ok) failed = true;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note ? `: ${note}` : ''}`);
};
const b = await launch({ width: 1600, height: 1000, emulate: true, profileRoot: resolve(out, 'profile') });
const { evaluate } = b;
const d = driver(b, { url: pageUrl('check615') });

await d.load();
await d.namedCheckpoint('mid_act2');
await d.clearModals();
await d.speed(0);

const AREA = `document.querySelector('[data-testid="text-editor-area"]')`;
const text = () => evaluate(`${AREA}.value`);
const notes = () => evaluate(`[...document.querySelectorAll('.te-notes .te-row')].map((n) => ({ text: n.textContent.trim(), fix: n.matches('[data-testid="line-fix"]'), red: n.classList.contains('te-note-red'), tip: n.dataset.tip ?? '' }))`);
const place = (k) => evaluate(`(() => { const r = document.querySelectorAll('.te-notes .te-row')[${k}].getBoundingClientRect(); return [r.x + 20, r.y + r.height / 2]; })()`);
const clickNote = async (k) => {
  const [x, y] = await place(k);
  await d.clickAt(x, y);
  await sleep(700);
};
const undo = async () => {
  await d.press('z', { modifiers: 2, commands: ['undo'] });
  await sleep(700);
};
const lines = () => evaluate(`window.hhDebug.view().programs[0].lines?.length ?? null`);

// Matt's program.
const his = 'if timeline = 1:\n  idle\nelse if timeline = 2:\n  ACTIVE_IDEOLOGY=rationalist';
await d.writeProgram(0, his);
let n = await notes();
check('the line shows its fix', n[3].fix && n[3].red && n[3].text === 'add var ACTIVE_IDEOLOGY = rationalist', JSON.stringify(n[3]));
check('its hover is the box, the reason last', /^Add a variable\nClick to add this line at the top of the program: var ACTIVE_IDEOLOGY = rationalist\nvar: .*\ntimeline var: .*\nforever var: .*\n.+/.test(n[3].tip), `\n${n[3].tip}`);
const [x, y] = await place(3);
await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x, y });
await sleep(700);
await capture(b, resolve(out, 'var_hover.png'));
await clickNote(3);
check('one click adds the var line at the top', (await text()) === `var ACTIVE_IDEOLOGY = rationalist\n${his}`, JSON.stringify(await text()));
n = await notes();
check('no line is red then', n.every((r) => !r.red), JSON.stringify(n.map((r) => r.text)));
console.log(`     lines in the game: ${await lines()}`);
await undo();
check('one Ctrl+Z puts it back', (await text()) === his, JSON.stringify(await text()));
// 527: a value lasts the run, so the line still reads once its var line is gone.
check('the game holds the variable to the run\'s end', (await notes()).every((r) => !r.red));

// A misspelling.
await d.writeProgram(0, 'idle\nsell cluod compute\nidle');
n = await notes();
check('a misspelling shows the line put right', n[1].fix && n[1].text === 'sell cloud compute', JSON.stringify(n[1]));
check('its hover: one line, with the reason', n[1].tip.startsWith('Click to change this line to "sell cloud compute".') && n[1].tip.length > 55 && !n[1].tip.includes('\n'), n[1].tip);
await capture(b, resolve(out, 'line_fix.png'));
await clickNote(1);
check('a click puts it right', (await text()) === 'idle\nsell cloud compute\nidle' && (await notes()).every((r) => !r.red));
await undo();
check('one Ctrl+Z puts the slip back', (await text()) === 'idle\nsell cluod compute\nidle', JSON.stringify(await text()));

// A block line, its colon with it: still one step.
await d.writeProgram(0, 'fi credits < 5\n  idle');
await clickNote(0);
check('a block line comes with its colon', (await text()) === 'if credits < 5:\n  idle', JSON.stringify(await text()));
await undo();
check('and one Ctrl+Z takes back both', (await text()) === 'fi credits < 5\n  idle', JSON.stringify(await text()));

// A start value nothing gives: the 0 is selected, and typing goes over it.
await d.writeProgram(0, 'if credits < RESERVE_A:\n  idle');
await clickNote(0);
const picked = await evaluate(`(() => { const a = ${AREA}; return a.value.slice(a.selectionStart, a.selectionEnd); })()`);
check('the 0 is selected', picked === '0' && (await text()).startsWith('var RESERVE_A = 0\n'), picked);
await d.type('300');
check('typing goes over it', (await text()) === 'var RESERVE_A = 300\nif credits < RESERVE_A:\n  idle', JSON.stringify(await text()));

// Nothing to offer: the reason stays.
await d.writeProgram(0, 'if processors < 2:\n  idle\npromote GOOD_A');
n = await notes();
check('bare processors names both, no fix', !n[0].fix && /total processors.*free processors/.test(n[0].text + n[0].tip), n[0].text);
check('a name nothing gives has none', !n[2].fix && n[2].red, n[2].text);
await d.writeProgram(0, 'if total processors < 200:\n  idle\nif free processors < 200:\n  idle');
check('total processors reads', (await notes()).every((r) => !r.red));

// The longest work this gives the page: 200 lines, 60 of them red, each a slip or a missing variable (the `if`s:
// one a line, since each needs its own). Then what a keystroke costs with them and without.
const many = Array.from({ length: 200 }, (_, k) => (k % 10 === 0 ? 'sell cluod compute' : k % 10 === 5 ? `if credits < R_${k}:` : k % 10 === 6 ? '  idle' : k % 10 === 8 ? 'biuld solar panel' : 'idle')).join('\n');
const clean = many.replaceAll('cluod', 'cloud').replaceAll('biuld', 'build').replace(/R_\d+/g, '5');
const typing = async (body) => {
  await d.writeProgram(0, `${body}\n# a`);
  await sleep(1000);
  const n = await notes();
  await evaluate(`(() => { window.long = []; window.watch?.disconnect(); window.watch = new PerformanceObserver((l) => l.getEntries().forEach((e) => window.long.push(e.duration))); window.watch.observe({ entryTypes: ['longtask'] }); })()`);
  const each = [];
  for (let i = 0; i < 5; i++) {
    await d.type('b');
    await sleep(700);
    each.push(Math.round(await evaluate('window.long.splice(0).reduce((a, b) => a + b, 0)')));
  }
  return { fixes: n.filter((r) => r.fix).length, red: n.filter((r) => r.red).length, each };
};
const reds = await typing(many);
const none = await typing(clean);
check('each red line of a long draft that one click fixes says so', reds.fixes === 60, `${reds.fixes} of ${reds.red} red`);
console.log(`     work over 50 ms a keystroke, ms: ${reds.red} red lines ${reds.each.join(', ')}; none ${none.each.join(', ')}`);
check('no page errors', b.errors.length === 0, b.errors.join('; '));
await b.close();
console.log(failed ? 'FAILED' : 'PASSED');
process.exit(failed ? 1 : 0);
