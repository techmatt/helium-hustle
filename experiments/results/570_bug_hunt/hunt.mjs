// 570's bug hunt driver: what 553-569 changed, driven through the page's own controls. Against a
// `vite preview` (HH_URL), from the repo root:
//   HH_URL=http://localhost:<port>/ HH_ONLY=ABCDEFGH node experiments/results/570_bug_hunt/hunt.mjs
// HH_WIDTH (default 1280), HH_THEME (light|dark). Output (shots, log text) goes to
// out/570_bug_hunt/hunt/<width>-<theme>/. Exit 1 on a FAIL. A step's state is built in Node by the
// page's own engine (web/scripts/engine.mjs) and served as the Mid-Act 2 start. Steps:
//  A  pad lines (560, 561, 569) in Text, Blocks and the right panel: rows, hovers, results, red
//     reasons, a good and a number changed in Blocks, completion typed with real keys, insertion
//  B  the quest box (568): side quests progressing and finishing at 10x while it shows, popups, no
//     main or no side quest, a long program's rows dragged, short and narrow windows
//  C  the teaching quests (564): each reason a run does or doesn't count, as the page words it,
//     through marks, loads, saves, retirements and reloads; Parallel Processing; Electric Sheep
//  D  the battle view (555, 559): one, two and three colors, ships in construction, a wave beaten
//     this timeline, against the strip, Earth's Armada's bar and the engine
//  E  Act 1's research and speeds (563): the cards, the speed keys, lines locked in Act 1
//  F  the hands-free markers against the Achievements rows, and No cargo by hand (569)
//  G  a `set speed 200x` line on the day its research lands, in one redraw
//  H  narrow rows at each width: a locked `load pads … above` in Blocks, a funded ship's figures
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { launch, driver, capture, sleep, q, TAKEOVER_TILES } from '../../../web/scripts/cdp.mjs';
import { AUDIT } from '../../../web/scripts/audit.mjs';
import { m, start, act, edit, days, view as viewOf } from '../../../web/scripts/engine.mjs';

const WIDTH = Number(process.env.HH_WIDTH ?? 1280);
const THEME = process.env.HH_THEME ?? 'light';
const ONLY = process.env.HH_ONLY ?? 'ABCDEFGH';
const here = resolve(`out/570_bug_hunt/hunt/${WIDTH}-${THEME}`);
mkdirSync(here, { recursive: true });
const url = process.env.HH_URL;
if (!url) throw new Error('HH_URL: a vite preview of a static build');
const HEIGHT = WIDTH >= 1920 ? 1080 : 800;
const b = await launch({ width: WIDTH, height: HEIGHT, emulate: true, profileRoot: resolve(here, `profile-${ONLY}`), log: true });
const { evaluate, send } = b;
const d = driver(b, { url: `${url}?dev`, settle: 700, readyMs: 60000 });

const out = [];
const say = (...x) => {
  const line = x.map((y) => (typeof y === 'string' ? y : JSON.stringify(y) ?? '')).join(' ');
  out.push(line);
  console.log(line.slice(0, 1400));
};
let failed = 0;
const check = (step, name, ok, detail = '') => {
  if (!ok) failed++;
  say(ok ? 'PASS' : 'FAIL', `${step}:`, name, detail);
};
const note = (step, ...x) => say('NOTE', `${step}:`, ...x);
let shotN = 0;
const shot = async (name) => capture(b, resolve(here, `${ONLY}-${String(++shotN).padStart(2, '0')}-${name}.png`)).catch((e) => say('shot failed', name, String(e)));
const audit = async (step, where) => {
  const found = (await evaluate(AUDIT)) ?? [];
  check(step, `audit ${where}`, found.length === 0, found.slice(0, 8));
};
const view = (expr) => evaluate(`(() => { const v = window.hhDebug.view(); return ${expr}; })()`);
const flat = (s) => (s ?? '').replace(/\s+/g, ' ').trim();
const inner = async (sel) => flat(await evaluate(`document.querySelector(${q(sel)})?.innerText ?? null`));
const size = async (width, height) => {
  await send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false });
  await sleep(300);
};
await send('Page.addScriptToEvaluateOnNewDocument', { source: `try { localStorage.setItem('hh.theme', ${q(THEME)}); } catch {}` });

/** Loads `state` in the page, as the Mid-Act 2 start. */
let served = null;
const serve = async (state) => {
  if (served) await send('Page.removeScriptToEvaluateOnNewDocument', { identifier: served });
  const source = `{ const real = window.__realFetch ??= window.fetch; window.fetch = async (u, o) => {
    const r = await real(u, o);
    if (!String(u).endsWith('mid_act2.json')) return r;
    const c = await r.json(); c.state = ${q(state)}; c.actions = [];
    return new Response(JSON.stringify(c), { headers: { 'Content-Type': 'application/json' } }); }; }`;
  served = (await send('Page.addScriptToEvaluateOnNewDocument', { source })).result?.identifier;
  await evaluate(source);
  await d.namedCheckpoint('mid_act2');
  await d.clearModals();
  await d.speed(0);
};
const look = async (step, tile, name = tile) => {
  await d.panel(tile);
  await sleep(500);
  await shot(name);
  await audit(step, name);
  const text = await inner(TAKEOVER_TILES.includes(tile) ? `[data-takeover="${tile}"]` : `[data-panel="${tile}"]`);
  if (TAKEOVER_TILES.includes(tile)) await d.closeTakeover(tile).catch(() => {});
  return text;
};
const own = (n) => ({ owned: n, active: n, bonus: 0, free: n, unpaid: 0 });
const GOODS = ['he3', 'titanium', 'circuits', 'propellant'];
const MAIN = ['qpower_boot_sequence', 'qsmelting', 'qfirst_shipment', 'qfull_load', 'qtrade', 'qa_voice', 'qdeep_space_telescope', 'qexperiments_service', 'qartificial_cognition', 'qparallel_processing', 'qletting_go', 'qfeed_the_yards', 'qearths_armada', 'qbase_runs_itself'];
const SIDE = ['qfull_cluster', 'qthree_voices', 'qknow_thyself', 'qship_of_your_own', 'qknown_on_earth', 'qearly_warning', 'qcharged_start', 'qbig_launch', 'qelectric_sheep'];
/** Mid-Act 2's start at main quest `quest` (null: the end of the chain so far), with a base. */
const at = (quest, more = () => {}) =>
  edit(start('mid_act2'), (g) => {
    const i = quest ? MAIN.indexOf(quest) : MAIN.length;
    const done = new Set([...g.career.completed_quests.filter((x) => !MAIN.includes(x)), ...SIDE]);
    for (const p of g.run.programs) Object.assign(p, { entries: [], entry: 0, step: 0 });
    for (const x of MAIN.slice(0, i)) done.add(x);
    g.career.completed_quests = [...done].sort();
    // 595: the run counts for a quest that was open as it began.
    if (['qletting_go', 'qbase_runs_itself'].includes(quest)) g.run.quest_at_start = quest;
    const run = g.run;
    run.buildings = { ...run.buildings, data_center: own(5), solar_panel: own(20), battery: own(10), storage_depot: own(10), launch_pad: own(5), smelter: own(1) };
    run.pads = [
      { good: 'he3', paused: false, cargo: '12.000000', cooldown: 0 },
      { good: null, paused: false, cargo: '0.000000', cooldown: 0 },
      { good: 'titanium', paused: false, cargo: '0.000000', cooldown: 4 },
      { good: 'circuits', paused: true, cargo: '5.000000', cooldown: 0 },
      { good: null, paused: false, cargo: '0.000000', cooldown: 0 },
    ];
    for (const x of GOODS) run.resources[x] = '90.000000';
    Object.assign(run.resources, { energy: '400.000000', credits: '5000.000000', processors: '5.000000' });
    more(g);
  });

const steps = {};
const AREA = '[data-testid="text-editor-area"]';
const row = (i) => `[data-takeover="programs"] .lines > li[data-line="${i}"]`;
const PADS = [
  'var NUM = 2', 'var GOOD = titanium', 'set pads all 2', 'set pads helium-3 9', 'set pads GOOD NUM', 'set pads all NUM', 'prioritize propellant, circuit boards, titanium', 'prioritize GOOD',
  'load pads above 50', '3x load pads titanium above 25%', 'load pads GOOD above NUM', 'launch pads', 'until done:', '  set pads helium-3 4', '  load pads above 20%',
];
const hover = async (sel, name) => {
  const p = await evaluate(`(() => { const e = document.querySelector(${q(sel)}); if (!e) return null; e.scrollIntoView({ block: 'center' }); const r = e.getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; })()`);
  if (!p) return `(no ${name})`;
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 3, y: 3 });
  await sleep(100);
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: p[0], y: p[1] });
  await sleep(450);
  return flat(await evaluate(`[...document.querySelectorAll('.hc-tip, .help-card, [role="tooltip"]')].map((e) => e.innerText).join(' || ')`));
};
const textRows = () => evaluate(`[...document.querySelectorAll('[data-testid="text-editor"] .te-gutter > *, [data-testid="text-editor"] .te-row')].map((e) => e.dataset.tip ?? e.innerText).filter(Boolean)`);

steps.A = async () => {
  await serve(at('qearths_armada'));
  await d.writeProgram(0, PADS.join('\n'));
  const red = await evaluate(`window.hhDebug.program(0).entries.filter((e) => e.op === 'unparsed')`);
  check('A', 'no red line', red.length === 0, red);
  await d.jump(6);
  await sleep(300);
  await d.clearModals();
  await shot('text');
  await audit('A', 'pad lines in Text');
  note('A', 'pads after six days', await view('v.pads?.map((p) => [p.good, p.cargo, p.paused]) ?? null'), await evaluate(`window.hhDebug.program(0).results`));
  note('A', 'Text gutter', await textRows());
  await d.click('[data-testid="mode-blocks"]');
  await sleep(400);
  await shot('blocks');
  await audit('A', 'pad lines in Blocks');
  const rows = await evaluate(`[...document.querySelectorAll('[data-takeover="programs"] .block-lines > li')].map((li) => { const c = li.cloneNode(true); li.querySelectorAll('select').forEach((s, i) => { c.querySelector('select').replaceWith(' [' + (s.selectedOptions[0]?.textContent ?? '') + '] '); }); li.querySelectorAll('input').forEach((s, i) => { c.querySelector('input').replaceWith(' <' + (s.type === 'checkbox' ? s.checked : s.value) + '> '); }); return c.textContent.replace(/\\s+/g, ' ').trim(); })`);
  for (const [i, r] of rows.entries()) note('A', `Blocks ${i}`, PADS[i] ?? '', '=>', r);
  for (const i of [2, 3, 5, 9, 13]) {
    note('A', `hover on Blocks ${i}'s number`, await hover(`${row(i)} input[aria-label="Amount"], ${row(i)} .up-to`, 'number'));
    note('A', `hover on Blocks ${i}'s grip`, await hover(`${row(i)} .grip, ${row(i)} [data-grip]`, 'grip'));
  }
  // Blocks' amount box: odd values, a variable's name.
  const amount = `${row(3)} input[aria-label="Amount"]`;
  for (const x of ['0', '-3', '2.5', 'all', 'NUM', 'num', '', '9999999999', '4']) {
    await d.setValue(amount, x);
    await evaluate(`document.querySelector(${q(amount)})?.dispatchEvent(new Event('change', { bubbles: true }))`);
    await sleep(250);
    note('A', `amount typed ${JSON.stringify(x)}`, await evaluate(`JSON.stringify(window.hhDebug.program(0).entries[3])`), 'box', await evaluate(`document.querySelector(${q(amount)})?.value ?? null`), await d.noticeText());
  }
  await d.closeTakeover('programs');
  await sleep(300);
  await shot('right');
  const side = await evaluate(`[...document.querySelectorAll('.col-right ol.lines > li')].map((li) => { const c = li.cloneNode(true); li.querySelectorAll('select').forEach((s, i) => { c.querySelector('select').replaceWith(' [' + (s.selectedOptions[0]?.textContent ?? '') + '] '); }); li.querySelectorAll('input').forEach((s, i) => { c.querySelector('input').replaceWith(' <' + s.value + '> '); }); return c.textContent.replace(/\\s+/g, ' ').trim(); })`);
  for (const [i, r] of side.entries()) note('A', `right ${i}`, r);
  // Red lines, and why.
  await d.writeProgram(1, 'set pads titanium up to 2\nset pads all\nset pads bananas 2\nprioritize titanium, titanium\nload pads above\nlaunch pads above 5');
  await sleep(300);
  await shot('red');
  await audit('A', 'red pad lines');
  note('A', 'red', await inner('[data-testid="text-editor"]'));
  // Typed with real keys, the gray completion taken with Tab.
  await d.writeProgram(2, '');
  for (const [typed, want] of [['set pads a', 'set pads all'], ['set pads hel', 'set pads helium-3'], ['prioritize prop', 'prioritize propellant'], ['prioritize titanium, hel', 'prioritize titanium, helium-3'], ['load pads tit', 'load pads titanium'], ['load pads titanium ab', 'load pads titanium above ']]) {
    await evaluate(`(() => { const a = document.querySelector('${AREA}'); a.focus(); a.select(); document.execCommand('delete'); })()`);
    await d.type(typed);
    await sleep(250);
    const ghost = await evaluate(`document.querySelector('[data-testid="text-editor-ghost"]')?.textContent ?? null`);
    await d.press('Tab');
    await sleep(250);
    const got = await evaluate(`document.querySelector('${AREA}').value`);
    check('A', `"${typed}" and Tab`, got.trimEnd() === want.trimEnd(), [ghost, got]);
  }
  // The instruction panel inserts.
  await evaluate(`(() => { const a = document.querySelector('${AREA}'); a.focus(); a.select(); document.execCommand('delete'); })()`);
  const labels = await evaluate(`[...document.querySelectorAll('[data-testid="instructions"] .ins-item')].map((e) => e.innerText.trim()).filter((x) => /pads|prioritize/.test(x))`);
  note('A', 'instructions', labels);
  for (const l of labels) {
    await evaluate(`[...document.querySelectorAll('[data-testid="instructions"] .ins-item')].find((e) => e.innerText.trim() === ${q(l)})?.click()`);
    await sleep(250);
  }
  await sleep(600);
  note('A', 'inserted', await evaluate(`document.querySelector('${AREA}').value`));
  check('A', 'what the panel inserts is clean', (await evaluate(`window.hhDebug.program(2).entries.filter((e) => e.op === 'unparsed').length`)) === 0);
  await shot('inserted');
  await d.closeTakeover('programs');
  note('A', 'launch pads', await look('A', 'launch_pads'));
};

const box = () =>
  evaluate(`(() => {
    const pin = document.querySelector('.quest-slot');
    if (!pin) return null;
    const r = pin.getBoundingClientRect();
    return { h: Math.round(r.height), text: pin.innerText.replace(/\\s+/g, ' ').trim(), cells: [...pin.querySelectorAll('[data-side-quest]')].map((e) => e.innerText.replace(/\\s+/g, ' ')), right: innerWidth - r.right, bottom: innerHeight - r.bottom };
  })()`);
steps.B = async () => {
  const flags = (g) => {
    for (const f of ['act2', 'later_timeline', 'atlas_met', 'retired_in_act2']) if (!g.career.flags.includes(f)) g.career.flags.push(f);
    g.career.flags.sort();
    g.career.completed_quests = g.career.completed_quests.filter((x) => !SIDE.includes(x));
  };
  await serve(at('qbase_runs_itself', flags));
  note('B', 'nine open', await box());
  await shot('box-nine');
  await audit('B', 'the quest box, nine side quests');
  // Side quests move and finish while the box shows, at 10x.
  await d.writeProgram(0, ['set pads titanium 3', 'set pads helium-3 2', '4x load pads', 'launch pads', '2x idle', 'dream'].join('\n'));
  await d.closeTakeover('programs');
  await d.speed(10);
  const seen = [];
  for (let i = 0; i < 24; i++) {
    await sleep(500);
    const modal = await evaluate(`document.querySelector('[data-testid="story-modal"]')?.innerText ?? null`);
    if (modal) {
      seen.push(flat(modal).slice(0, 260));
      await shot(`box-popup-${seen.length}`);
      await audit('B', `popup ${seen.length} over the box`);
      await d.clearModals();
      await d.speed(10);
    }
  }
  await d.speed(0);
  note('B', 'popups while playing', seen);
  note('B', 'after', await box(), await view('v.day'));
  await shot('box-after');
  // Finished by a grant: energy, for Charged Start.
  await d.setCheats(true);
  await d.grant('energy', 5000);
  await d.jump(2);
  await sleep(400);
  await shot('box-finish');
  note('B', 'a side quest finishes', await inner('[data-testid="story-modal"]'), (await box())?.cells);
  await d.clearModals();
  // A long program: drag its last row to its top, the list scrolled, the box still up.
  await d.writeProgram(0, Array.from({ length: 30 }, (_, i) => `${i + 2}x idle`).join('\n'));
  await d.closeTakeover('programs');
  const fire = (n, t) => evaluate(`(() => { const li = document.querySelectorAll('.col-right ol.lines > li')[${n}]; if ('${t}' === 'dragstart') li.scrollIntoView({ block: 'end' }); li.dispatchEvent(new DragEvent('${t}', { bubbles: true, cancelable: true, dataTransfer: new DataTransfer() })); return document.querySelector('.col-right').scrollTop; })()`);
  // A redraw between the events, as a real drag has.
  const drag = await fire(29, 'dragstart');
  await sleep(100);
  await fire(3, 'dragover');
  await fire(3, 'drop');
  await fire(29, 'dragend');
  await sleep(400);
  const order = await evaluate(`window.hhDebug.program(0).entries.slice(0, 6).map((e) => e.count)`);
  check('B', 'a dragged row lands', order[3] === 31, [order, drag]);
  for (const [w, h] of [[1280, 800], [1280, 600], [1280, 480], [1024, 700], [900, 600], [1920, 1080]]) {
    await size(w, h);
    const x = await evaluate(`(() => { const c = document.querySelector('.col-right'); const p = document.querySelector('[data-testid="quest-pin"]').getBoundingClientRect(); return { pin: [Math.round(p.top), Math.round(p.bottom)], col: [Math.round(c.getBoundingClientRect().top), Math.round(c.clientHeight)], scrolls: c.scrollHeight > c.clientHeight, sideways: document.documentElement.scrollWidth - innerWidth }; })()`);
    note('B', `${w}x${h}`, x);
    await shot(`box-${w}x${h}`);
    if (w >= 1280 && h >= 600) await audit('B', `the box at ${w}x${h}`);
  }
  await size(WIDTH, HEIGHT);
  // A side cell's popup while playing: the game holds, then goes on at its speed.
  await d.speed(3);
  await d.click('[data-side-quest="qelectric_sheep"]');
  await sleep(400);
  const day0 = await view('v.day');
  await sleep(1500);
  note('B', 'days pass under a cell popup', [day0, await view('v.day')], await evaluate(`document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed`));
  await d.clearModals();
  note('B', 'speed after it', await evaluate(`document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed`));
  await d.speed(0);
  // No main quest; then no side quest; then neither.
  await serve(at(null, flags));
  note('B', 'after the last quest so far', await box());
  await shot('box-no-main');
  await serve(at('qletting_go', (g) => { g.career.completed_quests = [...new Set([...g.career.completed_quests, ...SIDE])].sort(); }));
  note('B', 'no side quest', await box());
  await shot('box-no-side');
  await serve(at(null, (g) => { g.career.completed_quests = [...new Set([...g.career.completed_quests, ...SIDE])].sort(); }));
  note('B', 'neither', await box());
  await shot('box-neither');
  await audit('B', 'no quest box');
};

const run = async () => [await inner('[data-testid="quest-run"]'), await inner('[data-testid="quest-pin"]'), await view('[v.run, v.day]')];
const mark = async (name) => {
  const i = await view(`v.library.findIndex((l) => l.name === ${q(name)})`);
  await d.panel('programs');
  if ((await evaluate(`document.querySelector('[data-testid="library"]')?.dataset.open`)) !== 'true') await d.click('[data-testid="library-fold"]');
  await d.click(`[data-testid="loadout-menu-${i}"]`);
  await d.click(`[data-testid="loadout-startup-${i}"]`);
  await sleep(300);
};
const nextRun = async () => {
  await d.retire();
  await d.clearModals();
  await d.speed(0);
};
steps.C = async () => {
  await serve(at('qparallel_processing'));
  note('C', 'Parallel Processing opens', await box());
  for (const i of [0, 1, 2, 3, 4]) {
    await d.writeProgram(i, i === 4 ? '# only a note' : 'idle');
    if (i > 0) await evaluate(`[...document.querySelectorAll('[data-testid^="proc"]')].map((e) => e.dataset.testid)`);
  }
  await d.closeTakeover('programs');
  const plus = await evaluate(`[...document.querySelectorAll('.prog-procs button')].map((e) => [e.dataset.testid ?? '', e.innerText, e.disabled])`);
  note('C', 'processor buttons', plus);
  for (const i of [1, 2, 3, 4]) {
    await d.click(`.prog-tabs button[data-program="${i}"]`);
    await evaluate(`[...document.querySelectorAll('.prog-procs button')].find((e) => e.innerText.trim() === '+')?.click()`);
    await sleep(150);
  }
  note('C', 'processors', await view('v.programs.map((p) => p.processors)'));
  await d.jump(1);
  await sleep(400);
  note('C', 'five programs, one only a note', await box());
  await d.writeProgram(4, 'idle');
  await d.jump(1);
  await sleep(500);
  note('C', 'five run', await inner('[data-testid="story-modal"]'), await box());
  await shot('parallel-done');
  await d.clearModals();

  // Letting Go: from a run under way to one that counts, and each way out of it.
  await serve(at('qletting_go'));
  note('C', 'no startup, day 0', await run());
  await d.jump(2);
  note('C', 'no startup, day 2', await run());
  await shot('letting-go');
  await audit('C', 'Letting Go');
  await d.writeProgram(0, '5x sell cloud compute\nbuild solar panel up to 30');
  await d.saveProgram('Mine');
  await mark('Mine');
  await d.closeTakeover('programs');
  note('C', 'marked mid-run', await run());
  await nextRun();
  note('C', 'the next run, day 0', await run());
  await d.load();
  await d.clearModals();
  note('C', 'after a reload on day 0', await run());
  await d.jump(3);
  note('C', 'day 3', await run());
  // A load into Program B before day 1, Program A tweaked.
  await nextRun();
  await d.writeProgram(0, '6x sell cloud compute');
  await d.closeTakeover('programs');
  note('C', 'A tweaked on day 0', await run());
  await d.panel('programs');
  await d.writeProgram(1, '9x idle');
  await d.saveProgram('Other');
  await d.closeTakeover('programs');
  note('C', 'and B saved', await run());
  await d.panel('programs');
  await d.programTab(1);
  const other = await view(`v.library.findIndex((l) => l.name === 'Other')`);
  await d.click(`[data-testid="loadout-load-${other}"]`).catch(async () => note('C', 'library buttons', await evaluate(`[...document.querySelectorAll('[data-testid^="loadout-"]')].map((e) => e.dataset.testid)`)));
  await sleep(300);
  await d.closeTakeover('programs');
  const kept = await evaluate(`document.querySelector('[data-testid="quest-run"]')?.dataset.standing`);
  check('C', 'a load into Program B on day 0 leaves the run counting', kept === 'counts', await run());
  await d.jump(2);
  note('C', 'day 2', await run());
  // Unsaved edits hold the startup back; saving over it on day 0.
  await d.writeProgram(0, '7x sell cloud compute');
  await d.closeTakeover('programs');
  note('C', 'an edit after day 1', await run());
  await nextRun();
  note('C', 'the startup held back, day 0', await run());
  await shot('held-back');
  await d.jump(2);
  note('C', 'and day 2', await run());
  note('C', 'story', (await look('C', 'story')).slice(0, 900));

  // Finishing it at speed.
  await serve(at('qletting_go'));
  await d.writeProgram(0, '5x sell cloud compute\nbuild excavator up to 12');
  await d.saveProgram('Winner');
  await mark('Winner');
  await d.closeTakeover('programs');
  await nextRun();
  await d.setCheats(true);
  await d.speed(10);
  await d.speed(50).catch(() => {});
  let told = '';
  for (let i = 0; i < 60 && (await view('v.quest?.id')) === 'qletting_go'; i++) {
    await sleep(1000);
    told = await inner('[data-testid="story-modal"]');
    if (told && (await view('v.quest?.id')) === 'qletting_go') await d.clearModals();
  }
  await shot('letting-go-done');
  check('C', 'Letting Go ends', (await view('v.quest?.id')) !== 'qletting_go', [told, await view('[v.day, v.quest?.id]')]);
  await d.clearModals();
  await d.speed(0);

  // Electric Sheep: Dream counts, a cheat doesn't.
  await serve(at('qfeed_the_yards', (g) => { g.career.completed_quests = g.career.completed_quests.filter((x) => x !== 'qelectric_sheep'); if (!g.career.flags.includes('retired_in_act2')) g.career.flags.push('retired_in_act2'); g.career.flags.sort(); g.run.resources.boredom = '700.000000'; g.run.research = [...new Set([...g.run.research, 'dream_protocols'])].sort(); }));
  const cap = await view(`v.resources.find((r) => r.id === 'boredom')`);
  await d.writeProgram(0, 'dream');
  await d.closeTakeover('programs');
  note('C', 'boredom', [cap?.amount, cap?.cap]);
  for (let i = 0; i < 40; i++) {
    await d.jump(20);
    if (await d.exists('[data-testid="story-modal"]')) break;
    if (i % 8 === 0) note('C', 'sheep', (await box())?.cells.filter((x) => /Sheep/.test(x)), await view('v.day'), await view(`v.resources.find((r) => r.id === 'boredom').amount`));
    await d.setCheats(true);
    await d.grant('he3', 100).catch(() => {});
  }
  await shot('sheep-done');
  note('C', 'sheep done', await inner('[data-testid="story-modal"]'), await view(`v.resources.find((r) => r.id === 'boredom').cap`));
  await d.clearModals();
};

const HULL = 500;
const fleet = (kinds, { met = 3, number = 2, rank = 0, building = [], beaten = 0 } = {}) =>
  at(number === 1 ? 'qearths_armada' : null, (g) => {
    const t = g.saga.timeline;
    t.number = number;
    t.swarm.ships = kinds.map((k, i) => ({ kind: k, from: { x: '0.000000', y: '0.000000' }, at: { x: '0.000000', y: '0.000000' }, depart: 0, land: 0, target: null, hull: `${HULL}.000000`, yours: i === 0 }));
    t.swarm.intel = (rank * Number(g.config.modules.scouts.params.intel_per_rank) + 1).toFixed(6);
    note('D', 'history', g.saga.history?.length ?? 0, Object.keys(t.swarm).join(' '), building, met, beaten);
  });
const mix = (n, types) => Array.from({ length: n }, (_, i) => types[i % types.length]);
steps.D = async () => {
  for (const [name, state] of [
    ['armada-none', fleet([], { number: 1 })],
    ['armada-uneven', fleet(mix(9, ['tender', 'hornet']), { number: 1, rank: 1 })],
    ['armada-even', fleet(mix(15, ['tender', 'hornet', 'cutter']), { number: 1, rank: 1 })],
  ]) {
    await serve(state);
    const v = await view('({ q: v.quest?.progress, mix: v.fleet_mix?.strength, ahead: v.swarm?.battle?.ahead })');
    note('D', name, v, await inner('[data-testid="quest"]'));
    await d.panel('space');
    await sleep(500);
    note('D', `${name} space`, (await inner('[data-takeover="space"]')).slice(0, 900));
    await shot(`space-${name}`);
    await audit('D', `Space, ${name}`);
    await d.closeTakeover('space').catch(() => {});
  }
};

steps.E = async () => {
  if (served) await send('Page.removeScriptToEvaluateOnNewDocument', { identifier: served });
  served = null;
  for (const quest of ['qtrade', 'qa_voice', 'qdeep_space_telescope']) {
    await d.setCheats(true);
    await d.checkpoint(quest);
    await d.grant('science', 5000);
    await d.setCheats(false);
    await d.clearModals();
    await d.speed(0);
    note('E', quest, 'speeds', await evaluate(`[...document.querySelectorAll('#speeds button')].map((e) => [e.dataset.speed, e.disabled, e.dataset.tip])`));
    note('E', quest, 'research', (await look('E', 'research', `research-${quest}`)).slice(0, 2200));
    for (const key of ['5', '6', '4']) {
      await d.press(key);
      await sleep(200);
      note('E', quest, `key ${key}`, await evaluate(`document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed`), await d.noticeText());
    }
    await d.speed(0);
  }
  await d.setCheats(true);
  await d.ownKept();
  await d.setCheats(false);
  await d.writeProgram(0, 'retire\nfocus industry\npick laser uplink\nsend science 40%\ntimeline var STEP = 1\nset speed 200x\nload "X" into B\nset pads all 2\nprioritize titanium\nload pads above 20%\nassign processors A all');
  await d.jump(2);
  await sleep(300);
  await shot('act1-lines');
  await audit('E', "Act 1's lines");
  note('E', 'Act 1 locks', await evaluate(`(() => { const p = window.hhDebug.program(0); return p.entries.map((e, i) => [e.verb ?? e.command ?? e.op, p.requires?.[i] ?? null, p.locked?.[i] ?? null]); })()`));
  note('E', 'editor', (await inner('[data-testid="text-editor"]')).slice(0, 1600));
  await d.closeTakeover('programs');
};

steps.F = async () => {
  await serve(at('qearths_armada'));
  await d.writeProgram(0, 'idle');
  await d.closeTakeover('programs');
  await d.jump(2);
  const marks = async () => {
    await d.panel('programs');
    await sleep(200);
    const x = await evaluate(`[...document.querySelectorAll('[data-testid="hands-free-run"], [data-testid="hands-free-timeline"]')].map((e) => [e.dataset.testid, e.innerText.trim(), e.dataset.tip ?? e.title])`);
    await d.closeTakeover('programs');
    return x;
  };
  note('F', 'before', await marks());
  await d.panel('launch_pads');
  await sleep(300);
  const picker = await evaluate(`[...document.querySelectorAll('[data-panel="launch_pads"] select')].map((s) => [s.ariaLabel, s.value, [...s.options].map((o) => o.textContent)])`);
  note('F', 'pickers', picker);
  await evaluate(`(() => { const s = [...document.querySelectorAll('[data-panel="launch_pads"] select')].find((s) => [...s.options].some((o) => o.textContent === 'No cargo') && s.selectedOptions[0].textContent !== 'No cargo'); s.value = [...s.options].find((o) => o.textContent === 'No cargo').value; s.dispatchEvent(new Event('change', { bubbles: true })); })()`);
  await sleep(400);
  const after = await marks();
  note('F', 'after No cargo by hand', after);
  check('F', 'No cargo by hand ends both', after.length === 2 && after.every((x) => /cargo by hand/.test(x[2] ?? '')), after);
  note('F', 'achievements', (await look('F', 'achievements')).slice(0, 2600));
};

steps.G = async () => {
  const s = edit(at('qearths_armada'), (g) => {
    g.career.flags = g.career.flags.filter((f) => f !== 'fastest_speed');
    g.career.researched = (g.career.researched ?? []).filter?.((x) => x !== 'priority_scheduling') ?? g.career.researched;
    g.run.resources.science = '5000.000000';
  });
  await serve(s);
  note('G', 'speeds', await view('[v.speed_max, v.day]'));
  await d.writeProgram(0, 'idle\nidle\nresearch priority scheduling\nset speed 200x\n60x idle\nwhile run day > 0:\n  idle');
  await d.closeTakeover('programs');
  await d.speed(50);
  await sleep(900);
  const speed = await evaluate(`document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed`);
  check('G', 'the line sets 200x on the day after its research', speed === '200', [speed, await view('[v.speed_max, v.day]')]);
  await d.speed(0);
};

steps.H = async () => {
  // A run where pads are locked (Launch Pads' blueprint not researched), the line kept from the last.
  await serve(at('qearths_armada', (g) => {
    g.run.research = g.run.research.filter((x) => x !== 'basic_blueprints');
    g.run.buildings.launch_pad = { owned: 0, active: 0, bonus: 0, free: 0, unpaid: 0 };
    g.run.pads = [];
  }));
  await d.writeProgram(0, '7x load pads above 50\nuntil done:\n  12x load pads circuit boards above 25%');
  await d.closeTakeover('programs');
  for (const [w, h] of [[1280, 800], [1440, 900], [1600, 900], [1920, 1080]]) {
    await size(w, h);
    await d.panel('programs');
    await d.click('[data-testid="view-blocks"]').catch(() => evaluate(`[...document.querySelectorAll('button')].find((e) => e.innerText.trim() === 'Blocks')?.click()`));
    await d.jump(1);
    await sleep(300);
    await shot(`locked-${w}`);
    await audit('H', `a locked load line, ${w}`);
    await d.closeTakeover('programs');
    await d.panel('projects');
    await sleep(400);
    // Funded at the most a day: the widest rates.
    await evaluate(`[...document.querySelectorAll('.card.project.compact .proj-row button')].filter((e) => e.innerText.trim() === 'Max' && !e.disabled).forEach((e) => e.click())`);
    await sleep(300);
    await evaluate(`document.querySelector('.card.project.compact')?.scrollIntoView({ block: 'center' })`);
    await sleep(200);
    await shot(`ships-${w}`);
    const bars = await evaluate(`[...document.querySelectorAll('.card.project.compact .proj-row')].slice(0, 6).map((row) => {
      const label = row.querySelector('.bar-label'); if (!label) return null;
      const was = label.textContent; label.textContent = '15.3K / 15.3K';
      const g = document.createRange(); g.selectNodeContents(label);
      const lines = new Set([...g.getClientRects()].map((x) => Math.round(x.top))).size;
      const wide = Math.round(label.getBoundingClientRect().width); const need = Math.round(g.getBoundingClientRect().width); label.textContent = was;
      return [wide, need, lines, row.innerText.replace(/\\s+/g, ' ')]; })`);
    check('H', `ship figures on one line, ${w}`, bars.length > 0 && bars.every((x) => x && x[2] === 1 && x[1] <= x[0]), bars);
  }
  await size(WIDTH, HEIGHT);
};

try {
  await d.load();
  await d.setCheats(true);
  for (const k of ONLY) {
    try {
      await d.setCheats(true);
      await steps[k]?.();
    } catch (e) {
      failed++;
      say('FAIL', `${k}: threw`, String(e.stack ?? e));
      await shot(`error-${k}`);
    }
  }
  check('all', 'no page errors', b.errors.length === 0, b.errors.slice(0, 5));
} finally {
  writeFileSync(resolve(here, `log-${ONLY}.txt`), out.join('\n') + '\n');
  await b.close();
}
console.log(failed ? `${failed} FAILED` : 'all ok');
process.exit(failed ? 1 : 0);
