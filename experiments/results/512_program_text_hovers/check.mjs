// 512's browser check: every word of a program in the Text editor that has a hover, by a real
// pointer, against the panels' own numbers; the same rows in Blocks; and that typing, selecting,
// scrolling and a long program are not in its way. Run from the repo root against `vite preview`:
//   HH_URL=http://localhost:<port>/ node experiments/results/512_program_text_hovers/check.mjs
// Its check.json and shots go in out/512_program_text_hovers/.
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { capture, driver, launch, pageUrl, sleep, q } from '../../../web/scripts/cdp.mjs';

const OUT = resolve('out/512_program_text_hovers');
mkdirSync(OUT, { recursive: true });
const url = pageUrl('check');
const b = await launch({ width: 1500, height: 950, profileRoot: resolve(OUT, 'profile') });
const d = driver(b, { url });
const { evaluate, send } = b;
const fails = [];
const log = {};
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) fails.push(what);
};
const AREA = '[data-testid="text-editor-area"]';
const moveTo = (x, y, more = {}) => send('Input.dispatchMouseEvent', { type: 'mouseMoved', x, y, ...more });
/** The help card now, or null when none shows. */
const card = () =>
  evaluate(`(() => { const c = document.getElementById('help-card'); if (!c || getComputedStyle(c).visibility === 'hidden') return null;
    return { title: c.querySelector('.card h3')?.textContent ?? null, note: c.querySelector('.hc-note, .hc-status')?.textContent ?? null, text: c.innerText, h: c.offsetHeight }; })()`);
const away = async () => {
  await moveTo(3, 3);
  await sleep(150);
};
/** The middle of `word`'s place in line `k` of the colored layer. */
const place = (k, word) =>
  evaluate(`(() => {
    const line = document.querySelectorAll('.te-cline')[${k}];
    const at = line.textContent.indexOf(${q(word)});
    if (at < 0) return null;
    const find = (i) => { const w = document.createTreeWalker(line, NodeFilter.SHOW_TEXT); for (let n = w.nextNode(); n; n = w.nextNode()) { if (i <= n.length) return [n, i]; i -= n.length; } };
    const r = document.createRange(); r.setStart(...find(at)); r.setEnd(...find(at + ${word.length}));
    const x = r.getBoundingClientRect(); return { x: x.left + x.width / 2, y: x.top + x.height / 2 };
  })()`);
const hover = async (k, word) => {
  await away();
  const p = await place(k, word);
  if (!p) throw new Error(`no ${word} on line ${k}`);
  await moveTo(p.x, p.y);
  await sleep(330);
  return card();
};
const words = (c) => (c ? c.text.replace(/\s+/g, ' ') : null);
const PROGRAM = [
  'run fabricator all',
  'if industry tech level < 1:',
  '  build solar panel up to 40',
  'if energy < 50% and run day > 3:',
  '  sell cloud compute',
  'if run day % 7 = 3:',
  '  buy land up to 500',
  'if credits > RESERVE:',
  '  set pads titanium up to 2',
  '  load pads helium-3',
  'if fabricator owned < 3 or programming researched:',
  '  fund foundation grant max',
  'focus industry',
  'if RESERVE > 5:',
  '  send science 10%',
  'load {assign processors A 2} into C',
  'run fabricator RESERVE',
  'else_not_a_line',
];

try {
  await d.load();
  await d.autoStory();
  await d.clearModals();
  await d.cheats();
  await d.setCheats(true);
  await d.namedCheckpoint('mid_act2');
  await d.autoStory();
  await d.clearModals();
  await d.speed(0);
  for (const [r, n] of [['credits', 5000], ['energy', 40], ['titanium', 30]]) await d.grant(r, n);
  await d.completeResearch();
  await d.jump(12);
  await d.clearModals();
  await d.speed(0);
  await d.openText();
  await d.programTab(0);
  if (!(await d.exists('[data-testid="variable-add"]'))) await d.click('[data-testid="variables-fold"]');
  await sleep(200);
  await d.setValue('.variable-new-name', 'RESERVE');
  await d.setValue('.variable-new-value', '7');
  await sleep(150);
  await d.click('[data-testid="variable-add"]');
  await sleep(300);
  const write = async (lines) => {
    await evaluate(`(() => { const a = document.querySelector(${q(AREA)}); a.focus(); a.select(); document.execCommand('insertText', false, ${q(lines.join('\n'))}); })()`);
    await sleep(900);
  };
  await write(PROGRAM);
  log.reds = await evaluate(`[...document.querySelectorAll('.te-cline[data-red]')].map((e) => e.textContent)`);
  console.log('red lines:', log.reds);
  log.text = {};
  for (const [k, word] of [
    [0, 'run'], [0, 'fabricator'], [0, 'all'],
    [1, 'if'], [1, 'industry tech level'],
    [2, 'build'], [2, 'solar panel'], [2, 'up to 40'],
    [3, 'if'], [3, 'energy'], [3, 'run day'], [3, 'and'],
    [4, 'sell cloud compute'],
    [5, 'run day'], [5, '% 7'],
    [6, 'buy land'], [6, 'up to 500'],
    [7, 'credits'], [7, 'RESERVE'],
    [8, 'titanium'], [8, 'up to 2'], [8, 'set pads'],
    [9, 'load pads'], [9, 'helium-3'],
    [10, 'fabricator owned'], [10, 'programming'], [10, 'if'],
    [11, 'foundation grant'], [11, 'max'],
    [12, 'industry'],
    [13, 'RESERVE'], [14, '10%'], [15, 'C'], [16, 'fabricator'], [16, 'RESERVE'],
    [17, 'else_not'],
  ]) {
    const c = await hover(k, word);
    log.text[`${k} ${word}`] = c;
    console.log(`${k} ${word.padEnd(20)} ${words(c)?.slice(0, 230) ?? '-'}`);
  }
  // The panels' own numbers.
  const T = (at) => log.text[at]?.text.replace(/\s+/g, ' ') ?? '';
  const res = await evaluate(`Object.fromEntries([...document.querySelectorAll('tr.res-row')].map((r) => [r.dataset.res, r.innerText.replace(/\\s+/g, ' ')]))`);
  log.resources = res;
  console.log(JSON.stringify(res));
  await capture(b, resolve(OUT, 'text.png'));

  // Live: the energy sentence follows the game while the pointer rests.
  await hover(5, 'run day');
  const was = words(await card());
  await d.speed(1);
  await sleep(2500);
  const later = words(await card());
  await d.speed(0);
  check(was !== null && later !== null && was !== later, `a resting hover stays current: ${was} -> ${later}`);

  // Typing closes it, and a line that doesn't read has none.
  await hover(1, 'industry tech level');
  await evaluate(`(() => { const a = document.querySelector(${q(AREA)}); a.focus(); const at = a.value.indexOf('level <') + 5; a.setSelectionRange(at, at); })()`);
  await d.type('x');
  await sleep(250);
  check((await card()) === null, 'typing closes the card');
  await sleep(500);
  check((await hover(1, 'industry tech')) === null, 'a line that no longer reads has no hover');
  await d.press('Backspace');
  await sleep(500);
  check((await hover(1, 'industry tech')) !== null, 'and it is back once the line reads');

  // A click on a hovered word puts the caret there; a double click selects the word; a drag selects.
  const p0 = await place(0, 'fabricator');
  await d.clickAt(p0.x, p0.y);
  const caret = await evaluate(`document.querySelector(${q(AREA)}).selectionStart`);
  check(caret > 4 && caret < 14, `a click lands in the word (${caret})`);
  await d.clickAt(p0.x, p0.y, { clicks: 2 });
  const sel = () => evaluate(`(() => { const a = document.querySelector(${q(AREA)}); return a.value.slice(a.selectionStart, a.selectionEnd); })()`);
  check((await sel()).trim() === 'fabricator', `a double click selects the word (${await sel()})`);
  // A press on selected text would drag the text: the caret elsewhere first.
  await d.clickAt((await place(12, 'industry')).x, (await place(12, 'industry')).y);
  const p1 = await place(2, 'up to 40');
  await moveTo(p0.x, p0.y);
  await send('Input.dispatchMouseEvent', { type: 'mousePressed', x: p0.x, y: p0.y, button: 'left', buttons: 1, clickCount: 1 });
  await moveTo(p1.x, p1.y, { button: 'left', buttons: 1 });
  await sleep(300);
  check((await card()) === null, 'no card while dragging a selection');
  await send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: p1.x, y: p1.y, button: 'left', clickCount: 1 });
  check((await sel()).includes('industry tech level'), 'the drag selected the lines');

  // Blocks: the same rows.
  await d.click('[data-testid="mode-blocks"]');
  await sleep(500);
  log.blocks = {};
  const list = '[data-takeover="programs"] .block-lines';
  const rows = await evaluate(`[...document.querySelectorAll('${list} > li')].map((e) => e.innerText.replace(/\\s+/g, ' ').slice(0, 60))`);
  console.log(rows);
  // A line shown as text marks its words once the pointer is on it, so those come without leaving it.
  const over = async (i, selector) => {
    if (!selector.includes('code span')) await away();
    const r = await evaluate(`(() => { const e = document.querySelectorAll('${list} > li')[${i}]?.querySelector(${q(selector)}); if (!e) return null; e.scrollIntoView({ block: 'nearest' }); const r = e.getBoundingClientRect(); return { x: r.left + Math.min(6, r.width / 2), y: r.top + r.height / 2 }; })()`);
    if (!r) return 'no element';
    await moveTo(r.x, r.y);
    await sleep(330);
    return words(await card());
  };
  for (const [i, s] of [
    [0, '.line-logic'], [0, 'label.up-to'],
    [1, 'b'], [1, '.cond-now'], [1, 'select[aria-label="Reading"]'],
    [2, 'label.up-to'],
    [3, 'b'], [3, '.cond-now'],
    [4, '.line-name'],
    [5, 'label.modulo'], [5, 'select[aria-label="Reading"]'],
    [6, 'label.up-to'],
    [7, 'input[aria-label="Number"]'],
    [8, 'select[aria-label="Target"]'], [8, 'label.up-to'],
    [9, 'select'],
    [10, 'b'],
    [11, 'label.up-to'],
    [13, '.cond-now'], [13, 'select[aria-label="Reading"]'], [14, 'label.up-to'], [15, 'select[aria-label="Program"]'], [16, '[data-variable-line] code'], [16, '[data-variable-line] code span'], [16, '[data-variable-line] code span:nth-of-type(2)'],
  ]) {
    const c = await over(i, s);
    log.blocks[`${i} ${s}`] = c;
    console.log(`B${i} ${s.padEnd(40)} ${c?.slice(0, 200) ?? '-'}`);
  }
  await capture(b, resolve(OUT, 'blocks.png'));

  // The panels: demand and buildings.
  await d.closeTakeover('programs');
  await d.panel('launch_pads');
  log.pads = await evaluate(`document.querySelector('[data-panel="launch_pads"]').innerText`);
  console.log(log.pads.replace(/\s+/g, ' ').slice(0, 1200));

  // A long program: the time a keystroke's handlers and redraw take, the pointer resting on a word.
  await d.openText();
  const long = [];
  for (let i = 0; i < 60; i++) long.push('if run day % 7 = 3 and energy < 50%:', '  build solar panel up to 40', '  run fabricator all');
  await write(long);
  await sleep(500);
  // The first pass types 12 new lines above the one the second rests on.
  const timing = async (rest) => {
    await away();
    if (rest) await hover(15, 'day %');
    await evaluate(`(() => { const a = document.querySelector(${q(AREA)}); a.focus(); a.setSelectionRange(0, 0); a.scrollTop = 0; })()`);
    return evaluate(`(async () => { const out = []; for (let i = 0; i < 25; i++) { const t = performance.now(); document.execCommand('insertText', false, i % 2 ? '\\n' : '#'); await new Promise((r) => requestAnimationFrame(() => setTimeout(r, 0))); out.push(performance.now() - t); await new Promise((r) => setTimeout(r, 40)); } out.sort((x, y) => x - y); return { median: out[12], worst: out[24] }; })()`);
  };
  log.typing = { away: await timing(false), resting: await timing(true) };
  console.log('ms a keystroke in 180 lines', JSON.stringify(log.typing));
  log.move = await evaluate(`(async () => { const a = document.querySelector(${q(AREA)}); const b = a.getBoundingClientRect(); const out = []; for (let i = 0; i < 40; i++) { const t = performance.now(); a.dispatchEvent(new MouseEvent('mousemove', { bubbles: true, clientX: b.left + 60, clientY: b.top + 10 + i * 9 })); await new Promise((r) => requestAnimationFrame(() => setTimeout(r, 0))); out.push(performance.now() - t); } out.sort((x, y) => x - y); return { median: out[20], worst: out[39] }; })()`);
  console.log('ms a pointer move', JSON.stringify(log.move));
} catch (e) {
  fails.push(String(e));
  console.error(e);
  await capture(b, resolve(OUT, 'fail.png')).catch(() => {});
} finally {
  log.errors = b.errors;
  log.fails = fails;
  writeFileSync(resolve(OUT, 'check.json'), JSON.stringify(log, null, 1) + '\n');
  await b.close();
}
console.log(fails.length ? `FAILED ${fails.length}` : 'ok', 'page errors', b.errors?.length);
process.exit(fails.length ? 1 : 0);
