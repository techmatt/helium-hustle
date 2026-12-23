// 446's bug hunt driver: what 426-445 added, driven through the page's own controls, the
// features against each other above all. Against a `vite preview` (HH_URL), from the repo root:
//   HH_URL=http://localhost:<port>/ HH_ONLY=ABCDEFG node experiments/results/446_bug_hunt/hunt.mjs
// HH_WIDTH (default 1280), HH_THEME (light|dark). Output (shots, result.json) goes to
// out/446_bug_hunt/hunt/<width>-<theme>/. Exit 1 on a FAIL. Steps:
//  A  a save from before 444 (made from this build's checkpoint: the track points, the chart's
//     samples and track_total cut to a tenth, revision 170) imported, loaded, reloaded, saved
//     again and restarted: its points scale once and no track loses a level; its old restart
//     point likewise
//  B  Clear and its undo (443) against the Library (the source deleted, overwritten, renamed
//     between), a `load ... into this`, a reload, a retirement, a mode switch
//  C  held back and failed loads (441, 442) inside `else if` (438), `until done:` and at 10x
//     and 200x: each breaks once, and again after a save; beside a `breakpoint` and a retirement
//  D  programs on several processors (430, 436): the tab row, Blocks, the right column and the
//     engine agree; a new run's one processor on Program A
//  E  Earth Tech (444): each source's figures against the day's change of the tracks, Fringe
//     ticked alone, the Retirement panel's line against what the gap does, Sandbox
//  F  the planner (432, 434) through a reload, a retirement and a load; Ideologies' breakdown
//     (437) summed; Uptime (445) at 0, 1, 364 to 366 and 3,398 days
//  G  every panel and takeover audited at both widths
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { launch, driver, capture, sleep, q } from '../../../web/scripts/cdp.mjs';
import { AUDIT } from '../../../web/scripts/audit.mjs';

const WIDTH = Number(process.env.HH_WIDTH ?? 1280);
const THEME = process.env.HH_THEME ?? 'light';
const ONLY = process.env.HH_ONLY ?? 'ABCDEFGH';
const here = resolve(`out/446_bug_hunt/hunt/${WIDTH}-${THEME}`);
mkdirSync(here, { recursive: true });
const url = process.env.HH_URL;
if (!url) throw new Error('HH_URL: a vite preview of a static build');
const size = (w) => ({ width: w, height: w >= 1920 ? 1080 : 800 });
const b = await launch({ ...size(WIDTH), emulate: true, profileRoot: resolve(here, 'profile'), log: true });
const { evaluate, send } = b;
const d = driver(b, { url: `${url}?dev`, settle: 700, readyMs: 40000 });

const results = [];
const str = (x) => (typeof x === 'string' ? x : JSON.stringify(x));
const say = (...a) => console.log(a.map(str).join(' '));
const check = (step, name, ok, detail = '') => {
  results.push({ step, name, ok: !!ok, detail: str(detail) });
  say(ok ? 'PASS' : 'FAIL', `${step}:`, name, ok ? str(detail).slice(0, 200) : detail);
};
const note = (step, name, detail) => say('NOTE', `${step}:`, name, detail);
let shotN = 0;
const shot = async (name) => capture(b, resolve(here, `${String(++shotN).padStart(2, '0')}-${name}.png`)).catch((e) => say('shot failed', name, String(e)));
const audit = async (step, where) => {
  const found = (await evaluate(AUDIT)) ?? [];
  check(step, `audit ${where}`, found.length === 0, found.slice(0, 8));
};
await send('Page.addScriptToEvaluateOnNewDocument', { source: `try { localStorage.setItem('hh.theme', ${q(THEME)}); } catch {}` });
await send('Page.setInterceptFileChooserDialog', { enabled: true });

const AREA = '[data-testid="text-editor-area"]';
const view = (expr) => evaluate(`(() => { const v = window.hhDebug.view(); return ${expr}; })()`);
const screens = () => evaluate('window.hhDebug.screens()');
const notice = () => evaluate(`document.getElementById('notice')?.textContent?.replace(/\\s*×\\s*$/, '') ?? null`);
const openPrograms = async (mode) => {
  await d.panel('programs');
  if (mode) {
    await d.click(`[data-testid="mode-${mode}"]`);
    await sleep(400);
  }
};
const closePrograms = async () => {
  if (await d.exists('[data-takeover="programs"]')) await d.click('.nav-tile[data-nav="programs"]');
  await sleep(300);
};
const tab = async (i) => {
  await evaluate(`document.querySelector('[data-testid="text-editor-tab-${i}"], [data-testid="blocks-tab-${i}"]').click()`);
  await sleep(300);
};
/** Program `i`'s whole text typed, paused: it applies itself. */
const write = async (i, text) => {
  await openPrograms('text');
  await tab(i);
  await evaluate(`(() => { const a = document.querySelector(${q(AREA)}); a.focus(); a.value = ${q(text)}; a.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertText' })); })()`);
  await sleep(700);
  if (await evaluate(`(() => { const x = document.querySelector('[data-testid="text-editor-apply"]'); return !!x && !x.disabled; })()`)) await d.click('[data-testid="text-editor-apply"]');
  await sleep(300);
};
const setProcs = async (i, n) => {
  await openPrograms();
  await tab(i);
  for (let k = 0; k < 12; k++) {
    const now = await view(`v.programs[${i}].processors`);
    if (now === n) return;
    await evaluate(`document.querySelector('[data-testid="programs-proc-${now < n ? 'plus' : 'minus'}"]')?.click()`);
    await sleep(120);
  }
};
const ctrl = async (letter, command) => {
  const key = { modifiers: 2, key: letter, code: `Key${letter.toUpperCase()}`, windowsVirtualKeyCode: letter.toUpperCase().charCodeAt(0) };
  await send('Input.dispatchKeyEvent', { type: 'rawKeyDown', ...key, commands: [command] });
  await send('Input.dispatchKeyEvent', { type: 'keyUp', ...key });
  await sleep(500);
};
const undo = () => ctrl('z', 'undo');
/** Act 2's timeline-4 checkpoint (one processor; `telescope_run`, Act 1's end, has three), paused, cheats on, every programming unlock. */
const fresh = async ({ checkpoint = 'act2_timeline4' } = {}) => {
  await d.load();
  await d.autoStory();
  await d.clearModals();
  await d.setCheats(true);
  await d.namedCheckpoint(checkpoint);
  await d.clearModals();
  await d.speed(0);
  await d.clearModals();
  await sleep(300);
  await d.cheat({ kind: 'programming_unlocks' });
  await d.grant('credits', 200000);
  await evaluate(`document.querySelector('#notice button')?.click()`);
  await d.autoStory();
};
const text = () => evaluate(`document.querySelector(${q(AREA)})?.value.trim() ?? null`);
/** Tab `i` as the player and the engine have it. */
const tabState = (i) =>
  evaluate(`(() => { const p = window.hhDebug.view().programs[${i}]; const t = document.querySelector('[data-testid="text-editor-tab-${i}"], [data-testid="blocks-tab-${i}"]');
    return { label: (t?.textContent ?? '').replace(/⚙.*/, '').replace('● ', '').trim(), lines: p.entries.length, unsaved: p.unsaved, source: p.source, undo: p.undo_clear }; })()`);
const library = () => view('v.library.map((l) => l.name)');
const saveAs = async (name) => {
  if ((await evaluate(`document.querySelector('[data-testid="library"]')?.dataset.open`)) !== 'true') await d.click('[data-testid="library-fold"]');
  await sleep(150);
  await d.setValue('#loadout-name', name);
  await sleep(150);
  await d.click('[data-testid="loadout-save-new"]');
  await sleep(300);
  return (await library()).indexOf(name);
};
const rowMenu = async (slot, item) => {
  await d.click(`[data-testid="loadout-menu-${slot}"]`);
  await sleep(150);
  await d.click(`[data-testid="loadout-${item}-${slot}"]`);
  await sleep(300);
};
const playUntilPaused = async (at, ms = 12000) => {
  if (at) await d.speed(at);
  for (const end = Date.now() + ms; Date.now() < end; ) {
    await sleep(120);
    if ((await screens()).speed === 0) {
      await sleep(400);
      return true;
    }
  }
  return false;
};
const steps = {};

steps.A = async () => {
  await fresh();
  await d.jump(400);
  await d.clearModals();
  await d.speed(0);
  await sleep(800);
  // The game as this build holds it, then the same game as the build before 444 held it.
  const made = await evaluate(`(() => {
    const s = JSON.parse(localStorage.getItem('hh.save'));
    const old = (x) => { const g = JSON.parse(x);
      const cut = (v) => String(+(Number(v) / 10).toFixed(6));
      const e = g.saga.timeline?.earth_tech?.tracks ?? {};
      for (const k of Object.keys(e)) e[k] = cut(e[k]);
      const samples = (c) => { for (const p of c?.samples ?? []) if (p.earth_tech !== undefined) p.earth_tech = cut(p.earth_tech); };
      samples(g.saga.timeline?.chronicle);
      for (const h of g.saga.history ?? []) samples(h.chronicle);
      g.config.modules.earth_tech.params.track_total = '100000';
      return JSON.stringify(g); };
    const state = old(s.state);
    const g = JSON.parse(state);
    const point = { state, actions: 0, tick: g.tick, seed: s.seed, run: g.career.run_number, ended: g.saga.ended ?? 0, timeline: true, revision: 170, configHash: 'old', when: 'old point', seenPopups: s.seenPopups ?? [], seenScenes: s.seenScenes ?? [] };
    const save = { ...s, state, revision: 170, configHash: 'old', actions: Array.isArray(s.actions) ? s.actions : [] };
    window.__file = JSON.stringify({ format: 'hh-save/1', meta: { id: 'x', kind: 'named', name: 'Before 444', at: Date.now(), revision: 170, configHash: 'old', when: 'old', size: 1, mark: '' }, body: { save, points: { run: point, timeline: point } } });
    return { keys: Object.keys(g.config.modules.earth_tech.params).length, tracks: g.saga.timeline.earth_tech.tracks };
  })()`);
  note('A', 'the old save', made);
  const tracks = () => view(`v.earth_tech.tracks.map((t) => [t.id, Math.round(Number(t.points)), t.level])`);
  const was = await tracks();
  await d.menuTab('saves');
  await d.click('[data-testid="import-save"]');
  await evaluate(`(() => { const i = document.querySelector('[data-testid="file-input"]'); const dt = new DataTransfer(); dt.items.add(new File([window.__file], 's.json', { type: 'application/json' })); i.files = dt.files; i.dispatchEvent(new Event('change', { bubbles: true })); })()`);
  await sleep(1500);
  const loadRow = async () => {
    await evaluate(`(() => { const li = [...document.querySelectorAll('[data-testid="saves"] li')].find((x) => x.textContent.includes('Before 444')); window.__stale = true; li.querySelector('[data-testid="save-load"]').click(); })()`);
    await d.waitFor(`!window.__stale && !!document.querySelector('.nav-tile')`, 'the load', 20000);
    await sleep(1200);
    await d.clearModals();
  };
  await loadRow();
  const near = (x, y) => x.every(([id, p, l], i) => id === y[i][0] && Math.abs(p - y[i][1]) <= 1 && l === y[i][2]);
  const loaded = await tracks();
  check('A', 'an old save loads with its points ×10, its levels kept', near(loaded, was), { was, loaded });
  await d.load();
  check('A', 'a reload scales nothing more', near(await tracks(), was), await tracks());
  await d.menuTab('saves');
  await sleep(300);
  await evaluate(`window.__stale = true`);
  await d.click('[data-testid="restart-run"]');
  await d.waitFor(`!window.__stale && !!document.querySelector('.nav-tile')`, 'the restart', 20000);
  await sleep(1200);
  check('A', 'its old restart point scales too', near(await tracks(), was), { now: await tracks(), notice: await notice() });
  await d.jump(5);
  await d.clearModals();
  const on = await tracks();
  check('A', 'it plays on, no level lost', on.every(([, p, l], i) => p >= was[i][1] && l >= was[i][2]), on);
  await d.panel('timeline');
  await sleep(400);
  await audit('A', 'the Timeline view of an old save');
  await shot('A-timeline');
};

steps.B = async () => {
  await fresh();
  await write(1, '7x idle');
  const at = await saveAs('Bee');
  check('B', 'saved', (await tabState(1)).source === at, await tabState(1));
  // The source deleted between the clear and its undo.
  await d.click('[data-testid="text-editor-tab-clear"]');
  await sleep(400);
  await rowMenu(at, 'delete');
  await evaluate(`document.querySelector(${q(AREA)}).focus()`);
  await undo();
  let s = await tabState(1);
  check('B', 'cleared, its source deleted, undone: the lines back, no source', s.lines === 1 && s.source === null && s.label === 'Program B', s);
  // Overwritten between.
  const again = await saveAs('Bee');
  await d.click('[data-testid="text-editor-tab-clear"]');
  await sleep(400);
  await tab(2);
  await write(2, '3x idle\nidle');
  await saveAs('Bee');
  await tab(1);
  await evaluate(`document.querySelector(${q(AREA)}).focus()`);
  await undo();
  s = await tabState(1);
  note('B', 'cleared, its source overwritten from C, undone', { ...s, text: await text() });
  check('B', 'the lines back', s.lines === 1 && (await text()) === '7x idle', { s, text: await text() });
  // Renamed between, another slot deleted.
  await d.click(`[data-testid="loadout-load-${again}"]`);
  await sleep(400);
  await d.click('[data-testid="text-editor-tab-clear"]');
  await sleep(300);
  // Mode switch, then a reload, then the undo in Blocks.
  await openPrograms('blocks');
  await sleep(300);
  await d.load();
  await d.autoStory();
  await openPrograms('blocks');
  await tab(1);
  await undo();
  s = await tabState(1);
  check('B', 'cleared in Text, the page reloaded, undone in Blocks: lines and source back', s.lines === 2 && s.source !== null && !s.unsaved, s);
  // A clear, a load line into this tab of another, then Ctrl+Z: nothing to undo.
  await d.click('[data-testid="blocks-tab-clear"]');
  await sleep(300);
  await write(0, 'load "Bee" into B\nidle');
  await setProcs(0, 1);
  await d.jump(2);
  await d.clearModals();
  await openPrograms('blocks');
  await tab(1);
  s = await tabState(1);
  check('B', 'a load line fills the cleared tab, its clears dropped', s.lines === 2 && s.undo === null, s);
  await undo();
  check('B', 'Ctrl+Z then changes nothing', (await tabState(1)).lines === 2, await tabState(1));
  // Clear, retire: the new run's tab has nothing to undo.
  await d.click('[data-testid="blocks-tab-clear"]');
  await sleep(300);
  await write(0, 'retire');
  await closePrograms();
  await d.speed(1);
  await d.waitFor(`window.hhDebug.screens().summary`, 'the retirement', 15000);
  await sleep(700);
  await shot('B-summary');
  await audit('B', 'the run summary');
  await d.clearModals();
  await d.speed(0);
  await openPrograms('text');
  await tab(1);
  await evaluate(`document.querySelector(${q(AREA)}).focus()`);
  await undo();
  s = await tabState(1);
  check('B', "a new run's tab: empty, nothing to undo", s.lines === 0 && s.undo === null, s);
};

steps.C = async () => {
  await fresh({ checkpoint: 'telescope_run' });
  await write(0, '');
  await setProcs(1, 0);
  await write(1, 'idle');
  await saveAs('Bee');
  await write(1, 'idle\n2x idle');
  await setProcs(0, 1);
  const forms = {
    'an else if': 'if credits < 0\n  idle\nelse if credits > 0\n  load "Bee" into B\nelse\n  idle\nidle',
    'an until done': 'until done:\n  load "Bee" into B\nidle',
    braces: 'load {idle; idle} into B\nidle',
  };
  const count = async (ms) => {
    // The breaks in `ms` of play, each resumed at once.
    let n = 0;
    for (const end = Date.now() + ms; Date.now() < end; await sleep(60)) {
      if ((await screens()).speed === 0) {
        n++;
        await evaluate(`document.querySelector('#speeds button[data-speed="10"]').click()`);
      }
    }
    return n;
  };
  for (const [name, code] of Object.entries(forms)) {
    await write(0, code);
    await closePrograms();
    const first = await playUntilPaused(10);
    const n = await notice();
    const where = await evaluate(`({ tab: Number(document.querySelector('[data-testid="block-editor"], [data-testid="text-editor"]')?.dataset.program ?? -1) })`);
    check('C', `${name}: a held back load pauses at 10x on Program A`, first && /Program B has unsaved edits/.test(n ?? '') && where.tab === 0, { first, n, where });
    await evaluate(`document.querySelector('#speeds button[data-speed="10"]').click()`);
    const more = await count(3000);
    check('C', `${name}: and only once`, more === 0, more);
    await d.speed(0);
  }
  await shot('C-held');
  // Saved, and edited again: it breaks again.
  await openPrograms('text');
  await tab(1);
  await saveAs('Bee');
  await write(1, 'idle\n4x idle');
  await closePrograms();
  check('C', 'saved and edited again: it breaks again', await playUntilPaused(10, 6000), await notice());
  // `this`, its own tab edited since: held by itself.
  await write(2, 'load "Bee" into this\nidle');
  await write(0, 'idle');
  await setProcs(2, 1);
  await closePrograms();
  const own = await playUntilPaused(3, 8000);
  note('C', 'this', { own, at: await view('v.programs.map((p) => [p.processors, p.entry, p.unsaved, p.entries.length, p.results[0]?.kind ?? null])') });
  check('C', 'a load into this, its own tab unsaved: held, Program C named', own && /Program C has unsaved edits/.test((await notice()) ?? ''), await notice());
  // A failing load and a `breakpoint` on one day, two tabs; the load's reason wins, the break the next pass.
  await write(2, '');
  await write(1, 'breakpoint\nidle');
  await setProcs(1, 1);
  await write(0, 'load "Nope" into D\nidle');
  await closePrograms();
  const f1 = await playUntilPaused(1, 8000);
  const n1 = await notice();
  const f2 = await playUntilPaused(1, 8000);
  const n2 = await notice();
  check('C', 'a failed load beside a break: the load first, then the break', f1 && f2 && /load failed/.test(n1 ?? '') && n2 === 'Paused: breakpoint', { n1, n2 });
};

steps.D = async () => {
  await fresh();
  const line = await view('({ procs: v.programs.map((p) => p.processors), free: v.processors_free })');
  check('D', "a new run's processor stands on Program A", line.procs[0] >= 1 && line.procs.slice(1).every((x) => x === 0), line);
  await fresh({ checkpoint: 'telescope_run' });
  await setProcs(1, 0);
  await write(0, 'LIMIT = 2\n\nSET LIMIT = 1\nif credits > 10\n  LIMIT x sell cloud compute\nelse if credits > 5\n  idle\nelse\n  idle\nbuild solar panel up to 3\nbuy ice');
  await setProcs(0, 3);
  await openPrograms('blocks');
  for (let day = 0; day < 9; day++) {
    await d.jump(1);
    await sleep(120);
    const st = await evaluate(`(() => { const p = window.hhDebug.view().programs[0]; const li = [...document.querySelectorAll('[data-testid="block-lines"] li.line')]; return { entry: p.entry, results: p.results.map((x) => x && [x.kind, x.ran ?? null]), current: li.findIndex((x) => x.classList.contains('current')), n: li.length, entries: p.entries.length }; })()`);
    note('D', `day ${day + 1}`, st);
    if (st.n !== st.entries) check('D', 'a row a line', false, st);
  }
  await shot('D-blocks');
  await audit('D', 'Blocks with a chain on three processors');
  await openPrograms('text');
  await audit('D', 'Text with a chain on three processors');
  await shot('D-text');
};

steps.E = async () => {
  await fresh();
  await d.completeResearch();
  await d.jump(30);
  await d.clearModals();
  const pts = () => view('Object.fromEntries(v.earth_tech.tracks.map((t) => [t.id, [Number(t.points), Number(t.rate)]]))');
  const tick = async (want) => {
    await d.panel('earth_lab');
    const open = await view('v.earth_tech.tracks.filter((t) => !t.locked && !t.hidden).map((t) => [t.id, t.ticked])');
    for (const [id, on] of open) if (on !== want.includes(id)) await d.click(`[data-testid="et-emblem-${id}"]`);
    await sleep(250);
    return view('v.earth_tech.checked');
  };
  for (const want of [[], ['fringe'], ['industry', 'fringe']]) {
    const got = await tick(want);
    check('E', `ticked ${want.join(' and ') || 'none'}`, got.join() === want.join(), got);
    const et = await view('({ focus: v.earth_tech.focus, share: v.earth_tech.focus_share, passive: v.earth_tech.passive, own: v.earth_tech.own_sources, gap: v.earth_tech.gap, total: v.earth_tech.tracks.reduce((a, t) => a + Number(t.from_passive) + Number(t.from_focus), 0) })');
    const sum = et.own.reduce((a, x) => a + Number(x.per_day), 0);
    check('E', `${want.join('+') || 'none'}: the sources add up to the tracks' own`, Math.abs(sum - et.total) < 0.001, { sum, total: et.total, share: et.share });
    const before = await pts();
    await d.jump(1);
    const after = await pts();
    const off = Object.keys(before).filter((k) => Math.abs(after[k][0] - before[k][0] - before[k][1]) > 0.01);
    check('E', `${want.join('+') || 'none'}: each track moved by its shown rate`, off.length === 0, off.map((k) => [k, before[k], after[k]]));
    await shot(`E-${want.join('-') || 'none'}`);
    await audit('E', `Earth Tech, ${want.join('+') || 'none'} ticked`);
    // The Retirement panel's line against the gap itself.
    if (await d.exists('[data-takeover="earth_lab"]')) await d.click('.nav-tile[data-nav="earth_lab"]');
    await d.panel('retirement');
    await sleep(250);
    note('E', 'the panel says', { line: await d.text('[data-testid="gap-research"]'), gap: et.gap });
    if (want.length === 1) await shot('E-retirement');
  }
  const before = await pts();
  await write(0, 'retire');
  await setProcs(0, 1);
  await closePrograms();
  const day0 = await view('v.saga.timeline.day');
  await d.speed(1);
  await d.waitFor(`window.hhDebug.screens().summary`, 'the retirement', 15000);
  const after = await pts();
  const days = (await view('v.saga.timeline.day')) - day0;
  const grew = Object.fromEntries(Object.keys(before).map((k) => [k, ((after[k][0] - before[k][0]) / days).toFixed(3) + ' a day, was ' + before[k][1].toFixed(3)]));
  note('E', `the gap: ${days} days, industry and fringe ticked`, grew);
  await d.clearModals();
  await d.speed(0);
};

steps.F = async () => {
  await fresh();
  // Uptime: the bar, its hover, the Retirement panel, Stats.
  const uptime = async () => ({
    day: await view('v.day'),
    bar: await d.text('[data-testid="uptime"] .uptime-full'),
    tip: await evaluate(`document.querySelector('[data-testid="status-when"]').dataset.tip`),
    cut: await evaluate(`(() => { const e = document.querySelector('[data-testid="status-when"]'); return e.scrollWidth > e.clientWidth; })()`),
  });
  const want = { 0: '0 days', 1: '1 day', 364: '364 days', 365: '1 year', 366: '1 year, 1 day', 3398: '9 years, 113 days' };
  for (const [day, words] of Object.entries(want)) {
    for (let k = 0; k < 100; k++) {
      const now = await view('v.day');
      if (now >= Number(day)) break;
      // 50 at most: past day 2,000 boredom reaches its cap inside 200, and the run ends.
      await d.heldJump(Math.min(50, Number(day) - now));
      await d.clearModals();
      if ((await view('v.day')) === now) {
        note('F', `a jump played no day at day ${now}`, { notice: await notice(), screens: await screens(), boredom: await d.text('[data-testid="status-boredom"]').catch(() => null) });
        break;
      }
    }
    const u = await uptime();
    check('F', `uptime at day ${day}`, u.day === Number(day) && u.bar === words && !u.cut, u);
  }
  await d.panel('retirement');
  await sleep(250);
  await shot('F-uptime-retirement');
  await audit('F', 'Retirement at 3,398 days');
  await d.panel('stats');
  await sleep(250);
  await audit('F', 'Stats at 3,398 days');
  // The planner: a plan, a reload, and through a retirement.
  await d.panel('cortex');
  await sleep(300);
  await evaluate(`document.getElementById('cortex-planner').checked || document.getElementById('cortex-planner').click()`);
  await sleep(200);
  const real = await view('JSON.stringify(v.cortex.nodes.map((n) => [n.id, n.rank]))');
  await evaluate(`document.querySelector('[data-node="logic-root"] g').dispatchEvent(new MouseEvent('click', { bubbles: true }))`);
  await sleep(200);
  note('F', 'the plan', await d.text('[data-testid="cortex-plan"]'));
  check('F', 'a plan changes no real talent', (await view('JSON.stringify(v.cortex.nodes.map((n) => [n.id, n.rank]))')) === real);
  await audit('F', 'the planner');
  await shot('F-planner');
  await d.click('.nav-tile[data-nav="cortex"]');
  await write(0, 'retire');
  await setProcs(0, 1);
  await closePrograms();
  await d.speed(1);
  await d.waitFor(`window.hhDebug.screens().summary`, 'the retirement', 15000);
  await sleep(500);
  await shot('F-summary');
  await audit('F', 'the summary of a nine-year run');
  await d.clearModals();
  await d.speed(0);
  await d.panel('cortex');
  await sleep(300);
  check('F', 'the planner is off after time ran elsewhere', !(await evaluate(`document.getElementById('cortex-planner').checked`)));
  await d.click('.nav-tile[data-nav="cortex"]');
  // Ideologies: every row shown sums to the change.
  await d.completeResearch();
  await write(0, 'fund humanists\n2x fund nationalists\nfund rationalists up to rank 1');
  await setProcs(0, 2);
  await closePrograms();
  await d.jump(9);
  await d.clearModals();
  await d.panel('ideologies');
  if (!(await evaluate(`document.querySelector('[data-testid="ideology-details-toggle"] input').checked`))) await d.click('[data-testid="ideology-details-toggle"] input');
  await sleep(300);
  const t = await view(`v.ideology_funding.map((f) => ({ axis: f.axis, change: Number(f.change), sum: Number(f.gained) + f.losses.reduce((x, y) => x + Number(y.moved), 0) + Number(f.other) }))`);
  check('F', "Ideologies: each faction's rows add up to its change", t.every((x) => Math.abs(x.change - x.sum) < 1e-5), t);
  await audit('F', 'Ideologies with the breakdown');
  await shot('F-ideologies');
};

steps.G = async () => {
  // A ship's line paid in full beside one that isn't: its figures fit their bar.
  await fresh();
  await d.panel('projects');
  await sleep(300);
  const lines = await evaluate(`(() => { const rows = [...document.querySelectorAll('.card.project.compact .proj-row')].filter((r) => / 1,260$/.test(r.querySelector('.bar-label').textContent));
    for (const r of rows) { r.querySelector('.bar-label').textContent = '1,260 / 1,260'; const c = r.querySelector('.proj-rate'); c.className = 'proj-rate proj-funded ok'; c.textContent = '\u2713 Funded'; r.querySelector('.fill').style.width = '100%'; }
    return rows.length; })()`);
  check('G', 'a funded ship line on the page', lines > 0, lines);
  await audit('G', 'a funded ship line');
  for (const cp of ['act2_timeline4', 'telescope_run']) {
    await fresh({ checkpoint: cp });
    await d.heldJump(40);
    await d.clearModals();
    await d.speed(0);
    const tiles = await evaluate(`[...document.querySelectorAll('.nav-tile')].map((t) => t.dataset.nav)`);
    for (const id of tiles) {
      await d.clearModals();
      await d.panel(id);
      await sleep(300);
      await audit('G', `${cp}: ${id}`);
      await shot(`G-${cp}-${id}`);
      const other = WIDTH >= 1920 ? 1280 : 1920;
      await send('Emulation.setDeviceMetricsOverride', { ...size(other), deviceScaleFactor: 1, mobile: false });
      await sleep(250);
      await audit('G', `${cp}: ${id} at ${other}`);
      await send('Emulation.setDeviceMetricsOverride', { ...size(WIDTH), deviceScaleFactor: 1, mobile: false });
      await sleep(150);
      if (await d.exists(`[data-takeover="${id}"]`)) await d.click(`.nav-tile[data-nav="${id}"]`);
    }
  }
};

steps.H = async () => {
  // What round 1 found and fixed, as the player meets it.
  await fresh();
  const press = async (key, code) => {
    const k = { key, code, windowsVirtualKeyCode: key.toUpperCase().charCodeAt(0), text: key };
    await send('Input.dispatchKeyEvent', { type: 'keyDown', ...k });
    await send('Input.dispatchKeyEvent', { type: 'keyUp', ...k });
    await sleep(300);
  };
  const mouse = async (sel) => {
    const at = await evaluate(`(() => { const r = document.querySelector(${q(sel)}).getBoundingClientRect(); return { x: r.x + r.width / 2, y: r.y + r.height / 2 }; })()`);
    for (const type of ['mousePressed', 'mouseReleased']) await send('Input.dispatchMouseEvent', { type, ...at, button: 'left', clickCount: 1 });
    await sleep(300);
  };
  const speed = async () => (await screens()).speed;
  // Space after a click on a checkbox pauses, and leaves the box ticked.
  await d.panel('cortex');
  await sleep(300);
  await d.speed(1);
  const box = `document.getElementById('cortex-planner')`;
  await mouse('#cortex-planner');
  const ticked = await evaluate(`${box}.checked`);
  await press(' ', 'Space');
  check('H', 'Planner mode ticked by a click, then Space: paused, still ticked', ticked && (await speed()) === 0 && (await evaluate(`${box}.checked`)), { ticked, speed: await speed() });
  await press('2', 'Digit2');
  check('H', 'and the speed keys work', (await speed()) === 3, await speed());
  await d.speed(0);
  await evaluate(`${box}.click()`);
  // A list picked from with the pointer: the speed keys drive the game, not the list.
  await d.menuTab('settings');
  await sleep(200);
  await evaluate(`(() => { const x = document.querySelector('[data-testid="speed-after-retirement"]'); x.focus(); x.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true })); x.value = 'keep'; x.dispatchEvent(new Event('change', { bubbles: true })); })()`);
  await press('1', 'Digit1');
  const kept = await evaluate(`document.querySelector('[data-testid="speed-after-retirement"]').value`);
  check('H', 'Speed after retirement picked, then 1: the game plays, the choice stays', kept === 'keep' && (await speed()) === 1, { kept, speed: await speed() });
  await d.speed(0);
  await d.panel('cortex');
  await sleep(300);
  await d.click('.nav-tile[data-nav="cortex"]');
  await fresh({ checkpoint: 'telescope_run' });
  await write(1, '');
  // A `set speed` on a `breakpoint`'s day: Space resumes at it.
  await write(0, 'breakpoint\nset speed 10x\n5x idle');
  await setProcs(0, 1);
  await closePrograms();
  await playUntilPaused(1);
  const n = await notice();
  await press(' ', 'Space');
  check('H', "a break on a set speed's day: the game resumes at that speed", n === 'Paused: breakpoint' && (await speed()) === 10, { n, speed: await speed() });
  await d.speed(0);
  // Program A's `set speed`, then Program B loads over A the same day.
  await write(0, 'idle');
  await saveAs('Next');
  await write(0, 'set speed 3x\nidle');
  await saveAs('Asks');
  await write(1, 'load "Next" into A\n9x idle');
  await setProcs(1, 1);
  for (const i of [0, 1]) {
    await tab(i);
    await d.click('[data-testid="text-editor-tab-restart"]');
  }
  await closePrograms();
  await d.speed(1);
  await sleep(2500);
  check('H', "a tab's set speed holds though a later tab loads over it that day", (await speed()) === 3, await speed());
  await d.speed(0);
  // The same with a `breakpoint`: paused, no row framed.
  await write(1, '9x idle');
  await write(0, 'breakpoint\nidle');
  await saveAs('Breaks');
  await write(1, 'load "Next" into A\n9x idle');
  for (const i of [0, 1]) {
    await tab(i);
    await d.click('[data-testid="text-editor-tab-restart"]');
  }
  await closePrograms();
  await playUntilPaused(1);
  const framed = await evaluate(`document.querySelectorAll('.te-break, [data-load-break]').length`);
  check('H', 'a break whose tab was loaded over pauses and frames no row', (await notice()) === 'Paused: breakpoint' && framed === 0, { n: await notice(), framed });
  await write(1, '');
  // A number half typed in A's line when B breaks: A's, and the tab moves to B.
  await write(0, '2x idle');
  await write(1, '3x idle\nbreakpoint\n3x idle');
  await d.click('[data-testid="text-editor-tab-restart"]');
  await openPrograms('blocks');
  await tab(0);
  await d.speed(1);
  await sleep(400);
  await evaluate(`(() => { const x = document.querySelector('[data-testid="block-lines"] li input'); x.focus(); x.select(); })()`);
  await send('Input.insertText', { text: '50' });
  for (let k = 0; k < 80 && (await screens()).speed !== 0; k++) await sleep(100);
  await sleep(500);
  const counts = await view('v.programs.slice(0, 2).map((p) => p.entries[0]?.count ?? null)');
  const on = await evaluate(`Number(document.querySelector('[data-testid="block-editor"]')?.dataset.program ?? -1)`);
  check('H', "a number half typed as another tab breaks is its own line's", counts.join() === '50,3' && on === 1 && (await notice()) === 'Paused: breakpoint', { counts, on, notice: await notice() });
  await write(1, '');
  // A Fund line at its rank: green in Blocks, its hover with the variable's name nowhere wrong.
  await write(0, 'fund humanists up to rank -5\nidle');
  await openPrograms('blocks');
  await tab(0);
  await d.jump(1);
  await sleep(300);
  const tint = await evaluate(`(() => { const li = document.querySelector('[data-testid="block-lines"] li[data-target-met]'); return li ? [...li.querySelectorAll('.line-main, .line-name')].map((e) => getComputedStyle(e).backgroundColor) : null; })()`);
  check('H', 'a Fund line at its rank has its light green', !!tint && tint.some((c) => c !== 'rgba(0, 0, 0, 0)'), tint);
  await shot('H-fund-met');
  await fresh();
  // Text: cleared, retired, another program written; undone twice the tab holds what it says.
  await openPrograms('text');
  await write(1, 'idle\n4x idle');
  await d.click('[data-testid="text-editor-tab-clear"]').catch(() => d.click('[data-testid="blocks-tab-clear"]'));
  await sleep(300);
  await d.panel('retirement');
  await evaluate(`[...document.querySelectorAll('button')].find((x) => /^Retire Now/.test(x.textContent.trim()))?.click()`);
  await sleep(300);
  await evaluate(`[...document.querySelectorAll('button')].find((x) => /^Yes, retire/.test(x.textContent.trim()))?.click()`);
  await sleep(600);
  check('H', 'retired', (await screens()).summary, await screens());
  await d.clearModals();
  await d.speed(0);
  await openPrograms('text');
  await tab(1);
  await evaluate(`document.querySelector(${q(AREA)}).focus()`);
  await send('Input.insertText', { text: '7x idle' });
  await sleep(900);
  await undo();
  await undo();
  await sleep(900);
  const shown = await text();
  const held = await view(`v.programs[1].entries.map((e) => e.count + 'x ' + e.command).join('|')`);
  const says = shown === '' ? '' : shown.split('\n').map((l) => (/x /.test(l) ? l : `1x ${l}`)).join('|');
  check('H', 'undone past a new run, the tab holds what its text says', says === held, { shown, held });};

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
  b.close();
  process.exit(failed.length ? 1 : 0);
}
