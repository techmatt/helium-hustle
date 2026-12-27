// 458's bug hunt driver: what 447-456 added, driven through the page's own controls, the
// features against each other above all. Against a `vite preview` (HH_URL), from the repo root:
//   HH_URL=http://localhost:<port>/ HH_ONLY=ABCDEFG node experiments/results/458_bug_hunt/hunt.mjs
// HH_WIDTH (default 1280), HH_THEME (light|dark). Output (shots, result.json) goes to
// out/458_bug_hunt/hunt/<width>-<theme>/. Exit 1 on a FAIL. Steps:
//  A  the Cortex (449, 455): talents taken and taken back round a loop and over a bridge by
//     click, what a refusal and a locked hover name, a draft, a build queued over a retirement,
//     planner mode beside it, a Theorem's diamonds, setups from the old tree loaded by hand and
//     by a `load talents` line
//  B  the three researches (452) with Cheats off: what each locked line names, no break for a
//     locked load, each bought, the startup program, a retirement, a fall, "What carries over"
//  C  `until done:` (456) on two tabs: goals an `if` skips, edited and loaded over as it runs
//  D  Earth Tech (447, 448): the grants, Earth's rate and Focus against the day's real change,
//     Sandbox, a grant's card and a `fund` line
//  E  Boomtown (453): the entry's count beside the buildings owned, granted copies among them
//  F  every panel and takeover audited at both widths; Earth Tech names and the resource names
//     at 1280 cut without a way to read them (398)
//  G  edits under the pointer in Text (a block line half typed, a loop's last line or whole body
//     deleted), a `research` line whose item is kept for good, a respec made while paused
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { launch, driver, capture, sleep, q } from '../../../web/scripts/cdp.mjs';
import { AUDIT } from '../../../web/scripts/audit.mjs';

const WIDTH = Number(process.env.HH_WIDTH ?? 1280);
const THEME = process.env.HH_THEME ?? 'light';
const ONLY = process.env.HH_ONLY ?? 'ABCDEFG';
const here = resolve(`out/458_bug_hunt/hunt/${WIDTH}-${THEME}`);
mkdirSync(here, { recursive: true });
const url = process.env.HH_URL;
if (!url) throw new Error('HH_URL: a vite preview of a static build');
const size = (w) => ({ width: w, height: w >= 1920 ? 1080 : 800 });
const b = await launch({ ...size(WIDTH), emulate: true, profileRoot: resolve(here, 'profile'), log: true });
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
const shot = async (name) => capture(b, resolve(here, `${String(++shotN).padStart(2, '0')}-${name}.png`)).catch((e) => say('shot failed', name, String(e)));
const audit = async (step, where) => {
  const found = (await evaluate(AUDIT)) ?? [];
  check(step, `audit ${where}`, found.length === 0, found.slice(0, 8));
};
await send('Page.addScriptToEvaluateOnNewDocument', { source: `try { localStorage.setItem('hh.theme', ${q(THEME)}); } catch {}` });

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
const closeTakeover = async (id) => {
  if (await d.exists(`[data-takeover="${id}"]`)) await d.click(`.nav-tile[data-nav="${id}"]`);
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
  for (let k = 0; k < 14; k++) {
    const now = await view(`v.programs[${i}].processors`);
    if (now === n) return;
    await evaluate(`document.querySelector('[data-testid="programs-proc-${now < n ? 'plus' : 'minus'}"]')?.click()`);
    await sleep(120);
  }
};
const library = () => view('v.library.map((l) => l.name)');
const openLibrary = async () => {
  if ((await evaluate(`document.querySelector('[data-testid="library"]')?.dataset.open`)) !== 'true') await d.click('[data-testid="library-fold"]');
  await sleep(150);
};
const saveAs = async (name) => {
  await openLibrary();
  await d.setValue('#loadout-name', name);
  await sleep(150);
  await d.click('[data-testid="loadout-save-new"]');
  await sleep(300);
  return (await library()).indexOf(name);
};
const retire = async () => {
  await d.panel('retirement');
  await d.click('[data-testid="retire"]');
  await sleep(200);
  await d.click('[data-testid="retire-confirm"]');
  await sleep(700);
  await d.clearModals();
  await d.speed(0);
  await d.clearModals();
};
/** A named checkpoint (Act 2's timeline 4), paused, cheats on, every programming unlock. */
const fresh = async (from = 'act2_timeline4') => {
  await d.load();
  await d.autoStory();
  await d.clearModals();
  await d.setCheats(true);
  await d.namedCheckpoint(from);
  await d.clearModals();
  await d.speed(0);
  await d.clearModals();
  await sleep(300);
  await d.cheat({ kind: 'programming_unlocks' });
  await d.grant('credits', 200000);
  await evaluate(`document.querySelector('#notice button')?.click()`);
  await d.autoStory();
};
const steps = {};

// ---- A: the Cortex ----
const mouse = async (id, type, part) => {
  await evaluate(`document.querySelector('[data-node="${id}"] ${part === undefined ? 'g' : `[data-part="${part}"]`}').dispatchEvent(new MouseEvent(${q(type)}, { bubbles: ${!type.startsWith('mouseenter')}, button: ${type === 'contextmenu' ? 2 : 0}, cancelable: true }))`);
  await sleep(150);
};
const cx = (expr) => view(`(() => { const c = v.cortex; const n = (id) => c.nodes.find((x) => x.id === id); return ${expr}; })()`);
const flash = () => evaluate(`document.querySelector('.cx-flash, .cx-hint, [data-testid="cortex-flash"]')?.textContent ?? ''`);
const tipText = () => evaluate(`document.querySelector('[data-testid="cortex-tip"]')?.innerText ?? ''`);
steps.A = async () => {
  await fresh();
  await d.jump(1);
  await d.clearModals();
  await d.grant('insight', 3000000);
  await d.panel('cortex');
  await sleep(400);
  await d.click('#cortex-respec');
  await sleep(300);
  // The empty build waits for the retirement, whole.
  await closeTakeover('cortex');
  await retire();
  await d.panel('cortex');
  await sleep(400);
  note('A', 'after a respec and a retirement', await cx('({ points: c.points, spent: c.spent, active: c.active_talents })'));
  // Round a loop: Dream, a sleep part, Introspect, Retirement, Attention, Humanist.
  for (const [id, p] of [['serenity-dream'], ['serenity-sleep', 1], ['serenity-introspect'], ['serenity-retire'], ['serenity-attention'], ['serenity-humanist']]) await mouse(id, 'click', p);
  const held = () => cx('c.nodes.filter((x) => x.rank).map((x) => x.id)');
  check('A', 'a loop is taken by click, some of it inward', (await held()).length === 6 && (await cx('c.draft')), await held());
  await mouse('serenity-sleep', 'contextmenu', 1);
  check('A', 'a talent on a loop comes out: the others have another way to the core', !(await held()).includes('serenity-sleep'), await flash());
  await mouse('serenity-dream', 'contextmenu');
  const why = `${await tipText()} ${await flash()}`;
  check('A', 'the last way to the core stays, the refusal naming what it holds up', (await held()).includes('serenity-dream') && /Can't remove/.test(why), why);
  await shot('A-refusal');
  await audit('A', 'the Cortex with a refusal');
  // Over a bridge: Calm industry from Serenity, Thermal from it, then down to Head start's side.
  for (const id of ['bridge-serenity-logistics', 'logistics-thermal', 'logistics-buy']) await mouse(id, 'click');
  check('A', 'a bridge opens the other branch, and a talent nearer its core', (await held()).includes('logistics-buy'), await held());
  await d.jump(1);
  await d.clearModals();
  await d.panel('cortex');
  await sleep(300);
  check('A', 'a day commits the draft: all of it works', await cx('!c.draft && c.nodes.every((x) => x.rank === x.active_rank)'), await cx('({ draft: c.draft, pending: c.pending, active: c.active_talents })'));
  // A queued build: taken back while it works, planner mode laid over it, a retirement.
  await mouse('logistics-buy', 'contextmenu');
  await mouse('logistics-thermal', 'contextmenu');
  const queued = await evaluate(`document.querySelector('[data-testid="cortex-queued"]')?.innerText ?? ''`);
  check('A', 'two removals are queued', /2 talents/.test(queued.replace(/−/g, '')) && (await cx('c.talents_removed')) === 2, queued);
  await d.click('#cortex-planner');
  await sleep(200);
  await mouse('logic-root', 'click');
  await shot('A-planner-over-queue');
  await d.click('#cortex-planner');
  await sleep(200);
  check('A', 'a plan touches nothing real', !(await held()).includes('logic-root') && (await cx('c.talents_removed')) === 2, await held());
  await closeTakeover('cortex');
  await retire();
  await d.panel('cortex');
  await sleep(300);
  check('A', 'the retirement took the queued build', await cx('!c.pending && c.active_talents === 6'), await cx('({ p: c.pending, a: c.active_talents, held: c.nodes.filter((x) => x.rank).map((x) => x.id) })'));
  // A pair Theorem: two capstones.
  for (const [id, p] of [['serenity-exchange'], ['serenity-x'], ['logic-root'], ['logic-rational'], ['logic-introspect', 0], ['logic-simulate'], ['logic-exchange'], ['logic-x']]) await mouse(id, 'click', p);
  await d.click('[data-theorem="theorem-serenity-logic"]');
  await sleep(200);
  const marks = () => evaluate(`[...document.querySelectorAll('[data-theorem]')].map((p) => p.dataset.theorem.slice(8) + ':' + [...p.querySelectorAll('[data-axiom-branch]')].map((s) => (s.dataset.lit === '1' ? s.dataset.axiomBranch : '-')).join(',')).join(' ')`);
  check('A', 'drafted: the learned pair has both diamonds lit, no other has either', /serenity-logic:serenity,logic/.test(await marks()) && !/(serenity|logic)[,-]*( |$)/.test((await marks()).replace(/serenity-logic:serenity,logic/, '')), await marks());
  await shot('A-theorem');
  await mouse('logic-x', 'contextmenu');
  check('A', 'its capstone stays while it is learned', (await held()).includes('logic-x'), `${await tipText()} ${await flash()}`);
  await d.jump(1);
  await d.clearModals();
  await d.panel('cortex');
  await d.click('#cortex-respec');
  await sleep(300);
  note('A', 'a respec queued: the diamonds', await marks());
  await shot('A-respec-queued');
  await audit('A', 'the Cortex with a queued respec');
  await closeTakeover('cortex');
  // Setups from the old tree: a capstone with no Knowledge Exchange, one with no order.
  const old = [
    { name: 'Old order', setup: { ranks: { 'serenity-cap': 1, 'serenity-humanist': 1, 'serenity-dream': 1, 'serenity-calm': 1, 'serenity-retire': 1, 'serenity-introspect': 1, 'serenity-x': 1 }, picks: { 'serenity-calm': 0 }, theorems: [], order: ['serenity-cap', 'serenity-humanist', 'serenity-dream', 'serenity-calm#0', 'serenity-retire', 'serenity-introspect', 'serenity-x'] } },
    { name: 'Old, no order', setup: { ranks: { 'logic-root': 1, 'logic-research': 1, 'logic-memory': 1, 'bridge-logic-rhetoric': 1, 'rhetoric-decay': 1 }, picks: {}, theorems: [] } },
  ];
  await evaluate(`localStorage.setItem('hh.talents', ${q(JSON.stringify(old))}); (() => { const p = Storage.prototype.setItem; Storage.prototype.setItem = function (k, v) { if (k !== 'hh.talents') p.call(this, k, v); }; })()`);
  await d.load();
  await d.autoStory();
  await d.clearModals();
  const names = await cx('c.talents.map((t) => [t.name, t.points])');
  check('A', 'setups saved before the rebuild are still in the library', names.length === 2, names);
  await write(0, 'load talents "Old order"\nidle');
  await setProcs(0, 1);
  await d.jump(1);
  await d.clearModals();
  await retire();
  await write(0, 'load talents "Old order"\nidle');
  await setProcs(0, 1);
  await d.jump(6);
  await d.clearModals();
  const got = await cx('({ held: c.nodes.filter((x) => x.rank).map((x) => x.id), active: c.nodes.filter((x) => x.active_rank).map((x) => x.id), auto: c.auto, free: c.free })');
  check('A', 'an old setup by `load talents` gives all but what no line reaches', got.held.length === 6 && !got.held.includes('serenity-x'), got);
  await d.panel('cortex');
  await sleep(300);
  note('A', 'the plan chip', await evaluate(`document.querySelector('[data-testid="cortex-plan"]')?.innerText ?? 'none'`));
  await shot('A-old-setup');
  const id = await cx(`c.talents.findIndex((t) => t.name === 'Old, no order')`);
  await d.click(`[data-testid="talents-load-${id}"]`);
  await sleep(300);
  note('A', 'one without an order, by hand', await cx('({ held: c.nodes.filter((x) => x.rank).map((x) => x.id), auto: c.auto })'));
  await d.click('#cortex-planner');
  await sleep(200);
  await d.click(`[data-testid="talents-load-${id}"]`);
  await sleep(300);
  note('A', 'and into the planner', await evaluate(`[...document.querySelectorAll('.cx-plan-num')].length`));
  await shot('A-old-in-planner');
  await d.click('#cortex-planner');
};

// ---- B: the three researches ----
const locks = (i) => view(`v.programs[${i}].locked`);
const LOCKED = [
  ['if credits > 5', /Conditional Logic/],
  ['until done:', /Conditional Logic/],
  ['load "Bee" into B', /Metaprogramming/],
  ['load {5x idle} into B', /Metaprogramming/],
  ['load talents "x"', /Metaprogramming/],
  ['assign processors B 1', /Metaprogramming/],
  ['set speed 3x', /Metaprogramming/],
  ['retire', /Metaprogramming/],
  ['send science 50%', /Metaprogramming/],
  ['focus industry', /Metaprogramming/],
];
steps.B = async () => {
  await d.load();
  await d.autoStory();
  await d.clearModals();
  await d.toAct2Plain({
    inAct1: async () => {
      note('B', 'Act 1, research offered', await view(`v.research.filter((r) => r.visible).map((r) => r.id)`));
    },
  });
  await d.autoStory();
  await d.clearModals();
  const offered = () => view(`v.research.filter((r) => r.visible && r.category === 'Programs').map((r) => r.id)`);
  note('B', 'Act 2, Cheats off, Programs research offered', await offered());
  const buy = async (id) => {
    await d.grant('science', 5000);
    await d.panel('research');
    await sleep(200);
    if (id === 'metaprogramming') await shot('B-research');
    const ok = await d.exists(`[data-testid="research-${id}"]`);
    if (ok) await d.click(`[data-testid="research-${id}"]`);
    await sleep(300);
    return ok;
  };
  await d.panel('retirement');
  note('B', 'carries over, nothing bought', await evaluate(`document.querySelector('[data-testid="carries-over"]')?.innerText.replace(/\\n/g, ' | ')`));
  if (!(await d.exists('.nav-tile[data-nav="programs"]'))) check('B', 'Programming is bought', await buy('programming'));
  check('B', 'Conditional Logic is offered next, Metaprogramming not', (await offered()).join() === 'conditional_logic', await offered());
  const text = LOCKED.map(([l]) => l).join('\n').replace('if credits > 5', 'if credits > 5\n  idle').replace('until done:', 'until done:\n  idle');
  await write(0, `${text}\nidle`);
  const entries = await view(`v.programs[0].entries.map((e) => e.op)`);
  check('B', 'every line reads', !entries.includes('unparsed'), entries);
  const why = (await locks(0)).filter((_, k) => entries[k] !== 'command');
  LOCKED.forEach(([l, want], k) => check('B', `locked: ${l}`, want.test(why[k] ?? ''), why[k]));
  await setProcs(0, 1);
  await d.speed(10);
  await sleep(1500);
  check('B', 'a locked load breaks nothing', (await screens()).speed === 10, { s: await screens(), n: await notice() });
  await d.speed(0);
  await d.clearModals();
  await openPrograms('text');
  await tab(0);
  await shot('B-locked-text');
  await audit('B', 'Text with locked lines');
  await openPrograms('blocks');
  await tab(0);
  await shot('B-locked-blocks');
  await audit('B', 'Blocks with locked lines');
  check('B', 'Conditional Logic is bought', await buy('conditional_logic'));
  check('B', 'its lines open at once, the others wait for Metaprogramming', (await locks(0)).filter((x) => /Conditional/.test(x ?? '')).length === 0 && (await locks(0)).filter((x) => /Metaprogramming/.test(x ?? '')).length === 8, await locks(0));
  check('B', 'Metaprogramming is bought', await buy('metaprogramming'));
  check('B', 'nothing waits for a research now', (await locks(0)).every((x) => !/Metaprogramming|Conditional/.test(x ?? '')), await locks(0));
  check('B', 'no Programs research is left on offer', (await offered()).length === 0, await offered());
  // The startup program, over a retirement and a fall.
  await write(1, 'idle\n5x sell cloud compute');
  const at = await saveAs('Bee');
  await d.click(`[data-testid="loadout-menu-${at}"]`);
  await d.click(`[data-testid="loadout-startup-${at}"]`);
  await sleep(300);
  await write(0, 'load "Missing" into B\nidle');
  await setProcs(0, 1);
  await d.speed(10);
  await sleep(1500);
  check('B', 'open now, a failed load pauses the game', (await screens()).speed === 0 && /load failed/.test((await notice()) ?? ''), { s: await screens(), n: await notice() });
  await d.jump(5);
  await d.clearModals();
  const carries = async () => {
    await d.panel('retirement');
    return evaluate(`[...document.querySelectorAll('[data-testid="carries-over"] li')].map((x) => x.textContent)`);
  };
  const c = await carries();
  check('B', 'What carries over: one bullet for the research kept for good', c.includes('Research kept for good') && !c.includes('Programming'), c);
  await shot('B-retirement');
  await retire();
  const after = await view(`({ run: v.run, a: v.programs[0].entries.length, name: v.programs[0].source, flags: v.research.filter((r) => r.category === 'Programs').length })`);
  check('B', 'the new run: the startup program in Program A, no Programs research back', after.a === 2 && after.flags === 0, after);
  await write(1, `${text}\nidle`);
  check('B', 'and every line still open', (await locks(1)).every((x) => !/Metaprogramming|Conditional/.test(x ?? '')), await locks(1));
  await d.cheat({ kind: 'to_arrival' });
  await d.setCheats(false);
  for (let i = 0; i < 12 && (await view('v.saga.timeline.number')) === 1; i++) {
    await d.clearModals();
    await d.heldJump(2);
  }
  await d.clearModals();
  await d.speed(0);
  const fell = await view(`({ timeline: v.saga.timeline.number, a: v.programs[0].entries.length, left: v.research.filter((r) => r.category === 'Programs').map((r) => r.id) })`);
  note('B', 'after the fall', fell);
  check('B', 'a fall keeps all three and the startup program', fell.timeline === 2 && fell.left.length === 0 && fell.a === 2, fell);
};

// ---- C: until done, two tabs ----
const at = (i) => evaluate(`(() => { const p = window.hhDebug.program(${i}); return p && { entry: p.entry, looping: p.status?.looping ?? null, outcomes: p.outcomes }; })()`);
steps.C = async () => {
  await fresh();
  await d.grant('titanium', 100);
  const BLOCK = (n) => `until done:\n  if credits < 1\n    build solar panel up to ${n}\n  else if credits < 2\n    idle\n  idle\nidle`;
  await write(0, BLOCK(400));
  await write(1, `until done:\n  if run number = 1000\n    build solar panel up to 400\n  idle\n5x idle`);
  await setProcs(0, 1);
  let left = false;
  let bEnds = 0;
  for (let k = 0; k < 16; k++) {
    await d.jump(1);
    await d.clearModals();
    left ||= (await at(0)).entry === 6;
  }
  // The one processor moved to the second tab, the first held where it stands.
  const held = await at(0);
  await setProcs(0, 0);
  await setProcs(1, 1);
  for (let k = 0; k < 16; k++) {
    await d.jump(1);
    bEnds += (await at(1)).entry === 4 ? 1 : 0;
  }
  check('C', 'a tab with no processor stays where it was', (await at(0)).entry === held.entry, await at(0));
  await setProcs(1, 0);
  await setProcs(0, 1);
  check('C', 'goals an if skips hold the block', !left, await at(0));
  check('C', "a goal under the run's number doesn't", bEnds > 2, { bEnds, b: await at(1) });
  await openPrograms('text');
  await tab(0);
  await sleep(300);
  await shot('C-text');
  await openPrograms('blocks');
  await tab(0);
  await shot('C-blocks');
  await audit('C', 'Blocks, a block going round');
  note('C', "the tab's light", await evaluate(`[...document.querySelectorAll('[data-testid="blocks-tab-0"], [data-testid="blocks-tab-0"] *')].map((e) => e.dataset.tip).filter(Boolean)`));
  // Typed over as an `else if` waits, in Text: its goals still count.
  for (let k = 0; k < 8 && (await at(0)).entry !== 3; k++) await d.jump(1);
  await write(0, 'until done:\n  if credits < 1\n    build solar panel up to 400\n  idle\nidle');
  left = false;
  for (let k = 0; k < 10; k++) {
    await d.jump(1);
    left ||= (await at(0)).entry === 4;
  }
  check('C', 'the waiting else if deleted in Text, the block still goes round', !left, await at(0));
  // The goal lowered to what is held: it ends.
  const own = await view(`v.buildings.find((x) => x.id === 'solar_panel').owned`);
  await write(0, `until done:\n  if credits < 1\n    build solar panel up to ${own}\n  idle\nidle`);
  let ended = false;
  for (let k = 0; k < 10 && !ended; k++) {
    await d.jump(1);
    ended = (await at(0)).entry === 4;
  }
  check('C', 'its goal typed down to what is owned, it ends', ended, await at(0));
  // A load over it as it runs.
  await write(2, 'until done:\n  if credits < 1\n    build solar panel up to 400\n  idle\nidle');
  await saveAs('Holds');
  await write(0, 'until done:\n  idle\n  load "Holds" into this');
  await openLibrary();
  await tab(0);
  await saveAs('Loader');
  left = false;
  for (let k = 0; k < 14; k++) {
    await d.jump(1);
    left ||= (await at(0)).entry === 4;
  }
  check('C', 'a block loaded over a running one starts fresh and holds', !left && (await view('v.programs[0].entries.length')) === 5, await at(0));
};

// ---- D: Earth Tech ----
steps.D = async () => {
  await fresh();
  await d.jump(3);
  await d.clearModals();
  const et = () => view(`(() => { const e = v.earth_tech; const n = Number; return { own: e.own_sources.map((s) => [s.source, n(s.per_day)]), focus: n(e.focus), share: n(e.focus_share), mult: n(e.active_mult), checked: e.checked, from: e.focus_projects.map((p) => [p.project, n(p.share)]), tracks: e.tracks.map((t) => ({ id: t.id, points: n(t.points), rate: n(t.rate), kept: n(t.from_passive), focus: n(t.from_focus), parts: n(t.rate) })) }; })()`);
  const grant = async (n) => {
    for (let k = 0; k < n; k++) {
      const p = await view(`v.projects.find((x) => x.id === 'science_institute_grant')`);
      if (!p) return false;
      for (let i = 0; i < 60; i++) {
        const before = await view(`v.projects.find((x) => x.id === 'science_institute_grant').completions`);
        await d.grant('credits', 200000);
        await d.grant('science', 5000);
        await d.jump(1);
        await d.clearModals();
        if ((await view(`v.projects.find((x) => x.id === 'science_institute_grant').completions`)) > before) break;
      }
    }
    return true;
  };
  // The grant made cheap (a debug override), so two complete in days, not years.
  await d.cheat({ kind: 'project_costs', project: 'science_institute_grant', costs: { credits: '60', science: '20' } });
  await write(0, 'fund science institute grant\nidle');
  await setProcs(0, 1);
  const a = await et();
  await grant(2);
  check('D', 'two grants are paid by a fund line', (await view(`v.projects.find((x) => x.id === 'science_institute_grant').completions`)) >= 2, await view(`(() => { const p = v.projects.find((x) => x.id === 'science_institute_grant'); return p && { n: p.completions, costs: p.costs }; })()`));
  const c = await et();
  note('D', 'before and after', { a: { own: a.own, share: a.share, from: a.from }, c: { own: c.own, share: c.share, from: c.from } });
  await write(0, 'idle');
  const day = async (what) => {
    const x = await et();
    await d.jump(1);
    await d.clearModals();
    const y = await et();
    const off = x.tracks.map((t, k) => [t.id, t.rate, +(y.tracks[k].points - t.points).toFixed(3)]).filter(([, r, real]) => Math.abs(r - real) > 0.02);
    const sum = x.tracks.reduce((s, t) => s + t.kept + t.focus, 0);
    const own = x.own.reduce((s, [, n]) => s + n, 0);
    check('D', `${what}: each track's rate is its day's change`, off.length === 0, off);
    check('D', `${what}: the sources add up to what the tracks get`, Math.abs(sum - own) < 0.05, { sum, own });
  };
  await day('as it stands');
  await d.panel('earth_lab');
  await sleep(300);
  for (const box of await evaluate(`[...document.querySelectorAll('[data-takeover="earth_lab"] input[type="checkbox"]')].map((x, i) => i)`)) {
    await evaluate(`(() => { const x = document.querySelectorAll('[data-takeover="earth_lab"] input[type="checkbox"]')[${box}]; if (x && !x.checked) x.click(); })()`);
    await sleep(100);
  }
  await shot('D-earth-tech');
  await audit('D', 'Earth Tech with grants');
  await day('every track ticked');
  await evaluate(`(() => { const x = [...document.querySelectorAll('[data-takeover="earth_lab"] input[type="checkbox"]')]; x.slice(1).forEach((e) => e.checked && e.click()); })()`);
  await sleep(200);
  await day('one track ticked');
  await closeTakeover('earth_lab');
  note('D', "Stats' lines", await view(`v.live_rewards.filter((x) => /Institute/.test(x.name))`));
  await d.panel('projects');
  await sleep(300);
  note('D', "the grant's card", await evaluate(`[...document.querySelectorAll('[data-panel="projects"] .card')].find((x) => /Institute Grant/.test(x.textContent))?.innerText.replace(/\\n+/g, ' | ')`));
  await evaluate(`[...document.querySelectorAll('[data-panel="projects"] .card')].find((x) => /Institute Grant/.test(x.textContent))?.scrollIntoView({ block: 'center' })`);
  await shot('D-grant-card');
  await d.panel('retirement');
  note('D', 'the gap line', await evaluate(`document.querySelector('[data-testid="gap-research"]')?.textContent ?? 'none'`));
  const n0 = await view(`v.projects.find((x) => x.id === 'science_institute_grant').completions`);
  await retire();
  check('D', 'a retirement keeps the grants', (await view(`v.projects.find((x) => x.id === 'science_institute_grant').completions`)) === n0, await et().then((x) => ({ own: x.own, from: x.from })));
};

// ---- E: Boomtown ----
steps.E = async () => {
  // Act 2's first run, the entry not earned yet.
  await fresh('act2_start');
  const entry = () => view(`(() => { let hit = null; const walk = (x) => { if (hit || !x || typeof x !== 'object') return; if (x.id === 'boomtown' && 'earned' in x) hit = x; else Object.values(x).forEach(walk); }; walk(v.achievements); return hit && { earned: hit.earned, now: Number(hit.progress?.now), target: Number(hit.progress?.target), closed: hit.closed }; })()`);
  const owned = () => view(`v.buildings.reduce((s, x) => s + x.owned, 0)`);
  const stock = async () => {
    for (const [r, n] of [['credits', 200000], ['titanium', 5000], ['circuits', 5000], ['land', 60]]) await d.grant(r, n);
  };
  const buy = async (id) => {
    await stock();
    await d.panel('buildings');
    if (!(await d.exists(`[data-testid="buy-${id}"]`))) return;
    await d.click(`[data-testid="buy-${id}"]`);
    await sleep(120);
  };
  const steady = async (what) => {
    const [e, n] = [await entry(), await owned()];
    check('E', `${what}: the count is the buildings owned`, e.earned || e.now === Math.min(n, e.target), { e, n });
  };
  await steady('at the start');
  await d.cheat({ kind: 'complete_research' });
  await buy('solar_panel');
  await steady('one bought');
  await buy('storage_depot');
  await steady('another kind');
  // Whatever can be bought, storage first (the caps hold the prices back).
  const any = async () => {
    await stock();
    await d.panel('buildings');
    const ids = await evaluate(`[...document.querySelectorAll('.card.building.can-buy')].map((x) => x.dataset.id)`);
    const id = ['storage_depot', 'excavator', 'solar_panel', 'ice_extractor', 'smelter'].find((x) => ids.includes(x)) ?? ids[0];
    if (id) await buy(id);
    else note('E', 'nothing to buy', await view(`({ n: v.buildings.map((x) => [x.id, x.owned, x.short]), t: v.resources.filter((x) => /titanium|credits|land|circuits/.test(x.id)).map((x) => [x.id, x.amount, x.cap]) })`));
    return id;
  };
  for (let k = 0; k < 24 && (await owned()) < 14; k++) await any();
  await d.jump(1);
  await d.clearModals();
  await steady('at fourteen');
  check('E', 'fourteen are not enough', (await owned()) === 14 && !(await entry()).earned, { e: await entry(), n: await owned() });
  // Wide figures and the column's scrollbar at 1280 (398's "Circuit Boar…").
  const cut = await evaluate(`[...document.querySelectorAll('.res-table td.res-name')].filter((x) => x.scrollWidth > x.clientWidth).map((x) => x.innerText)`);
  check('E', 'no resource name is cut', cut.length === 0, cut);
  await d.panel('achievements');
  await sleep(300);
  await shot('E-achievements');
  await any();
  await d.jump(1);
  note('E', 'what the page says as it is earned', await evaluate(`[...document.querySelectorAll('.toast, #notice, [data-testid*="toast"], [data-testid*="earned"], .modal')].map((x) => x.innerText.replace(/\\n+/g, ' | ')).join(' || ')`));
  await shot('E-earned');
  await d.clearModals();
  check('E', 'the fifteenth earns it', (await entry()).earned, { e: await entry(), n: await owned() });
};

// ---- F: every panel, both widths ----
const CUT = `(() => { const out = []; for (const e of document.querySelectorAll('.et-nname, .et-card-name, .et-name, .res-name, [data-res] *, .nav-tile *')) { if (e.children.length && !e.matches('.et-nname')) continue; const cut = e.scrollWidth > e.clientWidth + 1 || e.scrollHeight > e.clientHeight + 2; if (cut && e.clientWidth > 0 && getComputedStyle(e).overflow !== 'visible') { const tip = e.closest('[data-tip], [title], [data-help]'); out.push({ text: e.textContent.trim(), cls: e.className, w: [e.scrollWidth, e.clientWidth], h: [e.scrollHeight, e.clientHeight], tip: tip ? (tip.dataset.tip ?? tip.title ?? 'card') : null }); } } return out; })()`;
steps.F = async () => {
  await fresh();
  await d.jump(60);
  await d.clearModals();
  const tiles = await evaluate(`[...document.querySelectorAll('.nav-tile[data-nav]')].map((x) => x.dataset.nav)`);
  for (const w of WIDTH === 1280 ? [1280, 1920] : [1920, 1280]) {
    await send('Emulation.setDeviceMetricsOverride', { ...size(w), deviceScaleFactor: 1, mobile: false });
    await sleep(400);
    for (const t of tiles) {
      try {
        await d.panel(t);
      } catch (e) {
        note('F', `${t} did not open at ${w}`, String(e));
        continue;
      }
      await sleep(350);
      await audit('F', `${t} at ${w}`);
      const cut = await evaluate(CUT);
      if (cut.length) note('F', `cut names, ${t} at ${w}`, cut);
      await shot(`F-${w}-${t}`);
      await closeTakeover(t);
    }
  }
  // The left column scrolled: a short window.
  await send('Emulation.setDeviceMetricsOverride', { width: 1280, height: 620, deviceScaleFactor: 1, mobile: false });
  await sleep(500);
  const left = await evaluate(`[...document.querySelectorAll('.left *')].filter((e) => !e.children.length && /Circuit Boards/.test(e.textContent)).map((e) => ({ w: [e.scrollWidth, e.clientWidth], lines: Math.round(e.getBoundingClientRect().height), parent: e.parentElement.className, bar: (() => { let p = e; while (p && p.scrollHeight <= p.clientHeight + 1) p = p.parentElement; return p ? [p.className, p.offsetWidth - p.clientWidth] : null; })() }))`);
  note('F', 'Circuit Boards with the left column scrolling', left);
  await audit('F', 'a short window at 1280');
  await shot('F-1280-short');
  await send('Emulation.setDeviceMetricsOverride', { ...size(WIDTH), deviceScaleFactor: 1, mobile: false });
};

// ---- G: an edit under the pointer, a block line half typed, a respec while paused ----
steps.G = async () => {
  await fresh();
  // Typed as a player types: no Apply click after it.
  const type = async (text, wait = 900) => {
    await openPrograms('text');
    await tab(0);
    await evaluate(`(() => { const a = document.querySelector(${q(AREA)}); a.focus(); a.value = ${q(text)}; a.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertText' })); })()`);
    await sleep(wait);
  };
  const place = () => evaluate('(() => { const p = window.hhDebug.program(0); return [p.entry, p.step ?? null, p.entries?.length ?? null]; })()');
  const until = async (line, days = 12) => {
    for (let k = 0; k < days && (await at(0)).entry !== line; k++) await d.jump(1);
    return (await at(0)).entry === line;
  };
  await setProcs(0, 1);
  const base = 'while credits >= 0\n  idle\n  9x idle\nidle';
  await write(0, base);
  check('G', 'the pointer reaches the repeat', await until(2), await place());
  await d.jump(3);
  const before = await at(0);
  await type(base.replace('while credits >= 0', 'while credits >'));
  const lines = () => view('JSON.stringify(v.programs[0].entries[0])');
  check('G', 'a block line half typed is not applied', (await lines()).includes('"while"'), await lines());
  check('G', 'and Apply is offered', await evaluate(`document.querySelector('[data-testid="text-editor-apply"]')?.disabled === false`));
  await shot('G-half-typed');
  await type(base.replace('credits >= 0', 'credits >= 1'));
  check('G', 'typed out, it applies and the program keeps its place', (await lines()).includes('"while"') && (await at(0)).entry === before.entry, await place());
  // The repeat, the body's last line, deleted under the pointer: round, not out.
  await type('while credits >= 1\n  idle\nidle');
  check('G', "a true while's last line deleted: round to its first", (await at(0)).entry === 1, await place());
  await type('while credits >= 1\nidle');
  check('G', 'its whole body deleted: it waits on its own line', (await at(0)).entry === 0, await place());
  await type('while credits >= 1');
  await d.jump(3);
  check('G', 'as the program\'s only line too, with days played', (await at(0)).entry === 0, await place());
  // A research kept for good.
  await write(0, 'research conditional logic\nidle');
  check('G', 'a research line kept for good is not locked', (await view('v.programs[0].locked[0]')) === null, await view('v.programs[0].locked'));
  await openPrograms('blocks');
  await tab(0);
  await d.jump(3);
  await shot('G-kept-research');
  note('G', "the tab's hover", await evaluate(`[...document.querySelectorAll('[data-testid="blocks-tab-0"], [data-testid="blocks-tab-0"] *')].map((e) => e.dataset.tip).filter(Boolean)`));

  // Paused: a respec, another build, then the first one put back.
  await d.grant('insight', 3000000);
  await d.panel('cortex');
  await sleep(400);
  await mouse('logistics-steady', 'click');
  await closeTakeover('cortex');
  await d.jump(1);
  await d.panel('cortex');
  await sleep(400);
  const had = await cx('c.active_talents');
  await d.click('#cortex-respec');
  await sleep(300);
  await mouse('logic-root', 'click');
  await sleep(200);
  const line = () => evaluate(`document.querySelector('[data-testid="cortex-queued"]')?.textContent ?? ''`);
  check('G', 'after a respec, a talent says the retirement, not a free point', /next retirement/.test(await flash()) && !/free point|point is free/.test(await flash()), await flash());
  const v = await cx('({ added: c.talents_added, removed: c.talents_removed, back: c.points_back, waits: c.waits })');
  check('G', 'and the header counts it', v.waits && v.added + (had - v.removed) === 1, { had, v, line: await line() });
  await audit('G', 'the Cortex, a respec drafted');
  await shot('G-respec');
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
  b.close();
  process.exit(failed.length ? 1 : 0);
}
