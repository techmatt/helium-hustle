// 425's bug hunt driver: what 401-424 added, driven through the page's own controls with
// qa's in-page AUDIT at each screen. Against a `vite preview` (HH_URL), from the repo root:
//   HH_URL=http://localhost:<port>/ HH_ONLY=ABCDEF node experiments/results/425_bug_hunt/hunt.mjs
// HH_WIDTH (default 1280), HH_THEME (light|dark). Output (shots, result.json) goes to
// out/425_bug_hunt/hunt/<width>-<theme>/. Exit 1 on a FAIL. Steps:
//  A  line results (413, 417): a program with a line of each result kind, the grips in the
//     Programs view and the right column against the view's `results`, their hovers; an
//     edit above shown results, a tab emptied of processors, Restart, a reload
//  B  breaks (416): a `break` under a story-free day at 10x (the pause lands on the break's
//     day), with the Menu open, alone in its program, inside a `while`, in two tabs on one
//     day, under a jump (never), the setting off (a `break` still breaks, a failed load not)
//  C  the Programs tab row (418) with every tab named long, and All instructions' hover
//     cards (420, 424): each entry hovered, its card on screen and audited; a written focus
//     and pick line's card in Blocks and Text
//  D  Ideologies (423): the columns audited, each fund's tally against the score it moved,
//     Show every effect both ways
//  E  every panel and takeover: one header row (415), audited; Adversaries' Active first (418)
//  F  odd input: +/- mashed on the tab row, a break mashed against Space and the speed
//     keys, a resize with a hover card open
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { launch, driver, capture, sleep, q } from '../../../web/scripts/cdp.mjs';
import { AUDIT } from '../../../web/scripts/audit.mjs';

const WIDTH = Number(process.env.HH_WIDTH ?? 1280);
const THEME = process.env.HH_THEME ?? 'light';
const ONLY = process.env.HH_ONLY ?? 'ABCDEF';
const here = resolve(`out/425_bug_hunt/hunt/${WIDTH}-${THEME}`);
mkdirSync(here, { recursive: true });
const url = process.env.HH_URL;
if (!url) throw new Error('HH_URL: a vite preview of a static build');
const b = await launch({ width: WIDTH, height: WIDTH >= 1920 ? 1080 : 800, emulate: true, profileRoot: resolve(here, 'profile'), log: true });
const { evaluate, send } = b;
const d = driver(b, { url: `${url}?dev`, settle: 700, readyMs: 40000 });

const results = [];
const say = (...a) => console.log(a.map((x) => (typeof x === 'string' ? x : JSON.stringify(x))).join(' '));
const check = (step, name, ok, detail = '') => {
  results.push({ step, name, ok: !!ok, detail: typeof detail === 'string' ? detail : JSON.stringify(detail) });
  say(ok ? 'PASS' : 'FAIL', `${step}:`, name, typeof detail === 'string' ? detail : JSON.stringify(detail));
};
const note = (step, name, detail) => say('NOTE', `${step}:`, name, typeof detail === 'string' ? detail : JSON.stringify(detail));
let shotN = 0;
const shot = async (name) => capture(b, resolve(here, `${String(++shotN).padStart(2, '0')}-${name}.png`)).catch((e) => say('shot failed', name, String(e)));
const audit = async (step, where) => {
  const found = (await evaluate(AUDIT)) ?? [];
  check(step, `audit ${where}`, found.length === 0, found.slice(0, 8));
  return found;
};
await send('Page.addScriptToEvaluateOnNewDocument', { source: `try { localStorage.setItem('hh-theme', ${q(THEME)}); } catch {}` });

const AREA = '[data-testid="text-editor-area"]';
const view = (expr) => evaluate(`(() => { const v = window.hhDebug.view(); return ${expr}; })()`);
const paused = () => evaluate('window.hhDebug.screens().speed === 0');
const notice = () => evaluate(`document.getElementById('notice')?.textContent?.replace(/\\s*×\\s*$/, '') ?? null`);
const dismissNotice = () => evaluate(`document.querySelector('#notice button')?.click()`);
const programsOpen = () => d.exists('[data-takeover="programs"]');
const openPrograms = async (mode) => {
  if (!(await programsOpen())) await d.click('.nav-tile[data-nav="programs"]');
  await d.waitFor(`!!document.querySelector('[data-testid="mode-text"]')`, 'the Programs view', 4000);
  if (mode) {
    await d.click(`[data-testid="mode-${mode}"]`);
    await sleep(400);
  }
};
const closePrograms = async () => {
  if (await programsOpen()) await d.click('.nav-tile[data-nav="programs"]');
  await sleep(300);
};
const tab = async (i) => {
  const sel = (await d.exists('[data-testid="text-editor"]')) ? `[data-testid="text-editor-tab-${i}"]` : `[data-testid="blocks-tab-${i}"]`;
  await d.click(sel);
  await sleep(300);
};
/** Program `i`'s whole text set (Programs open in Text mode on it), applied. */
const write = async (i, text) => {
  await openPrograms('text');
  await tab(i);
  await evaluate(`(() => { const a = document.querySelector(${q(AREA)}); a.focus(); a.value = ${q(text)}; a.dispatchEvent(new Event('input', { bubbles: true })); })()`);
  await sleep(900);
  if (await evaluate(`(() => { const x = document.querySelector('[data-testid="text-editor-apply"]'); return !!x && !x.disabled; })()`)) await d.click('[data-testid="text-editor-apply"]');
  await sleep(400);
};
const setProcs = async (i, n) => {
  // Through the page's action path, as the − / + do.
  await openPrograms();
  await tab(i);
  for (let k = 0; k < 12; k++) {
    const now = await view(`v.programs[${i}].processors`);
    if (now === n) return;
    const sel = now < n ? '[data-testid="programs-proc-plus"]' : '[data-testid="programs-proc-minus"]';
    if (await evaluate(`document.querySelector(${q(sel)})?.disabled ?? true`)) return;
    await d.click(sel);
    await sleep(120);
  }
};
/** A fresh page on Act 2's timeline-4 checkpoint, cheats on, paused, every programming unlock. */
const fresh = async ({ procs = 4 } = {}) => {
  await d.load();
  await d.autoStory();
  await d.clearModals();
  await d.cheats();
  await d.setCheats(true);
  await d.namedCheckpoint('act2_timeline4');
  await d.clearModals();
  await d.speed(0);
  await d.clearModals();
  await sleep(400);
  if (!(await view(`v.verbs.some((x) => x.verb === 'focus')`))) await d.cheat({ kind: 'programming_unlocks' });
  if (procs > 1) await d.grant('processors', procs - 1);
  await d.grant('credits', 200000);
  await dismissNotice();
  await sleep(300);
};
/** The grips of the rows on screen: `where` the list's selector. */
const grips = (where) =>
  evaluate(`[...document.querySelectorAll(${q(where)} + ' > li, ' + ${q(where)} + ' li.line')].filter((li, i, a) => a.indexOf(li) === i).map((li) => { const g = li.querySelector('.grip'); return g ? { kind: g.dataset.result ?? null, tip: g.dataset.tip ?? g.getAttribute('title') ?? null, row: li.textContent.replace(/\\s+/g, ' ').trim().slice(0, 40) } : null; })`);
const playUntilPaused = async (at = 1, ms = 15000) => {
  if (at !== null) await d.speed(at);
  const end = Date.now() + ms;
  while (Date.now() < end) {
    await sleep(150);
    if (await paused()) break;
  }
  await sleep(500);
  return paused();
};
const breakState = () =>
  evaluate(`(() => {
    const cur = document.querySelector('[data-testid="block-editor"] .line.current, [data-testid="text-editor"] .te-cline.te-break');
    const v = window.hhDebug.view();
    return {
      speed: window.hhDebug.screens().speed, day: v.day,
      notice: document.getElementById('notice')?.textContent?.replace(/\\s*×\\s*$/, '') ?? null,
      programs: !!document.querySelector('[data-takeover="programs"]'),
      tab: Number(document.querySelector('[data-testid="block-editor"], [data-testid="text-editor"]')?.dataset.program ?? -1),
      framed: cur ? (cur.dataset.line != null ? Number(cur.dataset.line) : cur.textContent) : null,
      entry: v.programs.map((p) => p.entry),
    };
  })()`);

const steps = {};

steps.A = async () => {
  await fresh({ procs: 2 });
  // The break setting off: the failed load below is here for its red grip, not its pause.
  await evaluate(`localStorage.setItem('hh-break-on-load', '0')`);
  await d.load();
  await d.clearModals();
  await d.speed(0);
  // Ice near its cap: the repeated Buy fills it part way through its runs (417).
  await d.grant('ice', 22);
  const TEXT =['buy ice', '12x buy ice', 'buy ice', 'launch pads', 'load "nope" into B', 'build solar panel up to 1', 'if credits < 0', '  idle', 'sell cloud compute', ''].join('\n');
  await write(0, TEXT);
  const entries = await view('v.programs[0].entries.length');
  check('A', 'the program applied (9 lines)', entries === 9, entries);
  await openPrograms('blocks');
  const seen = [];
  await setProcs(0, 2);
  await openPrograms('blocks');
  let shown = false;
  for (let day = 0; day < 16; day++) {
    await d.jump(1);
    await sleep(350);
    const r = await view('v.programs[0].results.map((x) => x ? x.kind : null)');
    const g = await grips('[data-testid="block-lines"]');
    const right = await grips('[data-testid="programs"] .lines');
    seen.push(r.join(','));
    const same = (list) => list.length === r.length && list.every((x, i) => (x?.kind ?? null) === r[i]);
    if (!same(g)) check('A', `day ${day + 1}: Blocks' grips are the view's results`, false, { r, g: g.map((x) => x?.kind ?? null) });
    if (right.length && !same(right)) check('A', `day ${day + 1}: the right column's grips are the view's results`, false, { r, right: right.map((x) => x?.kind ?? null) });
    const bad = g.filter((x) => x?.kind && (!x.tip || /undefined|NaN|\[object|null/.test(x.tip)));
    if (bad.length) check('A', `day ${day + 1}: every tinted grip's hover reads`, false, bad);
    if (!shown && r.filter((x) => x).length >= 7) {
      shown = true;
      note('A', 'hovers', g.map((x) => x?.tip ?? null));
      await shot('A-results');
      await audit('A', 'Programs with results');
    }
  }
  note('A', 'results by day', seen);
  const kinds = new Set(seen.join(',').split(','));
  check('A', 'success, partial, skipped and failed all seen', ['success', 'partial', 'skipped', 'failed'].every((k) => kinds.has(k)), [...kinds]);
  // An edit above shown results: the first line removed in Text (paused: it applies itself).
  const before = await view('v.programs[0].results.map((x) => x ? x.kind : null)');
  await write(0, TEXT.split('\n').slice(1).join('\n'));
  const after = await view('v.programs[0].results.map((x) => x ? x.kind : null)');
  const len = await view('v.programs[0].entries.length');
  check('A', 'after an edit, no result sits on a row it was not earned on', after.length <= len && (after.every((x) => x === null) || JSON.stringify(after) === JSON.stringify(before.slice(1))), { before, after, len });
  // No processors: nothing framed, results as they were or cleared, never an error.
  await setProcs(0, 0);
  await d.jump(2);
  await sleep(300);
  note('A', 'results with no processors', await view('v.programs[0].results.map((x) => x ? x.kind : null)'));
  await setProcs(0, 1);
  await d.jump(3);
  await sleep(300);
  const mid = await view('v.programs[0].results.filter((x) => x).length');
  check('A', 'results back with a processor', mid > 0, mid);
  // Restart clears at once.
  await openPrograms('blocks');
  await d.click('[data-testid="blocks-tab-restart"]');
  await sleep(300);
  const restarted = await view('v.programs[0].results.filter((x) => x).length');
  check('A', 'Restart clears the results', restarted === 0, restarted);
  await d.jump(2);
  await sleep(300);
  await d.load();
  await d.clearModals();
  const reloaded = await view('v.programs[0].results.filter((x) => x).length');
  check('A', 'a reload clears the results', reloaded === 0, reloaded);
  await evaluate(`localStorage.removeItem('hh-break-on-load')`);
};

steps.B = async () => {
  await fresh({ procs: 4 });
  // 1. A break at 10x: the pause lands on the day the line was passed.
  await write(0, ['idle', 'idle', 'break', 'idle', ''].join('\n'));
  await setProcs(0, 1);
  await closePrograms();
  const day0 = await view('v.day');
  let ok = await playUntilPaused(10);
  let s = await breakState();
  note('B', '10x break', s);
  check('B', 'a break at 10x pauses, Programs open on its tab, the notice "Paused: break"', ok && s.programs && s.tab === 0 && s.notice === 'Paused: break', s);
  check('B', 'the pause is on the day the break was passed (two idle days, then it)', s.day === day0 + 3, { day0, s });
  await shot('B-break-10x');
  await audit('B', 'paused on a break');
  // 2. Resumed with the Menu open: the next break still pauses; where does the view go?
  await closePrograms();
  await d.panel('menu');
  ok = await playUntilPaused(3);
  s = await breakState();
  check('B', 'a break under the Menu pauses and opens Programs', ok && s.programs, s);
  // 3. Paused on a break, Space resumes; the framed line unframes once play resumes.
  await send('Input.dispatchKeyEvent', { type: 'keyDown', key: ' ', code: 'Space', windowsVirtualKeyCode: 32 });
  await send('Input.dispatchKeyEvent', { type: 'keyUp', key: ' ', code: 'Space', windowsVirtualKeyCode: 32 });
  await sleep(400);
  const resumed = !(await paused());
  check('B', 'Space resumes from a break', resumed, await breakState());
  check('B', 'resumed, the "Paused: break" notice is gone', (await notice()) === null, await notice());
  await d.speed(0);
  // 4. Alone in its program: every day breaks; the player can still edit their way out.
  await write(0, ['break', ''].join('\n'));
  await closePrograms();
  const dA = await view('v.day');
  ok = await playUntilPaused(1);
  const dB = await view('v.day');
  check('B', 'a program of one break pauses within a day or two', ok && dB - dA <= 2, { dA, dB });
  ok = await playUntilPaused(1);
  const dC = await view('v.day');
  check('B', 'and again on resume, a day on', ok && dC > dB, { dB, dC });
  // 5. Inside a while that never ends.
  await write(0, ['while credits > 0', '  break', '  idle', ''].join('\n'));
  await closePrograms();
  ok = await playUntilPaused(3);
  s = await breakState();
  check('B', 'a break in a while body pauses, its row framed', ok && s.programs && s.framed !== null, s);
  // 6. Two tabs breaking on one day: one pause, a tab shown, the other not lost on resume.
  await write(0, ['idle', 'break', ''].join('\n'));
  await write(1, ['idle', 'break', ''].join('\n'));
  await setProcs(1, 1);
  await openPrograms('blocks');
  await d.click('[data-testid="blocks-tab-restart"]');
  await tab(1);
  await d.click('[data-testid="blocks-tab-restart"]');
  await closePrograms();
  ok = await playUntilPaused(1);
  s = await breakState();
  note('B', 'two breaks on a day', s);
  check('B', 'two tabs breaking on a day: paused on one of them, framed', ok && s.programs && (s.tab === 0 || s.tab === 1) && s.framed !== null, s);
  await shot('B-two-breaks');
  // 7. A jump never breaks.
  await d.speed(0);
  const j0 = await view('v.day');
  await d.jump(10);
  await sleep(500);
  const j1 = await view('v.day');
  check('B', 'a 10-day jump runs its 10 days over breaks', j1 - j0 === 10, { j0, j1 });
  // 8. Text mode with an unapplied draft on the breaking tab (running): the break keeps the draft.
  await write(1, ['idle', ''].join('\n'));
  await setProcs(1, 0);
  await write(0, ['idle', 'idle', 'idle', 'break', ''].join('\n'));
  await openPrograms('text');
  await tab(0);
  await d.speed(1);
  await evaluate(`(() => { const a = document.querySelector(${q(AREA)}); a.focus(); a.value = a.value + 'buy ice\\n'; a.dispatchEvent(new Event('input', { bubbles: true })); })()`);
  ok = await playUntilPaused(null);
  s = await breakState();
  const draft = await evaluate(`document.querySelector(${q(AREA)})?.value ?? null`);
  const applied = await view('v.programs[0].entries.length');
  check('B', 'a break with a Text draft open: paused, the draft kept and not applied', ok && /buy ice/.test(draft ?? '') && applied === 4, { s, draft, applied });
  await shot('B-break-draft');
  await audit('B', 'Text paused on a break with a draft');
  // 9. The setting off: a `break` still breaks; a failed load does not.
  await write(0, ['load "nope" into B', 'idle', ''].join('\n'));
  await closePrograms();
  ok = await playUntilPaused(1);
  s = await breakState();
  check('B', 'a failed load pauses with its reason in the notice', ok && /^Paused: load failed — /.test(s.notice ?? ''), s);
  await shot('B-load-failed');
  await audit('B', 'paused on a failed load');
  ok = await playUntilPaused(3, 5000);
  check('B', 'the same failed load does not break twice', !ok, await breakState());
  check('B', 'played on, its "Paused: load failed" notice is gone', (await notice()) === null, await notice());
  // Its grip's hover gives the reason (the view's `why`).
  await openPrograms('blocks');
  await tab(0);
  const g0 = (await grips('[data-testid="block-lines"]'))[0];
  check('B', "the failed load's grip says why", g0?.kind === 'failed' && /no saved program named/.test(g0.tip ?? ''), g0);
  await closePrograms();
  await d.speed(0);
  // A change to another line of its program arms it again (the ruling: until the line or its program changes).
  await write(0, ['load "nope" into B', 'idle', 'idle', ''].join('\n'));
  await closePrograms();
  ok = await playUntilPaused(3, 8000);
  check('B', 'its program edited, the failed load breaks again', ok, await breakState());
  await d.speed(0);
};

const key = async (k, code, vk, mods = 0) => {
  await send('Input.dispatchKeyEvent', { type: 'keyDown', key: k, code, windowsVirtualKeyCode: vk, modifiers: mods });
  await send('Input.dispatchKeyEvent', { type: 'keyUp', key: k, code, windowsVirtualKeyCode: vk, modifiers: mods });
};
const ctrlS = () => key('s', 'KeyS', 83, 2);
/** Types `text` over what `sel` holds, as a keyboard would (a real `input`, and a `change` on blur). */
const typeInto = async (sel, text) => {
  const ok = await evaluate(`(() => { const el = document.querySelector(${q(sel)}); if (!el) return false; el.focus(); el.select(); return true; })()`);
  if (!ok) return false;
  await send('Input.insertText', { text });
  await sleep(250);
  return true;
};
const libraryOpen = async () => {
  if ((await evaluate(`document.querySelector('[data-testid="library"]')?.dataset.open`)) !== 'true') await d.click('[data-testid="library-fold"]');
  await sleep(200);
};
const hoverCard = async (sel) => {
  await evaluate(`document.querySelector(${q(sel)}).dispatchEvent(new MouseEvent('mouseenter'))`);
  await sleep(160);
  return evaluate(`(() => { const c = document.querySelector('[data-testid="instruction-card"]'); if (!c) return null; const r = c.getBoundingClientRect(); return { card: c.dataset.card, title: c.querySelector('.card h3')?.textContent ?? null, text: c.textContent.replace(/\\s+/g, ' ').slice(0, 300), box: [Math.round(r.left), Math.round(r.top), Math.round(r.right), Math.round(r.bottom)], win: [innerWidth, innerHeight] }; })()`);
};

steps.C = async () => {
  await fresh({ procs: 4 });
  // Every tab named long: each saved to the Library by Ctrl+S in the Save-as box.
  const NAMES = ['Mining and smelting before the first launch', 'Shipments', 'Fund Humanists until rank five then stop', 'WWWWWWWWWWWWWWWWWWWWWWWW', 'x'];
  for (let i = 0; i < 5; i++) {
    await write(i, ['3x buy ice', 'idle', ''].join('\n'));
    await libraryOpen();
    await typeInto('[data-testid="loadout-name"]', NAMES[i]);
    await ctrlS();
    await sleep(400);
  }
  const lib = await view('v.library.map((l) => l.name)');
  const most = await view('v.loadout_name_max');
  check('C', 'Ctrl+S in the Save-as box saves under the typed name (cut at the longest a name takes)', JSON.stringify(lib) === JSON.stringify(NAMES.map((n) => n.slice(0, most))), lib);
  const src = await view('v.programs.map((p) => p.source)');
  check('C', 'each tab took its save as its source', JSON.stringify(src) === JSON.stringify([0, 1, 2, 3, 4]), src);
  for (const mode of ['blocks', 'text']) {
    await openPrograms(mode);
    await tab(0);
    const bar = await evaluate(`(() => { const box = (e) => { if (!e) return null; const r = e.getBoundingClientRect(); return [Math.round(r.x), Math.round(r.y), Math.round(r.right), Math.round(r.bottom)]; }; const b = document.querySelector('.te-bar'); return { bar: box(b), restart: box(b.querySelector('.te-restart')), ctl: box(b.querySelector('.prog-count-ctl')), scrollW: b.scrollWidth, clientW: b.clientWidth, win: innerWidth }; })()`);
    check('C', `${mode}: the tab row holds its long names (no sideways scroll, Restart and the control on one line, in the window)`, bar.scrollW <= bar.clientW + 1 && bar.restart && bar.ctl && Math.abs(bar.restart[1] - bar.ctl[1]) < 12 && bar.ctl[2] <= bar.win, bar);
    await shot(`C-tabs-${mode}`);
    await audit('C', `${mode} with long tab names`);
  }
  // Ctrl+S with a Blocks number box being typed in: the save holds the typed number.
  await openPrograms('blocks');
  await tab(0);
  const typed = await typeInto('[data-testid="block-lines"] li input[type="text"]', '7');
  check('C', 'a count box to type in', typed);
  await ctrlS();
  await sleep(400);
  const saved = await view('({ lib: v.library[0].entries[0].count, tab: v.programs[0].entries[0].count, unsaved: v.programs[0].unsaved })');
  check('C', 'Ctrl+S while typing a count saves the typed count, the tab left saved', saved.lib === 7 && saved.tab === 7 && !saved.unsaved, saved);
  // All instructions: every entry's hover card on screen.
  await openPrograms('text');
  const items = await evaluate(`[...document.querySelectorAll('[data-testid="instructions"] .ins-item')].map((b) => b.dataset.instruction)`);
  note('C', 'instructions', items.length);
  const off = [];
  const none = [];
  let audited = 0;
  for (let i = 0; i < items.length; i++) {
    const c = await hoverCard(`[data-testid="instructions"] .ins-item[data-instruction=${q(items[i])}]`);
    if (!c) {
      none.push(items[i]);
      continue;
    }
    if (c.box[0] < 0 || c.box[1] < 0 || c.box[2] > c.win[0] + 1 || c.box[3] > c.win[1] + 1) off.push({ item: items[i], box: c.box, win: c.win });
    if (/undefined|NaN|\[object/.test(c.text)) check('C', `card text reads: ${items[i]}`, false, c.text);
    if (i % 6 === 0) {
      const found = (await evaluate(AUDIT)) ?? [];
      audited++;
      if (found.length) check('C', `audit card of ${items[i]}`, false, found.slice(0, 5));
    }
  }
  check('C', `every instruction has a hover card (${items.length})`, none.length === 0, none);
  check('C', `every card inside the window (${audited} audited)`, off.length === 0, off.slice(0, 6));
  await shot('C-card');
  await evaluate(`document.querySelector('[data-testid="instructions"]').dispatchEvent(new MouseEvent('mouseleave'))`);
  // A hidden track typed by name shows no card; a locked focus line names its tracks.
  await write(1, ['focus industry, society', 'pick fuel cell array', ''].join('\n'));
  await openPrograms('blocks');
  await tab(1);
  const rows = await evaluate(`[...document.querySelectorAll('[data-testid="block-lines"] > li')].map((li) => li.textContent.replace(/\\s+/g, ' ').trim().slice(0, 80))`);
  note('C', 'focus and pick rows', rows);
  await shot('C-focus-pick');
  await audit('C', 'Blocks with focus and pick lines');
};

steps.D = async () => {
  await fresh({ procs: 4 });
  for (const cp of ['act2_timeline4', 'telescope_run']) {
    if (cp !== 'act2_timeline4') {
      await d.namedCheckpoint(cp);
      await d.clearModals();
      await d.speed(0);
      await d.clearModals();
    }
    if (!(await d.exists('.nav-tile[data-nav="ideologies"]'))) {
      note('D', `${cp}: no Ideologies tile`, '');
      continue;
    }
    await d.panel('ideologies');
    await sleep(300);
    await audit('D', `${cp}: Ideologies`);
    await shot(`D-${cp}`);
    // Fund each faction a few times through a program, then the tally against the scores.
    if (cp === 'act2_timeline4') {
      await d.completeResearch();
      await write(0, ['4x fund humanists', '2x fund nationalists', 'fund rationalists', ''].join('\n'));
      await setProcs(0, 2);
      await closePrograms();
      await d.jump(6);
      await sleep(400);
      note('D', 'the fund lines ran', await view('v.programs[0].results.map((x) => x ? x.kind + (x.locked ? " locked " + x.locked : "") : null)'));
      await d.panel('ideologies');
      await sleep(300);
    }
    const t = await view(`v.ideology_funding.map((f) => { const a = v.ideology.find((x) => x.axis === f.axis); return { axis: f.axis, score: Number(a.score), start: Number(f.start), change: Number(f.change), gained: Number(f.gained), losses: f.losses.map((l) => Number(l.moved)), other: Number(f.other) }; })`);
    note('D', `${cp}: tally`, t);
    const off = t.filter((f) => Math.abs(f.start + f.change - f.score) > 1e-6 || Math.abs(f.gained + f.losses.reduce((x, y) => x + y, 0) + f.other - f.change) > 1e-6);
    check('D', `${cp}: each column's rows sum to its change, start + change its score`, off.length === 0, off);
    const texts = await evaluate(`[...document.querySelectorAll('[data-testid="ideology-columns"] .ideo-col')].map((c) => c.textContent.replace(/\\s+/g, ' ').trim().slice(0, 260))`);
    note('D', `${cp}: columns`, texts);
    check('D', `${cp}: no broken figure in a column`, !texts.some((x) => /undefined|NaN|\[object/.test(x)), texts.filter((x) => /undefined|NaN|\[object/.test(x)));
    if (await d.exists('[data-testid="ideology-details-toggle"] input')) {
      await d.click('[data-testid="ideology-details-toggle"] input');
      await sleep(300);
      await audit('D', `${cp}: Ideologies, every effect shown`);
      await shot(`D-${cp}-details`);
      await d.click('[data-testid="ideology-details-toggle"] input');
    }
  }
};

steps.E = async () => {
  await fresh({ procs: 2 });
  await d.jump(30);
  await d.clearModals();
  const tiles = await evaluate(`[...document.querySelectorAll('.nav-tile')].map((t) => t.dataset.nav)`);
  const TAKEOVERS = ['programs', 'timeline', 'earth_lab', 'space', 'cortex'];
  for (const id of tiles) {
    await d.clearModals();
    try {
      await d.panel(id);
    } catch (e) {
      check('E', `open ${id}`, false, String(e).slice(0, 200));
      continue;
    }
    await sleep(350);
    const head = await evaluate(`(() => { const hs = [...document.querySelectorAll('[data-testid="panel-head"]')].filter((h) => h.getBoundingClientRect().width > 0); const h = hs[hs.length - 1]; if (!h) return null; const r = h.getBoundingClientRect(); return { n: hs.length, text: h.textContent.replace(/\\s+/g, ' ').trim().slice(0, 160), h: Math.round(r.height), chip: h.querySelector('[data-testid="panel-chip"]')?.textContent ?? null }; })()`);
    note('E', id, head);
    check('E', `${id}: a header row, its text whole`, !!head && head.text.length > 0 && !/undefined|NaN|\[object|\{[a-z_]+\}/.test(head.text), head);
    await audit('E', id);
    await shot(`E-${id}`);
    if (TAKEOVERS.includes(id)) {
      await key('Escape', 'Escape', 27);
      await sleep(250);
      check('E', `${id}: Esc closes the takeover`, !(await d.exists(`[data-takeover="${id}"]`)));
    }
  }
  // Adversaries: Active cards first.
  await d.panel('adversaries');
  const order = await evaluate(`[...document.querySelectorAll('[data-panel="adversaries"] .adv-card')].map((c) => ({ id: c.dataset.testid, status: c.querySelector('.adv-status')?.textContent ?? (c.textContent.match(/Active|Gathering|Away/) ?? [''])[0] }))`);
  note('E', 'adversaries', order);
  const firstAway = order.findIndex((c) => c.status !== 'Active');
  check('E', 'Adversaries: no Active card below one that is not', firstAway < 0 || order.slice(firstAway).every((c) => c.status !== 'Active'), order);
};

steps.F = async () => {
  await fresh({ procs: 5 });
  await write(0, ['idle', 'break', ''].join('\n'));
  await openPrograms('blocks');
  await tab(0);
  // + and − mashed: the count never leaves 0..total, both places agree at the end.
  for (let i = 0; i < 30; i++) await evaluate(`document.querySelector('[data-testid="programs-proc-${i % 3 === 2 ? 'minus' : 'plus'}"]')?.click()`);
  await sleep(400);
  const pr = await view('({ procs: v.programs.map((p) => p.processors), free: v.processors_free, total: v.processors })');
  const ctl = await evaluate(`[document.querySelector('[data-testid="programs-proc-count"]')?.textContent.replace(/\\s+/g, ' ').trim() ?? null, document.querySelector('[data-testid="proc-count"]')?.textContent.replace(/\\s+/g, ' ').trim() ?? null]`);
  check('F', 'mashed − / +: counts in range, assigned + free the total', pr.free >= 0 && pr.procs.every((n) => n >= 0) && pr.procs.reduce((a, c) => a + c, 0) + pr.free === pr.total, { pr, ctl });
  // A break mashed against Space and the speed keys: each resume plays on, each break pauses again.
  await setProcs(0, 1);
  await closePrograms();
  let pauses = 0;
  for (let i = 0; i < 4; i++) {
    if (await playUntilPaused(i === 0 ? 3 : null, 8000)) pauses++;
    for (let k = 0; k < 5; k++) await key(' ', 'Space', 32);
    await sleep(120);
  }
  const st = await breakState();
  check('F', 'a break under mashed Space: it paused each time and the page still plays', pauses === 4, { pauses, st });
  await d.speed(0);
  // A speed pressed while days are owed (the page was busy): the days it settles pass the
  // break, and that pause stands over the speed pressed.
  await write(0, ['idle', 'idle', 'idle', 'idle', 'idle', 'break', ''].join('\n'));
  await openPrograms('blocks');
  await tab(0);
  await d.click('[data-testid="blocks-tab-restart"]');
  await closePrograms();
  await d.speed(10);
  await evaluate(`(() => { const t = performance.now(); while (performance.now() - t < 900) {} document.querySelector('#speeds button[data-speed="3"]').click(); })()`);
  await sleep(600);
  const owed = await breakState();
  check('F', 'a speed pressed over owed days that pass a break: still paused on it', owed.speed === 0 && owed.notice === 'Paused: break' && owed.programs, owed);
  await d.speed(0);
  // A resize with a hover card open, then back.
  await openPrograms('text');
  const item = await evaluate(`document.querySelector('[data-testid="instructions"] .ins-item')?.dataset.instruction ?? null`);
  if (item) {
    await hoverCard(`[data-testid="instructions"] .ins-item[data-instruction=${q(item)}]`);
    const other = WIDTH >= 1920 ? 1280 : 1920;
    await send('Emulation.setDeviceMetricsOverride', { width: other, height: other >= 1920 ? 1080 : 800, deviceScaleFactor: 1, mobile: false });
    await sleep(400);
    await audit('F', `a hover card through a resize to ${other}`);
    await send('Emulation.setDeviceMetricsOverride', { width: WIDTH, height: WIDTH >= 1920 ? 1080 : 800, deviceScaleFactor: 1, mobile: false });
    await sleep(400);
    await audit('F', 'and back');
  }
  // A break on the day a run retires: Continue plays the new run, the notice gone.
  await write(0, ['break', 'retire', ''].join('\n'));
  await closePrograms();
  await d.speed(1);
  await d.waitFor(`!!window.hhDebug.screens().summary || window.hhDebug.screens().pages > 0`, 'the retirement', 15000).catch(() => {});
  const sum = await evaluate('window.hhDebug.screens()');
  note('F', 'after a retire line', { sum, notice: await notice() });
  await d.clearModals();
  await sleep(600);
  const after = { speed: await evaluate('window.hhDebug.screens().speed'), notice: await notice() };
  check('F', 'after a retirement beside a break, no stale "Paused" notice over a playing game', !(after.speed !== 0 && /^Paused/.test(after.notice ?? '')), after);
};

try {
  for (const k of ONLY) {
    if (!steps[k]) continue;
    say(`== step ${k}`);
    const t = Date.now();
    try {
      await steps[k]();
    } catch (e) {
      check(k, 'the step ran through', false, String(e?.stack ?? e).slice(0, 600));
      await shot(`${k}-error`);
    }
    check(k, 'no page errors', b.errors.length === 0, b.errors.slice(0, 5));
    b.errors.length = 0;
    say(`== step ${k} took ${Math.round((Date.now() - t) / 1000)} s`);
  }
} finally {
  const failed = results.filter((r) => !r.ok);
  writeFileSync(resolve(here, 'result.json'), JSON.stringify(results, null, 1));
  say(failed.length ? `FAILED: ${failed.length} of ${results.length}` : `all ${results.length} pass`);
  await b.close();
  process.exit(failed.length ? 1 : 0);
}
