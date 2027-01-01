// 656's hunt over 639-655, against a `vite preview` (HH_URL), a step a browser:
//   A   a `load` line that broke (645): fixed by importing the missing program, the page's other probes of the engine
//       and other saves opened meanwhile, the line deleted and brought back, the tab cleared and its clear undone,
//       Restart, a reload, a hand retirement, two tabs on one day; the notice, the frame and what runs after each
//   B   the Retirement page (643, 650): what it promises against the run that begins, at odd moments
//   C   Launch Pads (644, 650, 651): colors, charts and cargo with and without Market Awareness, past 100%, on a run's
//       first days, in a game with no history kept
//   D   the Variables panel and the Adversaries cards (653, 655) at odd sizes, both themes
//   E   641's `else` lined up under real keys, undone and redone
//   F   more breaks (645): a line in `until done:`, `while` and `if` and under a repeat, a second break on the same line, the
//       program renamed to the name it asks for, the line turned into `retire`, days jumped, resumed unfixed
// Run from web/: HH_URL=http://localhost:<port>/ node ../experiments/results/656_bug_hunt/hunt.mjs <step>
// Output: out/656_bug_hunt/hunt/. One to three minutes a step.
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, q, sleep } from '../../../web/scripts/cdp.mjs';
import { AUDIT } from '../../../web/scripts/audit.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const out = resolve(here, '../../../out/656_bug_hunt/hunt');
mkdirSync(out, { recursive: true });
const STEP = process.argv[2] ?? '';
let failures = 0;
const say = (s) => console.log(`${STEP}: ${s}`);
const check = (ok, what, got = '') => {
  say(`${ok ? 'ok  ' : 'FAIL'} ${what}${got === '' || ok ? '' : ` (${typeof got === 'string' ? got : JSON.stringify(got)})`}`);
  if (!ok) failures++;
};
const T = (id) => `[data-testid="${id}"]`;
const PORTS = { A: 9300, B: 9500, C: 9700, D: 9900, E: 10100, F: 10300 };
if (!(STEP in PORTS)) throw new Error(`a step: ${Object.keys(PORTS).join(' ')}`);
const b = await launch({ width: 1400, height: 950, emulate: true, profileRoot: resolve(out, `profile-${STEP}`), portBase: PORTS[STEP] });
const d = driver(b, { url: pageUrl('hunt'), settle: 500, readyMs: 30000 });
const { evaluate, send } = b;
const act = (action) => evaluate(`window.hhDebug.act(${JSON.stringify(action)})`);
const view = (x = 'v') => evaluate(`(() => { const v = window.hhDebug.view(); return ${x}; })()`);
const shot = (name) => capture(b, resolve(out, `${STEP}-${name}.png`));
const size = (w, h) => send('Emulation.setDeviceMetricsOverride', { width: w, height: h, deviceScaleFactor: 1, mobile: false });
const text = (sel) => evaluate(`document.querySelector(${q(sel)})?.innerText.replace(/\\s+/g, ' ').trim() ?? null`);
const audit = async (where) => {
  const found = (await evaluate(AUDIT)).filter((x) => x.kind !== 'assets');
  check(found.length === 0, `${where}: no audit finding`, found.slice(0, 6));
};
const midAct2 = async () => {
  await d.load();
  await d.namedCheckpoint('mid_act2');
  await d.clearModals();
  await d.speed(0);
};

// ---- A
const FIXED = 'Fixed: this line runs again when you resume.';
const missing = (name) => `Paused: load failed — no saved program named "${name}".`;
const broken = () =>
  evaluate(`(() => {
    const v = window.hhDebug.view();
    const a = v.programs[0];
    return { speed: window.hhDebug.screens().speed, day: v.day, notice: document.getElementById('notice')?.textContent?.replace(/\\s*×\\s*$/, '') ?? null,
      entry: a.entry, broke: a.broke ?? null, ran: a.outcomes.map((o, i) => (o ? i : -1)).filter((i) => i >= 0), c: v.programs[2].entries.length,
      framed: document.querySelector('[data-load-break]')?.dataset.line ?? null };
  })()`);
const mode = async (to) => {
  await d.panel('programs');
  if (!(await d.exists(to === 'text' ? T('text-editor') : T('block-editor')))) await d.click(T(`mode-${to}`));
  await sleep(150);
};
const textTab = async (i) => {
  await mode('text');
  await evaluate(`[...document.querySelectorAll('.te-tabs [role="tab"]')][${i}].click()`);
  await sleep(200);
};
const write = async (i, lines) => {
  await textTab(i);
  await d.setValue(T('text-editor-area'), [...lines, ''].join('\n'));
  await sleep(700);
};
const breakOn = async (lines) => {
  await d.speed(0);
  await act({ type: 'set_program', program: 2, entries: [] });
  await write(0, lines);
  await mode('blocks');
  await d.speed(1);
  for (const end = Date.now() + 9000; Date.now() < end; await sleep(60)) if ((await evaluate('window.hhDebug.screens().speed')) === 0) break;
  await sleep(250);
  return broken();
};
const oneDay = async () => {
  const from = (await broken()).day;
  await evaluate(`document.activeElement?.blur?.()`);
  await d.speed(1);
  for (const end = Date.now() + 5000; Date.now() < end; await sleep(25)) if ((await view('v.day')) !== from) break;
  await d.speed(0);
  await sleep(150);
  return broken();
};
/** Hands the page's own file input a file. */
const giveFile = async (button, name, body) => {
  await evaluate(`(() => {
    const el = document.querySelector('${T('file-input')}');
    const pick = HTMLInputElement.prototype.click;
    HTMLInputElement.prototype.click = function () { if (this.type !== 'file') return pick.call(this); };
    document.querySelector(${q(button)}).click();
    HTMLInputElement.prototype.click = pick;
    const dt = new DataTransfer();
    dt.items.add(new File([${q(body)}], ${q(name)}, { type: 'application/json' }));
    const input = document.querySelector('${T('file-input')}') ?? el;
    input.files = dt.files;
    input.dispatchEvent(new Event('change', { bubbles: true }));
  })()`);
  await sleep(900);
};

async function stepA() {
  await midAct2();
  await write(1, ['idle', 'idle']);
  await d.setValue(T('loadout-name'), 'Bee');
  await sleep(150);
  await d.click(T('loadout-save-new'));
  await sleep(300);
  const bee = (await view('v.library')).find((p) => p.name === 'Bee');

  // The missing program imported.
  let s = await breakOn(['load "Later" into C', 'idle', 'idle']);
  check(s.notice === missing('Later') && s.framed === '0', 'import: it breaks', s);
  await d.menuTab('saves');
  await sleep(200);
  const lib = JSON.stringify({ format: 'hh-libraries/1', rules_revision: 291, programs: [{ ...bee, name: 'Later' }], talents: [] });
  await giveFile(T('import-libraries'), 'lib.json', lib);
  const told = await text('#notice');
  check(told.startsWith(FIXED) && /Libraries imported/.test(told), 'import: the notice says the line runs again, then what came in', told);
  check((await view('v.library')).some((p) => p.name === 'Later'), 'import: Later is in the Library');
  await mode('blocks');
  s = await broken();
  check(s.broke?.again === true && s.framed === '0', 'import: the line is still framed and runs again', s);
  await shot('imported');
  s = await oneDay();
  check(s.c === 2 && s.entry === 1, 'import: it ran', s);

  // Deleted, then brought back by undo in Text.
  s = await breakOn(['load "Nope" into C', 'idle', 'idle']);
  await write(0, ['idle', 'idle']);
  s = await broken();
  check(s.broke === null && s.framed === null, 'deleted: no frame', s);
  say(`deleted: the notice reads "${s.notice}"`);
  s = await oneDay();
  check(s.ran.length === 1 && s.c === 0, 'deleted: one line ran', s);

  // Cleared, the clear undone.
  s = await breakOn(['load "Nope2" into C', 'idle', 'idle']);
  await act({ type: 'set_program', program: 0, entries: [] });
  await sleep(200);
  s = await broken();
  say(`cleared: ${JSON.stringify(s)}`);
  await act({ type: 'undo_clear', program: 0 });
  await sleep(200);
  s = await broken();
  say(`clear undone: ${JSON.stringify(s)}`);

  // Restart.
  s = await breakOn(['idle', 'load "Nope3" into C', 'idle']);
  await act({ type: 'restart_program', program: 0 });
  await sleep(200);
  s = await broken();
  check(s.framed === null && s.broke === null, 'restarted: no frame', s);
  say(`restarted: the notice reads "${s.notice}"`);

  // A reload.
  s = await breakOn(['load "Nope4" into C', 'idle', 'idle']);
  await sleep(1300);
  await d.load();
  await d.clearModals();
  s = await broken();
  check(s.speed === 0 && (s.notice === null || !/runs again/.test(s.notice)), 'reloaded: paused, nothing promised', s);
  say(`reloaded: ${JSON.stringify(s)}`);
  await write(0, ['load "Bee" into C', 'idle', 'idle']);
  s = await broken();
  check(s.notice !== FIXED, 'reloaded, fixed: nothing promised', s);
  s = await oneDay();
  say(`reloaded, fixed, a day on: ${JSON.stringify(s)}`);

  // A hand retirement on a break, the line fixed first.
  s = await breakOn(['load "Nope5" into C', 'idle', 'idle']);
  await write(0, ['load "Bee" into C', 'idle', 'idle']);
  check((await broken()).notice === FIXED, 'retired: fixed first');
  await act({ type: 'retire' });
  await sleep(600);
  await d.clearModals();
  s = await broken();
  check(s.notice !== FIXED && s.broke === null && s.framed === null, 'retired: the break is over', s);
  s = await oneDay();
  check(s.ran.length <= 1, 'retired: one line on day 1', s);

  // Two tabs on one day: the one without the notice fixed, then both.
  // Under 600 energy: Charged Start's popup would hold the edits.
  await d.own({ data_center: 4, solar_panel: 60, battery: 4 });
  await act({ type: 'set_program', program: 1, entries: [] });
  await write(1, ['load "Gone" into D', 'idle']);
  s = await breakOn(['load "Gone" into C', 'idle']);
  await act({ type: 'set_processors', program: 1, processors: 1 });
  s = await breakOn(['load "Gone2" into C', 'idle', 'idle']);
  const inB = () => view('({ broke: v.programs[1].broke ?? null, entry: v.programs[1].entry, d: v.programs[3].entries.length })');
  check(s.broke !== null && (await inB()).broke !== null, 'two tabs: both broke', [s, await inB()]);
  await shot('two-tabs');
  await write(1, ['load "Bee" into D', 'idle']);
  await write(0, ['load "Bee" into C', 'idle', 'idle']);
  check((await broken()).notice === FIXED, 'two tabs: the notice says fixed', await broken());
  s = await oneDay();
  check(s.c === 2 && (await inB()).d === 2, 'two tabs: both ran again', [s, await inB()]);
}

// ---- B
const nextOf = () =>
  evaluate(`(() => {
    const rows = {};
    for (const el of document.querySelectorAll('[data-start]')) rows[el.dataset.start] = el.dataset.amount;
    const gains = {};
    for (const el of document.querySelectorAll('[data-track]')) if (el.dataset.gain !== undefined) gains[el.dataset.track] = el.dataset.gain;
    const t = (id) => document.querySelector('[data-testid="' + id + '"]')?.innerText.replace(/\\s+/g, ' ').trim() ?? null;
    return { rows, gains, away: t('away'), headline: t('forecast-headline') };
  })()`);
async function stepB() {
  const cases = {
    'a run, mid-way': async () => {},
    "a run's first day": async () => {
      await act({ type: 'retire' });
      await sleep(500);
      await d.clearModals();
      await d.speed(0);
    },
    // Two years out: the eight-year gap is cut to what is left.
    'two years before the arrival': async () => {
      await d.editSave(`(g) => { g.saga.timeline.day = g.saga.timeline.arrival - 730; }`);
      await d.clearModals();
      await d.speed(0);
    },
    // His action three days off, half paid, while the run ends.
    'ATLAS about to act': async () => {
      await d.grant('land', 200);
      await d.jump(2);
      await d.clearModals();
      await d.editSave(`(g) => { g.career.atlas.next.until = 3; }`);
      await d.clearModals();
      await d.speed(0);
    },
    // Its own line retires the run, at 10x.
    'a program retires': async () => write(0, ['retire', 'idle']),
  };
  for (const [name, go] of Object.entries(cases)) {
    await midAct2();
    await d.cheat({ kind: 'set_boredom', amount: '100' });
    await go();
    await d.panel('retirement');
    await sleep(1200);
    await shot(`retirement ${name}`.replace(/[^a-z]+/gi, '-'));
    await audit(`Retirement, ${name}`);
    const told = await nextOf();
    say(`${name}: ${told.headline} | ${told.away} | ${JSON.stringify(told.gains)}`);
    const before = await view('({ year: v.saga.start_year + Math.floor(v.saga.timeline.day / v.saga.days_per_year), run: v.run })');
    if (name === 'a program retires') {
      await d.speed(10);
      for (const end = Date.now() + 9000; Date.now() < end && (await view('v.run')) === before.run; await sleep(50));
      check((await view('v.run')) !== before.run, 'the retire line ended the run');
    } else await act({ type: 'retire' });
    await sleep(600);
    await d.clearModals();
    await d.speed(0);
    const now = await view('({ day: v.day, year: v.saga.start_year + Math.floor(v.saga.timeline.day / v.saga.days_per_year), resources: Object.fromEntries(v.resources.map((r) => [r.id, r.amount])) })');
    say(`${name}: retired in ${before.year}, the next run begins in ${now.year}, day ${now.day}`);
    check((told.away ?? '').includes(String(now.year)), `${name}: the come-back year`, [told.away, now.year]);
  }
  for (const w of [1280, 2560]) {
    await size(w, 1000);
    await d.panel('retirement');
    await sleep(500);
    await audit(`Retirement at ${w}`);
  }
}

// ---- C
const pads = () =>
  evaluate(`(() => {
    const v = window.hhDebug.view();
    const cell = (good, k) => document.querySelector('.pay-table [data-good="' + good + '"] [data-pay="' + k + '"]');
    return {
      goods: v.markets.map((m) => ({ good: m.good, demand: m.demand, tier: m.tier, chart: m.chart && { n: m.chart.values.length, l: m.chart.levels.length, last: m.chart.values.at(-1), low: m.chart.low, high: m.chart.high } })),
      tops: [...document.querySelectorAll('[data-demand-chart]')].map((x) => x.dataset.top + ' ' + x.innerText.trim()),
      cargo: v.pads.map((p) => (p.good ?? '-') + ':' + p.cargo),
      pays: [...document.querySelectorAll('[data-testid^="pays-"]')].map((x) => x.innerText.trim()),
      cells: [...document.querySelectorAll('.pay-table [data-pay="demand"]')].map((x) => x.className + '|' + x.innerText.replace(/\\s+/g, ' ').trim()),
    };
  })()`);
async function stepC() {
  await midAct2();
  await d.panel('launch_pads');
  await sleep(300);
  say(JSON.stringify(await pads()));
  for (const theme of ['light', 'dark']) {
    await evaluate(`document.documentElement.dataset.theme = ${q(theme)}`);
    for (const w of [1280, 1920]) {
      await size(w, 950);
      await sleep(300);
      await shot(`pads-${theme}-${w}`);
      await audit(`Launch Pads, ${theme} at ${w}`);
    }
  }
  await size(1400, 950);
  // Market Awareness, pads and a Mass Driver with fractions in stock and aboard, speculators due.
  await d.completeResearch();
  await d.own({ launch_pad: 4, mass_driver: 2, storage_depot: 40, battery: 40, solar_panel: 150 });
  for (const r of ['he3', 'titanium', 'circuits', 'propellant', 'energy', 'credits']) await d.grant(r, 700.4);
  await d.editSave(`(g) => { ['he3', 'titanium', 'circuits', 'he3'].forEach((x, i) => { g.run.pads[i].good = x; }); g.run.pads[1].cargo = '40.000000'; }`);
  await act({ type: 'set_mass_driver_good', good: 'he3' });
  await write(0, ['load pads', 'launch pads']);
  const whole = (p) => p.cargo.every((c) => /\.000000$/.test(c));
  let cargos = true;
  for (let i = 0; i < 30; i++) {
    await d.jump(1);
    await d.clearModals();
    for (const r of ['he3', 'titanium', 'circuits', 'propellant', 'energy']) if (i % 8 === 0) await d.grant(r, 90.3);
    cargos &&= whole(await pads());
  }
  check(cargos, 'cargo is whole units over 30 days');
  await d.clearModals();
  await d.speed(0);
  await d.closeTakeover('programs');
  await d.panel('launch_pads');
  await sleep(300);
  say(`aware: ${JSON.stringify(await pads())}`);
  for (const [theme, w] of [['light', 1280], ['dark', 1920]]) {
    await evaluate(`document.documentElement.dataset.theme = ${q(theme)}`);
    await size(w, 950);
    await sleep(300);
    await shot(`aware-${theme}-${w}`);
    await audit(`Launch Pads with charts, ${theme} at ${w}`);
  }
  await size(1400, 950);
  // Past 100%: a level held high.
  await d.editSave(`(g) => { for (const m of Object.values(g.run.markets)) { m.level = '1.400000'; m.demand = '1.300000'; } }`);
  await d.jump(3);
  await d.panel('launch_pads');
  await sleep(300);
  let p = await pads();
  say(`high: ${JSON.stringify(p)}`);
  await shot('pads-high');
  await audit('Launch Pads past 100%');
  // No history kept.
  await d.editSave(`(g) => { delete g.run.demand_history; delete g.run.level_history; }`).catch((e) => say(`no history: ${e.message}`));
  await d.panel('launch_pads');
  await sleep(300);
  p = await pads();
  say(`no history: ${JSON.stringify(p.goods)}`);
  await audit('Launch Pads, no history');
  await d.jump(2);
  await sleep(300);
  say(`no history, two days on: ${JSON.stringify((await pads()).goods)}`);
  await shot('pads-young');
  // A new run, on its first day.
  await act({ type: 'retire' });
  await sleep(500);
  await d.clearModals();
  await d.speed(0);
  if (await d.exists('.nav-tile[data-nav="launch_pads"]')) {
    await d.panel('launch_pads');
    await sleep(300);
    say(`day 0: ${JSON.stringify(await pads())}`);
    await shot('pads-day0');
    await audit('Launch Pads, day 0');
  } else say('day 0: no Launch Pads yet');
}

// ---- D
async function stepD() {
  await midAct2();
  const long = 'A_NAME_OF_THE_GREATEST_LENGTH_THERE_IS_HERE';
  const max = await view('v.variable_name_max');
  const names = [long.slice(0, max), 'XX', ...Array.from({ length: 16 }, (_, i) => `V_${i}`)];
  await mode('text');
  await textTab(3);
  await d.setValue(T('text-editor-area'), [...names.map((n, i) => `var ${n} = ${i === 0 ? 123456.75 : i}`), 'idle', ''].join('\n'));
  await sleep(900);
  say(`variables: ${(await view('v.variables')).length}, a name holds ${max}`);
  // What the panel cuts off at its right edge (rows under the add row are scrolled, not cut).
  const out = () =>
    evaluate(`(() => { const s = document.querySelector('.variables-scroll'); const right = s.getBoundingClientRect().left + s.clientWidth;
      return [...s.querySelectorAll('button, select, input')].filter((x) => x.getBoundingClientRect().right > right + 0.5).length; })()`);
  for (const theme of ['light', 'dark'])
    for (const w of [1280, 1400, 1920, 2560]) {
      await evaluate(`document.documentElement.dataset.theme = ${q(theme)}`);
      await size(w, 950);
      await sleep(300);
      await shot(`variables-${theme}-${w}`);
      check((await out()) === 0, `Variables, ${theme} at ${w}: every button and box inside the panel`, await out());
    }
  await d.closeTakeover('programs');
  for (const theme of ['light', 'dark'])
    for (const w of [1280, 1920]) {
      await evaluate(`document.documentElement.dataset.theme = ${q(theme)}`);
      await size(w, 950);
      await d.panel('adversaries');
      await sleep(300);
      await shot(`adversaries-${theme}-${w}`);
      await audit(`Adversaries, ${theme} at ${w}`);
    }
  say(await text('[data-panel="adversaries"]'));
}

// ---- F
async function stepF() {
  await midAct2();
  await write(1, ['idle', 'idle']);
  for (const name of ['Bee', 'Cee']) {
    await d.setValue(T('loadout-name'), name);
    await sleep(150);
    await d.click(T('loadout-save-new'));
    await sleep(300);
  }
  let s;
  // Inside each block, and as a repeat: framed where it stands, and once fixed, a day that runs that line alone.
  for (const [name, lines, at] of [
    ['until done', (x) => ['until done:', `  load "${x}" into C`, 'idle'], 1],
    ['while', (x) => ['while day < 100000:', `  load "${x}" into C`, '  idle'], 1],
    ['if', (x) => ['if day < 100000:', `  load "${x}" into C`, 'else:', '  idle', 'idle'], 1],
    ['after a repeat', (x) => ['3x idle', `load "${x}" into C`, 'idle'], 1],
  ]) {
    s = await breakOn(lines('None'));
    check(s.broke?.line === at && s.framed === String(at) && s.notice === missing('None'), `${name}: it breaks and is framed`, s);
    // Still wrong: it breaks a second time, by its new name.
    await write(0, lines('None2'));
    s = await broken();
    say(`${name}: a second wrong name: ${JSON.stringify({ notice: s.notice, broke: s.broke })}`);
    const day = s.day;
    await d.speed(1);
    for (const end = Date.now() + 5000; Date.now() < end; await sleep(40)) if ((await broken()).day > day && (await broken()).speed === 0) break;
    await sleep(200);
    await mode('blocks');
    s = await broken();
    check(s.notice === missing('None2') && s.framed === String(at) && s.speed === 0, `${name}: the second break says its own name`, s);
    await write(0, lines('Bee'));
    check((await broken()).notice === FIXED, `${name}: fixed`, await broken());
    s = await oneDay();
    check(s.c === 2 && s.notice !== FIXED, `${name}: it ran`, s);
  }

  // A saved program renamed to the name the line asks for.
  s = await breakOn(['load "Dee" into C', 'idle']);
  const renamed = await act({ type: 'rename_loadout', loadout: (await view('v.library')).findIndex((p) => p.name === 'Cee'), name: 'Dee' });
  await sleep(200);
  s = await broken();
  say(`renamed (${renamed}): ${JSON.stringify(s)}`);
  if (renamed) {
    check(s.notice === FIXED && s.broke?.again === true, 'renamed: the line runs again', s);
    check((await oneDay()).c === 2, 'renamed: it ran');
  }

  // Resumed as it was: the program goes on, and the notice with it.
  s = await breakOn(['load "None3" into C', 'idle', 'idle']);
  s = await oneDay();
  check(s.entry === 2 && s.notice === null && s.framed === null, 'resumed unfixed: the next line ran, no notice', s);

  // Days jumped with the line fixed.
  s = await breakOn(['load "None4" into C', 'idle', 'idle']);
  await write(0, ['load "Bee" into C', 'idle', 'idle']);
  await d.jump(3);
  await d.clearModals();
  s = await broken();
  check(s.c === 2 && s.notice !== FIXED && s.framed === null, 'jumped: it ran, nothing left up', s);

  // The line turned into `retire`.
  s = await breakOn(['load "None5" into C', 'idle']);
  await write(0, ['retire', 'idle']);
  const run = await view('v.run');
  say(`turned into retire: "${(await broken()).notice}"`);
  await d.speed(1);
  for (const end = Date.now() + 6000; Date.now() < end && (await view('v.run')) === run; await sleep(50));
  await d.clearModals();
  s = await broken();
  check((await view('v.run')) === run + 1 && s.broke === null && s.notice !== FIXED, 'turned into retire: one run on, nothing left up', s);
}

// ---- E
async function stepE() {
  await midAct2();
  await textTab(3);
  await d.setValue(T('text-editor-area'), '');
  await evaluate(`document.querySelector('${T('text-editor-area')}').focus()`);
  const area = () => evaluate(`(() => { const a = document.querySelector('${T('text-editor-area')}'); return { text: a.value, at: a.selectionStart }; })()`);
  await d.type('if credits > 5:');
  await d.press('Enter');
  await d.type('idle');
  await d.press('Enter');
  await d.type('else:');
  let a = await area();
  check(a.text === 'if credits > 5:\n  idle\nelse:', 'else lines up as its colon is typed', a);
  check(a.at === a.text.length, 'the caret stays at its end', a);
  await d.press('Enter');
  await d.type('idle');
  a = await area();
  check(a.text === 'if credits > 5:\n  idle\nelse:\n  idle', 'the body under it is a level in', a);
  await shot('else');
  await evaluate(`document.execCommand('undo')`);
  await evaluate(`document.execCommand('undo')`);
  await evaluate(`document.execCommand('undo')`);
  say(`undone three times: ${JSON.stringify(await area())}`);
  for (let i = 0; i < 3; i++) await evaluate(`document.execCommand('redo')`);
  a = await area();
  check(a.text === 'if credits > 5:\n  idle\nelse:\n  idle', 'and redone', a);
}

const started = Date.now();
try {
  await { A: stepA, B: stepB, C: stepC, D: stepD, E: stepE, F: stepF }[STEP]();
} catch (e) {
  failures++;
  say(`error: ${e?.stack ?? e}`);
  await shot('error').catch(() => {});
} finally {
  check(b.errors.length === 0, 'no page error', b.errors);
  say(`${failures ? `FAILED: ${failures}` : 'all ok'}, ${Math.round((Date.now() - started) / 1000)} s`);
  await b.close();
  process.exit(failures ? 1 : 0);
}
