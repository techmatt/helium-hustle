// 493's bug hunt driver: what 480-492 added, driven through the page's own controls. Against a
// `vite preview` (HH_URL), from the repo root:
//   HH_URL=http://localhost:<port>/ HH_ONLY=ABCDEFG node experiments/results/493_bug_hunt/hunt.mjs
// HH_WIDTH (default 1280), HH_THEME (light|dark), HH_SEED (F's typing, default 1). Output (shots,
// result-<steps>.json) goes to out/493_bug_hunt/hunt/<width>-<theme>/. Exit 1 on a FAIL. Steps:
//  A  typed variables (487) made in the panel; a program naming each, with blank lines (492), through
//     Blocks and back, the Library, a libraries file out and in, a reload, Clear and undo
//  B  programs that change each other (491): `load "X" into`, `load {} into`, `this`, an open editor
//  C  Act 1's market before Market Awareness (489, 483), cheats off: the tier, a launch against its
//     row, the first wave's cards
//  D  the shown numbers (489) in Act 2: Fund's gain and loss, Promote's, land's price, each against
//     what it gives; the Retirement page and its summary
//  E  Earth Tech's node hovers and their opened cards (482), by pointer and by Tab, in the window
//  F  the Text editor under random real keys: the colored copy agrees with the text, the saved
//     program reads back as shown
//  G  a Load row's "code..." box in Blocks: gone once another line takes the row, and the row's lists
//     keep the focus as the line changes
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { launch, driver, capture, sleep, q } from '../../../web/scripts/cdp.mjs';
import { AUDIT } from '../../../web/scripts/audit.mjs';

const WIDTH = Number(process.env.HH_WIDTH ?? 1280);
const THEME = process.env.HH_THEME ?? 'light';
const ONLY = process.env.HH_ONLY ?? 'ABCDEFG';
const here = resolve(`out/493_bug_hunt/hunt/${WIDTH}-${THEME}`);
mkdirSync(here, { recursive: true });
const url = process.env.HH_URL;
if (!url) throw new Error('HH_URL: a vite preview of a static build');
const b = await launch({ width: WIDTH, height: WIDTH >= 1920 ? 1080 : 800, emulate: true, profileRoot: resolve(here, 'profile'), log: true });
const { evaluate, send } = b;
const d = driver(b, { url: `${url}?dev`, settle: 700, readyMs: 60000 });

const results = [];
const str = (x) => (typeof x === 'string' ? x : JSON.stringify(x));
const say = (...a) => console.log(a.map(str).join(' '));
const check = (step, name, ok, detail = '') => {
  results.push({ step, name, ok: !!ok, detail: str(detail) });
  say(ok ? 'PASS' : 'FAIL', `${step}:`, name, ok ? (str(detail) ?? '').slice(0, 260) : detail);
};
const note = (step, name, detail) => say('NOTE', `${step}:`, name, detail);
let shotN = 0;
const shot = async (name) => capture(b, resolve(here, `${ONLY}-${String(++shotN).padStart(2, '0')}-${name}.png`)).catch((e) => say('shot failed', name, String(e)));
const audit = async (step, where) => {
  const found = (await evaluate(AUDIT)) ?? [];
  check(step, `audit ${where}`, found.length === 0, found.slice(0, 8));
};
await send('Page.addScriptToEvaluateOnNewDocument', { source: `try { localStorage.setItem('hh.theme', ${q(THEME)}); } catch {}` });
await send('Page.addScriptToEvaluateOnNewDocument', {
  source: `window.__files = []; { const make = URL.createObjectURL; URL.createObjectURL = (x) => { try { x.text().then((t) => window.__files.push(t)); } catch {} return make.call(URL, x); }; }`,
});
await send('Page.setInterceptFileChooserDialog', { enabled: true });
await send('DOM.enable');

const view = (expr) => evaluate(`(() => { const v = window.hhDebug.view(); return ${expr}; })()`);
const notice = () => evaluate(`document.getElementById('notice')?.textContent ?? null`);
const AREA = '[data-testid="text-editor-area"]';
const area = () => evaluate(`document.querySelector(${q(AREA)})?.value.trimEnd() ?? null`);
const status = () => evaluate(`document.querySelector('[data-testid="text-editor-status"]')?.innerText ?? null`);
const entries = (i) => view(`v.programs[${i}].entries`);
const openPrograms = async (mode, i = 0) => {
  await d.panel('programs');
  await d.click(`[data-testid="mode-${mode}"]`);
  await sleep(300);
  await d.programTab(i);
};
const unfold = async (id) => {
  if ((await evaluate(`document.querySelector('[data-testid="${id === 'variables' ? 'variables-panel' : id}"]')?.dataset.open`)) !== 'true') await d.click(`[data-testid="${id}-fold"]`);
  await sleep(150);
};
const act2 = async () => {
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
  await sleep(200);
};
const importFile = async (testid, text) => {
  const path = resolve(here, 'import.json');
  writeFileSync(path, text);
  await d.click(`[data-testid="${testid}"]`);
  await sleep(150);
  const { result } = await send('DOM.getDocument', { depth: 0 });
  const node = await send('DOM.querySelector', { nodeId: result.root.nodeId, selector: '[data-testid="file-input"]' });
  await send('DOM.setFileInputFiles', { files: [path], nodeId: node.result.nodeId });
  await sleep(500);
};
const menu = async (tab) => {
  await d.panel('menu');
  await d.click(`[data-testid="menu-tab-${tab}"]`);
  await sleep(250);
};
const steps = {};

const VARS = [
  ['number', 'RESERVE', '1500'],
  ['ideology', 'AXIS', null],
  ['resource', 'GOOD', null],
  ['project', 'WORK', null],
];
const addVariable = async ([kind, name, value]) => {
  await d.setValue('.variable-new-name', name);
  await d.setValue('.variable-new-type', kind);
  await sleep(100);
  if (value !== null) await d.setValue('.variable-new-value', value);
  await sleep(80);
  await d.click('[data-testid="variable-add"]');
  await sleep(200);
};
const TYPED = `RESERVE = 2000

GOOD = titanium
if credits > RESERVE and GOOD demand > 10%:
  promote GOOD


  fund AXIS
else if AXIS = humanist:

  RESERVE = RESERVE - 10
else:
  fund WORK credits 5

while RESERVE > 5000:
  idle
until done:
  buy land up to 40

  fund AXIS up to rank 1
if WORK not complete:
  load {idle; 2x idle} into B`;
steps.A = async () => {
  await act2();
  await openPrograms('text');
  await unfold('variables');
  for (const x of VARS) await addVariable(x);
  check('A', 'four variables, a type each', (await view(`v.variables.map((x) => x.kind).join()`)) === 'number,ideology,resource,project' || (await view('v.variables.length')) === 4, await view('v.variables'));
  await shot('variables');
  await d.writeProgram(0, TYPED);
  const text = await area();
  const got = await entries(0);
  note('A', 'text', text);
  check('A', 'every line reads', !got.some((e) => e.op === 'unparsed'), got.filter((e) => e.op === 'unparsed'));
  await shot('typed-text');
  await audit('A', 'Text with typed variables');
  await openPrograms('blocks');
  await sleep(300);
  await shot('typed-blocks');
  await audit('A', 'Blocks with typed variables');
  await openPrograms('text');
  check('A', 'Blocks and back changes nothing', (await area()) === text && str(await entries(0)) === str(got), await area());
  await d.saveProgram('Typed');
  // A type in use is refused; the variables go once the program is cleared.
  await evaluate(`(() => { const s = document.querySelector('[data-variable="GOOD"] .variable-type'); s.value = 'number'; s.dispatchEvent(new Event('change', { bubbles: true })); })()`);
  await sleep(200);
  note('A', 'type in use', await notice());
  check('A', 'its type stands', (await view(`v.variables.find((x) => x.name === 'GOOD').kind`)) === 'resource');
  await menu('saves');
  await evaluate('window.__files.length = 0');
  await d.click('[data-testid="export-libraries"]');
  await sleep(500);
  const file = await evaluate('window.__files.at(-1) ?? null');
  check('A', 'the libraries file holds the program', !!file && file.includes('Typed'), String(file).slice(0, 200));
  await d.writeProgram(0, '');
  for (const [, name] of VARS) {
    await evaluate(`document.querySelector('[data-variable="${name}"] button').click()`);
    await sleep(120);
  }
  check('A', 'removed once unused', (await view('v.variables.length')) === 0, [await view('v.variables'), await notice()]);
  const at = await view(`v.library.findIndex((l) => l.name === 'Typed')`);
  await unfold('library');
  await evaluate(`document.querySelector('[data-testid="loadout-menu-${at}"]').click()`);
  await sleep(100);
  await d.click(`[data-testid="loadout-delete-${at}"]`);
  await sleep(200);
  await menu('saves');
  await importFile('import-libraries', file);
  note('A', 'import says', await notice());
  const again = await view(`v.library.findIndex((l) => l.name === 'Typed')`);
  check('A', 'imported back', again >= 0, await view('v.library.map((l) => l.name)'));
  await openPrograms('text');
  await unfold('library');
  await d.click(`[data-testid="loadout-load-${again}"]`);
  await sleep(400);
  check('A', 'loaded: the same text, variables back with types and starts', (await area()) === text, await area());
  note('A', 'variables', await view('v.variables.map((x) => [x.name, x.kind, x.start, x.current])'));
  check('A', 'saved, not unsaved', (await view('v.programs[0].unsaved')) === false);
  await d.jump(3);
  await d.clearModals();
  await openPrograms('text');
  note('A', 'after 3 days', await view('({ vars: v.variables.map((x) => [x.name, x.current]), out: v.programs[0].outcomes })'));
  await shot('typed-ran');
  await d.load();
  await d.clearModals();
  await openPrograms('text');
  check('A', 'a reload keeps the text', (await area()) === text, await area());
  // Clear, then undo.
  const clear = await evaluate(`(() => { const x = [...document.querySelectorAll('[data-takeover="programs"] button')].find((e) => /^clear/i.test(e.innerText.trim()) || /^clear/i.test(e.dataset.tip ?? '')); if (!x) return null; x.click(); return x.outerHTML.slice(0, 160); })()`);
  await sleep(300);
  note('A', 'clear', [clear, await area(), (await entries(0)).length]);
  await evaluate(`document.querySelector(${q(AREA)}).focus()`);
  await d.press('z', { modifiers: 2, commands: ['undo'] });
  await sleep(900);
  check('A', 'Ctrl+Z brings the text back, blank lines and all', (await area()) === text, await area());
  await sleep(400);
  check('A', 'and the lines', str(await entries(0)) === str(got));
};

steps.B = async () => {
  await act2();
  await openPrograms('text', 1);
  await d.writeProgram(1, 'idle\n\nbuy science\nif credits > 5:\n  idle');
  await d.saveProgram('Worker');
  await d.writeProgram(2, 'idle\nidle');
  await d.saveProgram('Other');
  await d.writeProgram(0, 'load "Other" into B\nload {} into C\nidle\n\nload "Worker" into B\nload {idle; ; idle} into C');
  note('B', 'A', [await area(), await status()]);
  await d.writeProgram(0, 'load "Other" into B\nload {} into C\nidle\n\nload "Worker" into B\nload {idle; buy science} into C\nidle');
  await d.saveProgram('Boss');
  note('B', 'processors', await view('({ total: v.processors, each: v.programs.map((p) => p.processors) })'));
  await openPrograms('text', 1);
  for (let i = 0; i < 9; i++) {
    await d.jump(1);
    await d.clearModals();
    const [shown, lines, src] = [await area(), await view('v.programs[1].entries.length'), await view('[v.programs[1].source, v.programs[1].unsaved]')];
    note('B', `day ${i}`, { shown, lines, src, c: await view('v.programs[2].entries.length'), procs: await view('v.programs.map((p) => p.processors)'), out: await view('v.programs[0].outcomes') });
    // The engine's own text of what the tab holds is what the open editor shows.
    check('B', `day ${i}: the open editor follows`, (shown.match(/\S.*/g) ?? []).length === lines, { shown, lines });
  }
  await shot('b-followed');
  await audit('B', 'a tab another program changes');
  for (const [i, mode] of [[1, 'blocks'], [2, 'blocks'], [0, 'blocks'], [2, 'text']]) {
    await openPrograms(mode, i);
    await d.jump(1);
    await d.clearModals();
    await audit('B', `${mode} ${i}`);
    await shot(`b-${mode}-${i}`);
  }
  // At speed, with the editor open on the changing tab.
  await openPrograms('text', 1);
  await d.speed(10);
  await sleep(3000);
  await d.speed(0);
  await sleep(500);
  check('B', 'at 10x the editor still follows', ((await area()).match(/\S.*/g) ?? []).length === (await view('v.programs[1].entries.length')), await area());
  check('B', 'no notice', !(await notice()), await notice());
};

const credits = () => view(`Number(v.resources.find((r) => r.id === 'credits').amount)`);
const row = (good) =>
  evaluate(`(() => { const tr = document.querySelector('.pay-table tr[data-good=${q(good)}]'); if (!tr) return null; return { text: tr.innerText.replace(/\\s+/g, ' '), demand: tr.querySelector('[data-pay=demand]')?.innerText.trim(), exact: Number(tr.querySelector('[data-pay=unit]').dataset.exact) }; })()`);
steps.C = async () => {
  await d.load();
  await d.autoStory();
  await d.clearModals();
  await d.setCheats(true);
  await d.startScenario('speculators_due');
  await d.clearModals();
  await d.speed(0);
  await d.panel('launch_pads');
  await sleep(300);
  note('C', 'awareness', await view(`v.research.find((r) => /awareness/i.test(r.name))?.done ?? 'not listed'`));
  note('C', 'markets', await view('v.markets'));
  await shot('c-tier');
  await audit('C', 'Launch Pads before Market Awareness');
  for (const good of await view('v.pad_goods')) {
    await evaluate(`(() => { const s = document.querySelector('[data-pad="0"] select'); s.value = ${q(good)}; s.dispatchEvent(new Event('change', { bubbles: true })); })()`);
    await d.writeProgram(0, 'load pads');
    await d.panel('launch_pads');
    for (let i = 0; i < 90 && !(await view('v.pads[0].ready')); i++) {
      for (const [res, x] of [[good, 200], ['propellant', 200], ['energy', 500]]) await d.grant(res, x);
      await d.setBoredom(0);
      await d.jump(3);
      await d.clearModals();
    }
    await d.panel('launch_pads');
    const [r, cargo, had] = [await row(good), Number(await view('v.pads[0].cargo')), await credits()];
    if (!(await d.exists('[data-testid="launch-0"]:not([disabled])'))) {
      check('C', `${good}: ready to launch`, false, await view('v.pads[0]'));
      continue;
    }
    await d.click('[data-testid="launch-0"]');
    await sleep(200);
    const paid = (await credits()) - had;
    check('C', `${good}: a launch of ${cargo} pays its row`, Math.abs(paid - r.exact * cargo) < cargo * 2e-6 + 1e-5, { paid, r });
    check('C', `${good}: demand reads as a tier`, r.demand !== null && !/\d/.test(r.demand), r.demand);
  }
  for (let i = 0; i < 12 && !(await view('v.markets.some((m) => m.speculators !== null)')); i++) {
    await d.setBoredom(0);
    await d.jump(20);
    await d.clearModals();
  }
  await d.panel('launch_pads');
  await sleep(200);
  note('C', 'after a wave', await view('v.markets.map((m) => [m.good, m.speculators, m.demand, m.pay])'));
  await shot('c-wave-pads');
  await audit('C', 'Launch Pads after a wave');
  await d.panel('adversaries').catch(() => note('C', 'no Adversaries tile', ''));
  await sleep(200);
  await shot('c-wave-card');
  await audit('C', 'Adversaries after a wave');
  note('C', 'card', await evaluate(`document.querySelector('[data-testid="adversary-speculators"]')?.innerText ?? null`));
};

steps.D = async () => {
  await act2();
  await d.completeResearch();
  for (const res of ['credits', 'science', 'energy', 'titanium', 'he3']) await d.grant(res, 5000);
  await d.jump(5);
  await d.clearModals();
  await d.speed(0);
  for (const p of ['commands', 'buildings', 'launch_pads', 'ideologies', 'projects', 'research', 'stats', 'retirement']) {
    await d.panel(p).catch((e) => note('D', p, String(e)));
    await sleep(250);
    await audit('D', p);
    await shot(`d-${p}`);
  }
  await d.panel('commands');
  const cards = () => evaluate(`[...document.querySelectorAll('.panel[data-panel="commands"] .card.command')].map((c) => ({ id: c.dataset.id, text: c.innerText.replace(/\\s+/g, ' '), tips: [...c.querySelectorAll('[data-tip]')].map((x) => x.dataset.tip) }))`);
  for (const c of await cards()) note('D', c.id, c);
  // Fund and Promote: each option's figure against a day of it on one processor.
  for (const verb of ['fund', 'promote']) {
    const opts = await evaluate(`[...document.querySelectorAll('.card.command[data-id^="${verb}_"] select option')].map((o) => o.value)`);
    for (const id of opts ?? []) {
      await d.panel('commands');
      await d.pickCommand(id);
      await sleep(120);
      const card = await evaluate(`document.querySelector('[data-testid="add-${id}"]')?.closest('.card')?.innerText.replace(/\\s+/g, ' ') ?? null`);
      const before = await view('({ ideo: v.ideology.map((a) => [a.axis, a.score, a.rank]), demand: v.markets.map((m) => [m.good, m.demand, m.level ?? null]) })');
      const c = await view(`v.commands.find((c) => c.id === ${q(id)})`);
      note('D', `${id} card`, { card, before, view: c });
      // One run of it, on one processor, in a day.
      await d.grant('credits', 500);
      await d.grant('energy', 100);
      await d.writeProgram(0, (c.name ?? id).toLowerCase());
      await d.jump(1);
      await d.clearModals();
      note('D', `${id} gave`, await view('({ text: v.programs[0].entries, out: v.programs[0].outcomes, ideo: v.ideology.map((a) => [a.axis, a.score]), demand: v.markets.map((m) => [m.good, m.parts?.level]) })'));
    }
  }
  await d.panel('buildings');
  const land = await evaluate(`({ text: document.querySelector('[data-testid="land-offer"]').innerText, tip: document.querySelector('[data-testid="land-offer"]').dataset.tip ?? null })`);
  const [had, own] = [await credits(), await view(`v.land_owned ?? null`)];
  await d.click('[data-testid="buy-land"]').catch(() => {});
  await sleep(200);
  note('D', 'land', { land, paid: had - (await credits()), own });
  await d.panel('retirement');
  await sleep(200);
  note('D', 'next base', await evaluate(`[...document.querySelectorAll('[data-testid="next-start"] tr')].map((r) => r.innerText.replace(/\\s+/g, ' '))`));
  await d.click('[data-testid="retire"]');
  await sleep(200);
  await d.click('[data-testid="retire-confirm"]');
  await sleep(900);
  note('D', 'summary', await evaluate(`document.querySelector('[data-testid="summary"]')?.innerText ?? null`));
  await shot('d-summary');
  await audit('D', 'the run summary');
  await d.clearModals();
  note('D', 'starts with', await view('({ res: v.resources.map((r) => [r.id, r.amount]), b: v.buildings.filter((x) => x.owned).map((x) => [x.id, x.owned]) })'));
};

const inside = () =>
  evaluate(`[...document.querySelectorAll('[role="tooltip"], .help-card, [data-testid="et-card"]')].filter((e) => e.offsetParent !== null || getComputedStyle(e).position === 'fixed').filter((e) => getComputedStyle(e).visibility !== 'hidden').map((e) => { const r = e.getBoundingClientRect(); return { id: e.dataset.card ?? e.dataset.testid ?? e.className, l: Math.round(r.left), t: Math.round(r.top), r: Math.round(r.right), b: Math.round(r.bottom), out: r.width > 0 && (r.left < -1 || r.top < -1 || r.right > innerWidth + 1 || r.bottom > innerHeight + 1) }; })`);
steps.E = async () => {
  await act2();
  await d.panel('earth_lab');
  await sleep(600);
  await audit('E', 'Earth Tech');
  const nodes = await evaluate(`[...document.querySelectorAll('[data-takeover="earth_lab"] [tabindex="0"], [data-takeover="earth_lab"] button')].map((e) => { const r = e.getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2, on: r.width > 0 && r.top >= 0 && r.bottom <= innerHeight, what: e.dataset.node ?? e.dataset.upgrade ?? e.dataset.testid ?? (e.textContent ?? '').slice(0, 30) }; })`);
  const bad = [];
  let seen = 0;
  for (const n of nodes.filter((x) => x.on)) {
    await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: n.x, y: n.y });
    await sleep(90);
    const cards = await inside();
    if (cards.length) seen++;
    if (cards.some((c) => c.out)) bad.push([n.what, cards]);
    if (seen === 3 || seen === 20) await shot(`e-node-${seen}`);
  }
  check('E', `${nodes.length} targets hovered, ${seen} with a card: every card inside the window`, bad.length === 0, bad.slice(0, 4));
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 2, y: 2 });
  await sleep(200);
  const off = [];
  let focused = 0;
  for (let i = 0; i < 90; i++) {
    await d.press('Tab');
    await sleep(50);
    const cards = await inside();
    if (cards.length) focused++;
    if (cards.some((c) => c.out)) off.push(cards);
    if (cards.length > 4) off.push(['many cards', cards.length]);
  }
  check('E', `90 Tabs, ${focused} with a card: every card inside the window`, off.length === 0, off.slice(0, 4));
  await shot('e-tab');
};

steps.F = async () => {
  await act2();
  let s = Number(process.env.HH_SEED ?? 1) >>> 0;
  const rnd = (n) => {
    s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
    return Math.floor((s / 4294967296) * n);
  };
  const WORDS = ['if credits > 1000', 'else', 'idle', 'until done', 'buy land up to 30', 'while energy > 5', 'else if credits > 5', 'if ', 'buy sci', '# note: x', 'load {} into B', 'load {idle; idle} into C', '3x idle', 'continue', ' ', ':', 'fund humanist'];
  await openPrograms('text', 3);
  await d.writeProgram(3, '');
  const wrong = [];
  for (let round = 0; round < 8; round++) {
    await evaluate(`document.querySelector(${q(AREA)}).focus()`);
    const log = [];
    for (let k = 0; k < 24; k++) {
      const c = rnd(12);
      const at = [c, null];
      if (c < 5) {
        const w = WORDS[rnd(WORDS.length)];
        at[1] = w;
        await d.type(w);
      } else if (c < 8) await d.press('Enter', { text: '\r' });
      else if (c === 8) await d.press('Backspace', { commands: ['deleteBackward'] });
      else if (c === 9) await d.press('ArrowUp', { commands: ['moveUp'] });
      else if (c === 10) await d.press('z', { modifiers: 2, commands: ['undo'] });
      else await d.press('Tab');
      log.push(at);
      if (!(await evaluate(`document.activeElement === document.querySelector(${q(AREA)})`))) await evaluate(`document.querySelector(${q(AREA)}).focus()`);
    }
    await sleep(900);
    const r = await evaluate(`(() => { const a = document.querySelector(${q(AREA)}); const c = document.querySelector('[data-testid="text-editor-colors"]').cloneNode(true); c.querySelectorAll('[data-testid="text-editor-ghost"]').forEach((g) => g.remove()); return { text: a.value, colors: [...c.children].map((x) => x.textContent.replace(/^ $/, '')).join('\\n') }; })()`);
    if (r.colors.replace(/\s+$/, '') !== r.text.replace(/^ $/gm, '').replace(/\s+$/, '')) wrong.push({ round, r, log });
    const st = await status();
    const n = await view('v.programs[3].entries.length');
    note('F', `round ${round}`, { lines: (r.text.match(/\S.*/g) ?? []).length, saved: n, st });
    // Through Blocks and back: the program is the same program.
    // (A half-typed draft is saved as the view is left, so what it saved is read there.)
    await openPrograms('blocks', 3);
    const was = await entries(3);
    const lines = (r.text.match(/\S.*/g) ?? []).length;
    if (was.length !== lines) wrong.push({ round, saved: was.length, lines, text: r.text });
    await openPrograms('text', 3);
    await openPrograms('blocks', 3);
    await openPrograms('text', 3);
    if (str(await entries(3)) !== str(was)) wrong.push({ round, blocks: true, was });
    if (rnd(3) === 0) await d.writeProgram(3, '');
  }
  check('F', 'random typing: colors match the text, Blocks changes nothing', wrong.length === 0, wrong.slice(0, 2));
  await shot('f-typed');
};

steps.G = async () => {
  await act2();
  const row = (i, sel) => `.block-lines li[data-line="${i}"] ${sel}`;
  const has = (sel) => evaluate(`!!document.querySelector(${q(sel)})`);
  await d.writeProgram(0, 'idle\nload {idle} into B\nload {sell cloud compute} into C');
  await openPrograms('blocks', 0);
  await evaluate(`document.querySelector(${q(row(1, '[data-inline-code]'))}).focus()`);
  await evaluate(`document.querySelector(${q(row(1, '[data-inline-code]'))}).select()`);
  await d.type('idel');
  await d.press('Tab');
  await sleep(200);
  check('G', "code that doesn't read says so and stays", await has(row(1, '[data-inline-why]')));
  // The line above goes: the next Load line takes the row.
  await evaluate(`[...document.querySelectorAll(${q(row(0, 'button'))})].at(-1).click()`);
  await sleep(400);
  const boxes = await evaluate(`[...document.querySelectorAll('.block-lines [data-inline-code]')].map((x) => x.value)`);
  check('G', 'each row shows its own code after a line above goes', str(boxes) === str(['idle', 'sell cloud compute']) && !(await has('.block-lines [data-inline-why]')), boxes);
  // Code that reads, left by Tab: the focus is on the row's next control, not lost.
  await evaluate(`document.querySelector(${q(row(0, '[data-inline-code]'))}).focus()`);
  await evaluate(`document.querySelector(${q(row(0, '[data-inline-code]'))}).select()`);
  await d.type('idle; idle');
  await d.press('Tab');
  await sleep(300);
  const at = await evaluate(`({ tag: document.activeElement.tagName, label: document.activeElement.getAttribute('aria-label'), inRow: !!document.activeElement.closest('.block-lines li[data-line="0"]') })`);
  check('G', 'Tab out of the code box lands on the row\'s next list', at.tag === 'SELECT' && at.inRow, at);
  check('G', 'the code went in', (await view('v.programs[0].entries[0].target')) === 'idle; idle', await entries(0));
  // A list keeps the focus as its own pick changes the line.
  await d.writeProgram(0, 'fund foundation grant');
  await openPrograms('blocks', 0);
  const list = row(0, 'select[aria-label="Target"]');
  const value = await evaluate(`(() => { const s = document.querySelector(${q(list)}); s.focus(); const o = [...s.options].find((o) => o.value !== s.value && !o.disabled); s.value = o.value; s.dispatchEvent(new Event('change', { bubbles: true })); return o.value; })()`);
  await sleep(300);
  check('G', 'a Target pick keeps the focus on its list', await evaluate(`document.activeElement === document.querySelector(${q(list)}) && document.activeElement.value === ${q(value)}`), value);
  // The selection follows a line its button moves out of its block.
  await d.writeProgram(0, 'while credits > 0:\n  idle\n  buy land\nsell cloud compute');
  await openPrograms('blocks', 0);
  await evaluate(`document.querySelector(${q(row(1, '[data-testid="line-outdent"]'))}).click()`);
  await sleep(300);
  const lit = await evaluate(`[...document.querySelectorAll('.block-lines li')].findIndex((x) => x.classList.contains('selected'))`);
  check('G', 'a line moved out of its block stays the selected one', lit === 2, lit);
  await shot('g-blocks');
};

for (const k of ONLY) {
  const t = Date.now();
  try {
    await steps[k]();
  } catch (e) {
    check(k, 'the step ran', false, String(e?.stack ?? e).slice(0, 500));
    await shot(`${k}-failed`);
  }
  say(`-- ${k}: ${((Date.now() - t) / 1000).toFixed(0)} s`);
}
check('all', 'no page errors', b.errors.length === 0, b.errors.slice(0, 6));
writeFileSync(resolve(here, `result-${ONLY}.json`), JSON.stringify(results, null, 1));
const failed = results.filter((r) => !r.ok);
say(failed.length ? `${failed.length} FAILED` : 'all ok');
await b.close();
process.exit(failed.length ? 1 : 0);
