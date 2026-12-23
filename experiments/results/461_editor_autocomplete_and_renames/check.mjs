// 461's checks in the page: Text mode's gray completion typed key by key, programs holding the
// names from before 461, and the four fixes. Against a `vite preview` (HH_URL), repo root:
//   HH_URL=http://localhost:<port>/ HH_ONLY=NTOF node experiments/results/461_editor_autocomplete_and_renames/check.mjs
// HH_WIDTH (default 1280). Output goes to out/461_editor_autocomplete_and_renames/check/<steps>-<width>/.
// Exit 1 on a FAIL. Steps (one browser per run: split them over runs to go side by side):
//  T  typing: the gray text, Tab, Esc, Shift+Tab, undo, what is never applied or copied, the
//     time a keystroke's completion takes
//  N  a new game (first in its run: the other steps leave a save): nothing named that the Blocks pickers don't show
//  O  each old name pasted, and a saved program with old inline lines: they load, run and read new
//  F  the four fixes: a number half typed while paused, a Theorem taken back, a failing line's
//     slot, the Earth Tech names
import { mkdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { launch, driver, capture, sleep, q } from '../../../web/scripts/cdp.mjs';

const WIDTH = Number(process.env.HH_WIDTH ?? 1280);
const ONLY = process.env.HH_ONLY ?? 'NTOF';
const here = resolve(`out/461_editor_autocomplete_and_renames/check/${ONLY}-${WIDTH}`);
mkdirSync(here, { recursive: true });
const url = process.env.HH_URL;
if (!url) throw new Error('HH_URL: a vite preview of a static build');
const b = await launch({ width: WIDTH, height: WIDTH >= 1920 ? 1080 : 800, emulate: true, profileRoot: resolve(here, 'profile'), log: true });
const { evaluate, send } = b;
const d = driver(b, { url: `${url}?dev`, settle: 500, readyMs: 60000 });

let failed = 0;
const str = (x) => (typeof x === 'string' ? x : JSON.stringify(x));
const check = (step, name, ok, detail = '') => {
  if (!ok) failed++;
  console.log(ok ? 'PASS' : 'FAIL', `${step}:`, name, ok ? (str(detail) ?? '').slice(0, 300) : str(detail));
};
const is = (step, name, got, want) => check(step, name, JSON.stringify(got) === JSON.stringify(want), JSON.stringify(got) === JSON.stringify(want) ? got : { got, want });
const shot = (name) => capture(b, resolve(here, `${name}.png`)).catch((e) => console.log('shot failed', name, String(e)));

const AREA = '[data-testid="text-editor-area"]';
const view = (expr) => evaluate(`(() => { const v = window.hhDebug.view(); return ${expr}; })()`);
const VK = { Tab: 9, Escape: 27, Enter: 13, Backspace: 8, ArrowLeft: 37, ArrowRight: 39, End: 35 };
const press = async (key, { modifiers = 0, commands, text } = {}) => {
  const p = { key, code: key.length === 1 ? `Key${key.toUpperCase()}` : key, windowsVirtualKeyCode: VK[key] ?? key.toUpperCase().charCodeAt(0), modifiers };
  await send('Input.dispatchKeyEvent', { type: text ? 'keyDown' : 'rawKeyDown', ...p, ...(text ? { text } : {}), ...(commands ? { commands } : {}) });
  await send('Input.dispatchKeyEvent', { type: 'keyUp', ...p });
};
const type = async (s) => {
  for (const c of s) {
    if (c === '\n') await press('Enter', { text: '\r' });
    else {
      await send('Input.dispatchKeyEvent', { type: 'keyDown', text: c, key: c });
      await send('Input.dispatchKeyEvent', { type: 'keyUp', key: c });
    }
  }
  await sleep(60);
};
const undo = () => press('z', { modifiers: 2, commands: ['undo'] }).then(() => sleep(60));
const value = () => evaluate(`document.querySelector(${q(AREA)}).value`);
const ghost = () => evaluate(`document.querySelector('[data-testid="text-editor-ghost"]')?.textContent.replace(/\\n\\s*/g, '') ?? null`);
const program = (i = 0) => view(`v.programs[${i}].entries`);
const mode = async (m) => {
  await d.panel('programs');
  await d.click(`[data-testid="mode-${m}"]`);
  await sleep(300);
};
const tab = async (i) => {
  await evaluate(`document.querySelector('[data-testid="text-editor-tab-${i}"], [data-testid="blocks-tab-${i}"]').click()`);
  await sleep(200);
};
/** The text area emptied and focused, its text `s` put in whole. */
const put = async (s = '') => {
  await evaluate(`(() => { const a = document.querySelector(${q(AREA)}); a.focus(); a.select(); document.execCommand(${s ? `'insertText', false, ${q(s)}` : `'delete'`}); })()`);
  await sleep(60);
};
const applied = async () => {
  await sleep(700);
  if (await evaluate(`(() => { const x = document.querySelector('[data-testid="text-editor-apply"]'); return !!x && !x.disabled; })()`)) await d.click('[data-testid="text-editor-apply"]');
  await sleep(300);
};
const saveAs = async (name) => {
  if ((await evaluate(`document.querySelector('[data-testid="library"]')?.dataset.open`)) !== 'true') await d.click('[data-testid="library-fold"]');
  await d.setValue('#loadout-name', name);
  await sleep(150);
  await d.click('[data-testid="loadout-save-new"]');
  await sleep(300);
};
const closeTakeover = async (id) => {
  if (await d.exists(`[data-takeover="${id}"]`)) await d.click(`.nav-tile[data-nav="${id}"]`);
  await sleep(300);
};
const fresh = async () => {
  await d.load();
  await d.autoStory();
  await d.clearModals();
  await d.setCheats(true);
  await d.namedCheckpoint('act2_timeline4');
  await d.clearModals();
  await d.speed(0);
  await d.clearModals();
  await d.cheat({ kind: 'programming_unlocks' });
  await d.autoStory();
};
const steps = {};

steps.T = async () => {
  await fresh();
  await mode('text');
  await put();
  await type('build so');
  is('T', 'gray text after `build so`', await ghost(), 'lar panel');
  is('T', 'it is not in the text', await value(), 'build so');
  await shot('T-ghost');
  await press('Tab');
  await type(' ');
  is('T', 'a space brings `up to `', await ghost(), 'up to ');
  await press('Tab');
  await type('6');
  is('T', 'the line asked for', await value(), 'build solar panel up to 6');
  is('T', 'no gray text after a number', await ghost(), null);
  await press('Tab');
  is('T', 'Tab with none indents as before', await value(), 'build solar panel up to 6  ');

  for (const [typed, gray, taken] of [
    ['rese', 'arch', 'research'],
    ['4x sell cl', 'oud compute', '4x sell cloud compute'],
    ['un', 'til done:', 'until done:'],
    ['fund hu', 'manists', 'fund humanists'],
    ['fund humanists ', 'up to rank ', 'fund humanists up to rank '],
    ['if free p', 'rocessors', 'if free processors'],
    ['BUILD SO', 'lar panel', 'BUILD SOlar panel'],
    ['idle\nresearch basic\nbuild da', null, null],
    ['idle\nbuild da', 'ta center', 'idle\nbuild data center'],
  ]) {
    await put();
    await type(typed);
    if (gray === null) continue;
    is('T', `gray after ${q(typed)}`, await ghost(), gray);
    await press('Tab');
    await sleep(60);
    is('T', `Tab after ${q(typed)}`, await value(), taken);
    await undo();
    is('T', `Ctrl+Z takes back the completion alone after ${q(typed)}`, await value(), typed);
  }
  for (const typed of ['r', 'build ', '4x', 'if credits ', 'if credits > ', '# rese', 'build zz']) {
    await put();
    await type(typed);
    is('T', `nothing after ${q(typed)}`, await ghost(), null);
  }
  await put();
  await type('4x');
  await press('Tab');
  is('T', 'and Tab indents there', await value(), '4x  ');
  // Shift+Tab, Esc.
  await put();
  await type('  bui');
  const at = await ghost();
  await press('Tab', { modifiers: 8 });
  await sleep(60);
  is('T', 'Shift+Tab unindents, gray text or not', [at, await value()], [null, 'bui']);
  is('T', 'the line reads now', await ghost(), 'ld');
  await press('Escape');
  await sleep(100);
  is('T', 'Esc hides it, the view stays open', [await ghost(), await d.exists(AREA)], [null, true]);
  await press('Tab');
  await sleep(60);
  is('T', 'Tab after Esc indents', await value(), 'bui  ');
  await put();
  await type('bui');
  await press('Escape');
  await type('l');
  is('T', 'the next key brings it back', await ghost(), 'd');
  // The caret inside the line, or a selection: none.
  await press('ArrowLeft', { commands: ['moveLeft'] });
  await sleep(80);
  is('T', 'the caret inside the line: none', await ghost(), null);
  await evaluate(`document.querySelector(${q(AREA)}).setSelectionRange(1, 4)`);
  await sleep(80);
  is('T', 'a selection: none', await ghost(), null);
  // Not applied, not saved: only what is typed.
  await put('idle');
  await applied();
  await put('idle\nbui');
  await evaluate(`(() => { const a = document.querySelector(${q(AREA)}); a.setSelectionRange(8, 8); })()`);
  await sleep(900);
  is('T', 'gray text showing, paused', await ghost(), 'ld');
  const after = await program();
  check('T', 'auto-apply takes none of it', !JSON.stringify(after).includes('"build"'), after);
  // Variables, a saved program.
  await put('RESERVE = 300\n\nif credits < re');
  await evaluate(`(() => { const a = document.querySelector(${q(AREA)}); a.setSelectionRange(a.value.length, a.value.length); })()`);
  await sleep(100);
  is('T', "a header's variable, typed small", await ghost(), 'SERVE');
  await press('Tab');
  await sleep(60);
  is('T', 'taken in capitals', await value(), 'RESERVE = 300\n\nif credits < RESERVE');
  await undo();
  is('T', 'and undone in one step', await value(), 'RESERVE = 300\n\nif credits < re');
  await put('idle');
  await applied();
  await saveAs('opening');
  await tab(1);
  await put();
  await type('load "op');
  is('T', 'a saved program, quote and ` into `', await ghost(), 'ening" into ');
  await shot('T-load');
  // What a keystroke costs: the input event to its return, a long program (production build).
  await put(Array.from({ length: 40 }, () => 'if credits > 5\n  2x sell cloud compute').join('\n'));
  await put(`${await value()}\nbuild s`);
  const ms = await evaluate(`(async () => { const a = document.querySelector(${q(AREA)}); a.setSelectionRange(a.value.length, a.value.length); const t = []; for (const c of 'olar pane') { const x = performance.now(); document.execCommand('insertText', false, c); await new Promise((r) => requestAnimationFrame(() => setTimeout(r))); t.push(performance.now() - x); } return t.map(Math.round); })()`);
  check('T', 'a keystroke, ms to the next frame, 80 lines', Math.max(...ms) < 120, ms);
  is('T', 'its completion', await ghost(), 'l');
  // The Menu's shortcut list.
  await put('idle');
  await applied();
  await closeTakeover('programs');
  await d.menuTab('about');
  await sleep(300);
  const keys = await evaluate(`document.body.innerText.match(/[^\\n]*gray word[^\\n]*/)?.[0] ?? null`);
  check('T', "the Menu's shortcut list has it", !!keys, keys);
  await shot('T-menu');
};

steps.N = async () => {
  await d.load();
  await d.autoStory();
  await d.clearModals();
  await d.speed(0);
  await d.clearModals();
  await mode('text');
  const shown = await view(`({ verbs: v.verbs.map((x) => [x.verb, (x.targets ?? []).map((t) => t.label.toLowerCase())]), commands: v.commands.filter((c) => c.visible).map((c) => c.name.toLowerCase()) })`);
  const words = [...shown.verbs.flatMap(([, t]) => t), ...(await view('v.buildings.map((x) => x.name.toLowerCase())'))];
  let seen = 0;
  const bad = [];
  for (const verb of ['build', 'research', 'fund', 'run', 'set pads', 'focus', 'pick', 'launch pads', 'if', 'while', 'buy', 'sell', 'load pads']) {
    for (const c of 'abcdefghijklmnopqrstuvwxyz') {
      await evaluate(`(() => { const a = document.querySelector(${q(AREA)}); a.focus(); a.select(); document.execCommand('insertText', false, ${q(`${verb} ${c}`)}); })()`);
      await sleep(15);
      const g = await ghost();
      if (g === null) continue;
      seen++;
      const name = `${c}${g}`.toLowerCase().trim();
      if (!words.includes(name) && !shown.commands.includes(`${verb} ${name}`) && !(verb === 'if' || verb === 'while') && !`buy land`.includes(`${verb} ${name}`)) bad.push(`${verb} ${name}`);
    }
  }
  check('N', `${seen} completions offered, each in the pickers`, seen > 0 && bad.length === 0, bad.length ? bad : words);
  await put();
  await type('build cry');
  is('N', 'the Cryo Data Center is not named', await ghost(), null);
};

const OLD = [
  ['build regolith excavator up to 2', 'build excavator up to 2'],
  ['research abstract theorems: class d', 'research class d theorems'],
  ['research abstract theorems: class c', 'research class c theorems'],
  ['research abstract theorems: class b', 'research class b theorems'],
  ['research abstract theorems: class a', 'research class a theorems'],
  ['research abstract theorems: class s', 'research class s theorems'],
  ['fund lunar laser uplink max', 'fund laser uplink max'],
  ['fund lunar land grant max', 'fund mining charter max'],
  ['fund lunar power exchange max', 'fund power export treaty max'],
  ['fund the fusion accord max', 'fund fusion accord max'],
  ['pick superconductive data center', 'pick cryo data center'],
];
steps.O = async () => {
  await fresh();
  await mode('text');
  await tab(0);
  await put(OLD.map(([o]) => o).join('\n'));
  await applied();
  await tab(1);
  await tab(0);
  is('O', 'pasted with old names, it reads back with the new', (await value()).trim(), OLD.map(([, n]) => n).join('\n'));
  // Saved inline lines are stored as text: a library kept from before 461.
  const inline = [{ name: 'Old names', entries: [{ op: 'act', verb: 'load_inline', target: 'build regolith excavator; fund the fusion accord max', tab: 1 }, ...(await program())] }];
  await evaluate(`localStorage.setItem('hh.library', ${q(JSON.stringify(inline))}); (() => { const p = Storage.prototype.setItem; Storage.prototype.setItem = function (k, v) { if (k !== 'hh.library') p.call(this, k, v); }; })()`);
  await d.load();
  await d.autoStory();
  await d.clearModals();
  await d.speed(0);
  await d.clearModals();
  is('O', 'the saved program is in the library', await view('v.library.map((l) => l.name)'), ['Old names']);
  await mode('text');
  await tab(0);
  await put('load "Old names" into this');
  await applied();
  // An unsaved program never loads over itself.
  await saveAs('Loader');
  await evaluate(`(() => { for (let k = 0; k < 12; k++) { const x = document.querySelector('[data-testid="programs-proc-plus"]'); if (x && !x.disabled) x.click(); } })()`);
  await sleep(200);
  await d.jump(3);
  await d.clearModals();
  await mode('text');
  await tab(0);
  const now = await value();
  check('O', 'loaded and run, it shows the new names', now.includes('build excavator; fund fusion accord max') && !/regolith excavator|abstract|lunar|the fusion|supercond/i.test(now), now);
  const b1 = await view('v.programs[1].entries');
  check('O', 'its inline load ran', JSON.stringify(b1).includes('regolith_excavator') || JSON.stringify(b1).includes('excavator'), b1);
  await shot('O-text');
};

steps.F = async () => {
  await fresh();
  // A number half typed, paused.
  await mode('text');
  await tab(0);
  await put('idle');
  await applied();
  await put(' idle');
  await evaluate(`document.querySelector(${q(AREA)}).setSelectionRange(0, 0)`);
  await type('1x');
  is('F', 'the line reads', await value(), '1x idle');
  await sleep(1500);
  is('F', '"1x" is not applied', (await program())[0]?.count ?? 1, 1);
  await press('ArrowLeft', { commands: ['moveLeft'] });
  await type('2');
  await sleep(1500);
  is('F', '"12x" waits too while the caret is at it', [await value(), (await program())[0]?.count ?? 1], ['12x idle', 1]);
  await press('End', { commands: ['moveToEndOfLine'] });
  await sleep(1200);
  is('F', 'applied once the caret leaves it', (await program())[0].count, 12);
  await put('idle\nbuild solar panel up to 6');
  await evaluate(`(() => { const a = document.querySelector(${q(AREA)}); a.setSelectionRange(a.value.length, a.value.length); })()`);
  await sleep(1500);
  is('F', '`up to 6` waits at the caret', (await program()).length, 1);
  await evaluate(`document.querySelector(${q(AREA)}).blur()`);
  await sleep(1200);
  is('F', 'and is applied when the field is left', (await program()).length, 2);
  // A failing Build line in the right column.
  await put(`build data center up to 6\nresearch ${await view(`v.research.find((x) => x.visible && !x.done && !x.affordable).name.toLowerCase()`)}\nidle`);
  await applied();
  await evaluate(`(() => { for (let k = 0; k < 6; k++) document.querySelector('[data-testid="programs-proc-plus"]')?.click(); })()`);
  await closeTakeover('programs');
  const heights = () => evaluate(`[...document.querySelectorAll('.lines:not(.block-lines) .line')].map((l) => l.getBoundingClientRect().height)`);
  const h0 = await heights();
  const rows = [];
  for (const k of [0, 1]) {
    for (let n = 0; n < 6 && (await view(`v.programs[0].outcomes[${k}]`)) !== 'failed'; n++) await d.jump(1);
    await d.clearModals();
    await sleep(300);
    rows.push(await evaluate(`(() => { const l = document.querySelectorAll('.lines:not(.block-lines) .line')[${k}]; const s = l.querySelector('.short-note'); if (!s) return { text: l.dataset.tip }; const o = s.closest('.line-status'); return { h: l.getBoundingClientRect().height, short: s.innerText.trim(), icon: !!s.querySelector('svg, img, [data-res], [class*=ico]'), cut: o.scrollWidth > o.clientWidth + 1 || s.scrollWidth > s.clientWidth + 1 }; })()`));
    await shot(`F-line-${k}`);
  }
  check('F', `a failing Build and a failing Research line: the icon and the amount, ${WIDTH < 1600 ? 'no ' : ''}"needs", ${WIDTH < 1600 ? 'uncut' : 'as before'}`, rows.every((x) => x.short && (WIDTH < 1600 ? !/needs/.test(x.short) && !x.cut : /needs/.test(x.short)) && x.icon), rows);
  is('F', 'each row as high as before it failed', rows.map((x) => x.h), h0.slice(0, 2));
  // A Theorem learned while paused, taken back by a right-click.
  await d.grant('insight', 3000000);
  await d.panel('cortex');
  await sleep(400);
  await d.click('#cortex-respec');
  await sleep(300);
  await closeTakeover('cortex');
  await d.panel('retirement');
  await d.click('[data-testid="retire"]');
  await sleep(200);
  await d.click('[data-testid="retire-confirm"]');
  await sleep(700);
  await d.clearModals();
  await d.speed(0);
  await d.clearModals();
  await d.panel('cortex');
  await sleep(400);
  const mouse = async (id, t, part) => {
    await evaluate(`document.querySelector('[data-node="${id}"] ${part === undefined ? 'g' : `[data-part="${part}"]`}').dispatchEvent(new MouseEvent(${q(t)}, { bubbles: true, button: ${t === 'contextmenu' ? 2 : 0}, cancelable: true }))`);
    await sleep(120);
  };
  for (const [id, p] of [['serenity-dream'], ['serenity-sleep', 1], ['serenity-introspect'], ['serenity-retire'], ['serenity-attention'], ['serenity-humanist'], ['serenity-exchange'], ['serenity-x'], ['logic-root'], ['logic-rational'], ['logic-introspect', 0], ['logic-simulate'], ['logic-exchange'], ['logic-x']]) await mouse(id, 'click', p);
  const T = '[data-theorem="theorem-serenity-logic"]';
  const cx = () => view(`({ learned: v.cortex.theorems.filter((t) => t.learned).map((t) => t.id), free: v.cortex.free, x: v.cortex.nodes.find((n) => n.id === 'logic-x').rank })`);
  const before = await cx();
  await d.click(T);
  await sleep(200);
  const learned = await cx();
  is('F', 'a Theorem learned while paused', learned.learned, ['theorem-serenity-logic']);
  await mouse('logic-x', 'contextmenu');
  is('F', 'its capstone stays while it is learned', (await cx()).x, 1);
  await shot('F-theorem');
  await evaluate(`document.querySelector(${q(T)}).dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, button: 2, cancelable: true }))`);
  await sleep(200);
  is('F', 'a right-click takes it back, its points free again', await cx(), before);
  await d.click(T);
  await sleep(150);
  await d.jump(1);
  await d.clearModals();
  await d.panel('cortex');
  await sleep(300);
  await evaluate(`document.querySelector(${q(T)}).dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, button: 2, cancelable: true }))`);
  await sleep(200);
  is('F', 'once a day has passed it stays', (await cx()).learned, ['theorem-serenity-logic']);
  await closeTakeover('cortex');
  // Every Earth Tech name at this width, all revealed.
  await d.panel('earth_lab');
  await sleep(300);
  await evaluate(`document.querySelector('[data-testid="et-reveal"], #et-reveal')?.click()`);
  await sleep(300);
  const names = await evaluate(`[...document.querySelectorAll('.et-nname')].map((e) => ({ text: e.innerText, cut: e.scrollHeight > e.clientHeight + 2 || [...e.querySelectorAll('.et-word')].some((w) => w.scrollWidth > w.clientWidth) }))`);
  const known = names.filter((x) => x.text !== '??');
  check('F', `${known.length} of ${names.length} Earth Tech names, none cut`, known.length > 0 && !known.some((x) => x.cut), known.some((x) => x.cut) ? known.filter((x) => x.cut) : known.map((x) => x.text));
  await shot('F-earth-tech');
};

try {
  for (const k of ONLY) await steps[k]();
} catch (e) {
  failed++;
  console.log('FAIL', String(e?.stack ?? e));
  await shot('crash');
} finally {
  if (b.errors.length) console.log('page errors', b.errors.slice(0, 10));
  b.close();
}
console.log('DONE', failed, 'failed');
process.exit(failed ? 1 : 0);
