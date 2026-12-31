// 617's bug hunt driver: what 585-616 changed, driven through the page's own controls. Against a
// `vite preview` (HH_URL), from the repo root:
//   HH_URL=http://localhost:<port>/ HH_ONLY=ABCDEFGH node experiments/results/617_bug_hunt/hunt.mjs
// HH_WIDTH (default 1280), HH_THEME (light|dark). Output (shots, log) goes to
// out/617_bug_hunt/hunt/<width>-<theme>/. Exit 1 on a FAIL. A step's state is built in Node by the
// page's own engine (web/scripts/engine.mjs) and served as the Mid-Act 2 start. Steps:
//  A  Click-to-fix (615, 616): paused and at 10x, clicked twice, after typing above the line, in a long
//     scrolled draft, each undone by one Ctrl+Z; a warned text
//  B  Blocks' Edit box and text boxes (607, 616): Esc, a refused line, a row that moves under it
//  C  a save the engine can't read (one from before 609): set aside with a notice, the Library and settings kept
//  D  a fall (605, 609, 612): battle paused, reloaded in each phase, keys mashed; Busy Skies after the summary
//  E  a later timeline's wave beaten at 10x (612): the battle's speeds, a reload, the game's speed after
//  G  D again, the quests before Busy Skies done, so the fall opens it
//  H  about a minute at 3x by hand: a program running, a panel's buttons clicked every 5 s, each audited
//  F  every tile of three starts, audited: Mid-Act 2, timeline 1 with scouts, a short base
// C reads a save from before 609, HH_OLD (default out/617_bug_hunt/old/mid_act2.json), made by
//   git show 6874d66e^:web/public/checkpoints/mid_act2.json
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { launch, driver, capture, sleep, q, TAKEOVER_TILES } from '../../../web/scripts/cdp.mjs';
import { AUDIT } from '../../../web/scripts/audit.mjs';
import { start, act, edit, days } from '../../../web/scripts/engine.mjs';

const WIDTH = Number(process.env.HH_WIDTH ?? 1280);
const THEME = process.env.HH_THEME ?? 'light';
const ONLY = process.env.HH_ONLY ?? 'ABCDEFGH';
const here = resolve(`out/617_bug_hunt/hunt/${WIDTH}-${THEME}`);
mkdirSync(here, { recursive: true });
const url = process.env.HH_URL;
if (!url) throw new Error('HH_URL: a vite preview of a static build');
const b = await launch({ width: WIDTH, height: WIDTH >= 1920 ? 1080 : 800, emulate: true, profileRoot: resolve(here, `profile-${ONLY}`), log: true, portBase: Number(process.env.PORT_BASE ?? 9900) });
const { evaluate, send } = b;
const d = driver(b, { url: `${url}?dev`, settle: 700, readyMs: 60000 });

const out = [];
const say = (...x) => {
  const line = x.map((y) => (typeof y === 'string' ? y : JSON.stringify(y) ?? '')).join(' ');
  out.push(line);
  console.log(line.slice(0, 1500));
};
let failed = 0;
const check = (step, name, ok, detail = '') => {
  if (!ok) failed++;
  say(ok ? 'PASS' : 'FAIL', `${step}:`, name, ok ? '' : detail);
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
const has = (sel) => evaluate(`!!document.querySelector(${q(sel)})`);
await send('Page.addScriptToEvaluateOnNewDocument', { source: `try { localStorage.setItem('hh.theme', ${q(THEME)}); } catch {}` });

let served = null;
/** Loads `state` in the page, as the Mid-Act 2 start. */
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
const AREA = `document.querySelector('[data-testid="text-editor-area"]')`;
const text = () => evaluate(`${AREA}.value`);
const fixAt = (nth = 0) =>
  evaluate(`(() => { const e = [...document.querySelectorAll('[data-testid="line-fix"]')].at(${nth}); if (!e) return null; const r = e.getBoundingClientRect(); return { x: r.x + 15, y: r.y + r.height / 2, text: e.textContent }; })()`);
const undo = async () => {
  await d.press('z', { modifiers: 2, commands: ['undo'] });
  await sleep(500);
};
const speedOf = () => evaluate(`document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed ?? null`);
/** What stands over the game, in a word. */
const over = () =>
  evaluate(`(() => {
    if (document.querySelector('[data-testid="arrival-battle"]')) return 'battle';
    const s = document.querySelector('[data-testid="scene"]'); if (s) return 'scene:' + s.dataset.scene;
    const m = document.querySelector('[data-testid="story-modal"]'); if (m) return 'story:' + m.dataset.quest;
    if (document.querySelector('[data-testid="timeline-summary"]')) return 'timeline-summary';
    return document.querySelector('[data-testid="summary"]') ? 'summary' : 'game';
  })()`);

const STEPS = {
  async A() {
    await serve(start('mid_act2'));
    await d.writeProgram(0, 'idle\nintrospct\nidle');
    let f = await fixAt();
    check('A', 'a misspelling has its fix', f?.text === 'introspect', f);
    if (!f) return;
    await d.clickAt(f.x, f.y, { clicks: 2 });
    await sleep(600);
    check('A', 'a double click fixes once', (await text()) === 'idle\nintrospect\nidle', await text());
    await undo();
    check('A', 'one undo takes it back', (await text()) === 'idle\nintrospct\nidle', await text());
    // At 10x, the program unapplied.
    await d.speed(10);
    await sleep(600);
    f = await fixAt();
    check('A', 'the fix stands while running', !!f, await text());
    if (f) {
      await d.clickAt(f.x, f.y);
      await sleep(1200);
      check('A', 'a fix clicked at 10x stays in the draft', (await text()).includes('introspect'), await text());
      note('A', 'speed after', await speedOf(), 'applied', await view('v.programs[0].entries.map((e) => e.command ?? e.op)'), await inner('[data-testid="text-editor-status"]'));
    }
    await d.speed(0);
    // Typed above the line, then its fix clicked before the parse catches up.
    await d.writeProgram(0, 'idle\nintrospct\nidle');
    f = await fixAt();
    await evaluate(`(() => { const a = ${AREA}; a.focus(); a.setSelectionRange(0, 0); document.execCommand('insertText', false, 'idle\\n'); document.querySelector('[data-testid="line-fix"]')?.click(); })()`);
    await sleep(700);
    check('A', 'a click on a stale fix breaks nothing', ['idle\nidle\nintrospct\nidle', 'idle\nidle\nintrospect\nidle'].includes(await text()), await text());
    // A missing variable, the 0 typed over, in a long scrolled draft.
    const long = [...Array(60)].map((_, i) => (i === 50 ? 'build excavator up to GOAL_COUNT' : 'idle')).join('\n');
    await d.writeProgram(0, long);
    await evaluate(`${AREA}.scrollTop = 9999`);
    await sleep(300);
    f = await fixAt();
    check('A', 'a missing variable has its fix', !!f && /var GOAL_COUNT = 0/.test(f.text), f);
    if (f) {
      await d.clickAt(f.x, f.y);
      await sleep(400);
      await d.type('12');
      await sleep(700);
      check('A', 'the start value is typed over', (await text()).startsWith('var GOAL_COUNT = 12\n'), (await text()).slice(0, 60));
      const seen = await evaluate(`(() => { const a = ${AREA}; return [a.scrollTop, a.selectionStart]; })()`);
      check('A', 'the value typed is on screen', seen[0] < 40, seen);
    }
    await shot('fix-long');
    // 616's warning.
    await d.writeProgram(0, 'var GOAL = "max ideology"\nif GOAL = "max ideolgy" or GOAL = "x":\n  idle');
    f = await fixAt();
    note('A', 'two texts, one near:', f?.text ?? null, await evaluate(`[...document.querySelectorAll('.te-notes .te-row')].map((n) => n.textContent)`));
    await audit('A', 'Text with a warning');
    // A tab switched with an unapplied fix, and back.
    await d.writeProgram(0, 'introspct');
    await d.writeProgram(1, 'idle');
    await d.programTab(0);
    await sleep(400);
    check('A', 'a red draft stands over a tab switch', /introspct/.test(await text()), await text());
  },
  async B() {
    await serve(start('mid_act2'));
    await d.writeProgram(0, 'var AXIS_N = 6\nvar GOAL = "a"\nAXIS_N = AXIS_N * 2\nif GOAL = "a":\n  idle\nintrospect');
    await d.click('[data-testid="mode-blocks"]');
    await sleep(500);
    const line = (k) => view(`v.programs[0].entries[${k}]`);
    const open = async () => {
      await d.click('.block-lines [data-testid="line-edit"]');
      await sleep(300);
    };
    const boxed = () => has('.block-lines [data-line-text]');
    await open();
    check('B', 'Edit opens a focused box', (await boxed()) && (await evaluate(`document.activeElement?.matches('[data-line-text], [data-line-text] *')`)));
    await evaluate(`document.activeElement.select()`);
    await d.type('AXIS_N = AXIS_N / 0');
    await d.press('Enter', { text: '\r' });
    await sleep(500);
    check('B', 'a refused line stays open with why', await boxed(), await inner('.block-lines'));
    note('B', 'refusal', await inner('.block-lines .line:nth-child(3)'));
    await shot('refused');
    await d.press('Escape');
    await sleep(400);
    check('B', 'Esc closes it unchanged', !(await boxed()) && JSON.stringify((await line(2)).value) === '{"mul":"2.000000"}', await line(2));
    check('B', 'and leaves the Programs view open', await has('[data-takeover="programs"]'));
    await open();
    await evaluate(`document.activeElement.select()`);
    await d.type('AXIS_N = AXIS_N / 4');
    await d.speed(10);
    await sleep(900);
    await d.speed(0);
    note('B', 'typed, then the speed clicked:', await line(2), 'box', await boxed());
    check('B', 'the typed line is kept', JSON.stringify((await line(2)).value) === '{"div":"4.000000"}' || (await boxed()), await line(2));
    await audit('B', 'Blocks with variables');
    await shot('blocks');
  },
  async C() {
    const old = JSON.parse(readFileSync(process.env.HH_OLD ?? 'out/617_bug_hunt/old/mid_act2.json', 'utf8')).state;
    for (const [name, change] of [
      ['plain', () => {}],
      ['with placeholders', (g) => { g.saga.vault = { tachyon: '50.000000' }; g.run.resources.tachyon = '5.000000'; g.career.completed_quests.push('qrules_for_building'); }],
    ]) {
      await d.load();
      await serve(start('mid_act2'));
      await d.writeProgram(0, 'introspect');
      const saved = `Kept ${name.length}`;
      await d.saveProgram(saved);
      await sleep(1500);
      const g = typeof old === 'string' ? JSON.parse(old) : structuredClone(old);
      change(g);
      await evaluate(`(() => { const s = JSON.parse(localStorage.getItem('hh.save')); s.state = ${q(JSON.stringify(g))}; localStorage.setItem('hh.save', JSON.stringify(s)); window.dispatchEvent(new StorageEvent('storage', { key: 'hh.save' })); })()`);
      await d.load();
      await sleep(600);
      note('C', name, 'notice:', await inner('#notice'), 'over:', await over());
      check('C', `${name}: a notice says so`, /could not be loaded/.test(await inner('#notice')), await inner('#notice'));
      await shot(`old-${name.replace(/ /g, '-')}`);
      await d.clearModals();
      const lib = await evaluate(`JSON.stringify(Object.fromEntries(Object.entries(localStorage))).includes(${q(saved)})`);
      check('C', `${name}: the Library is kept`, lib);
      await d.menuTab('saves');
      await sleep(400);
      await audit('C', `Saves, ${name}`);
      note('C', (await inner('[data-panel="menu"]')).slice(0, 700));
      await shot(`saves-${name.replace(/ /g, '-')}`);
    }
  },
  async D(step = 'D', done = []) {
    // Timeline 1, a small fleet, the arrival tomorrow. `done`: main quests finished before it.
    let s = start('act2_start');
    s = edit(s, (g) => {
      g.career.completed_quests = [...new Set([...g.career.completed_quests, ...done])].sort();
      g.saga.timeline.day = g.saga.timeline.arrival - 2;
      g.run.resources.boredom = '0.000000';
    });
    await serve(s);
    await d.cheat({ kind: 'warships', count: 14 });
    await d.clearModals();
    await d.speed(10);
    for (let i = 0; i < 40 && (await over()) !== 'battle'; i++) {
      const o = await over();
      if (o !== 'game') await d.clearModals({ max: 1, until: async () => (await over()) === 'battle' });
      if ((await speedOf()) === '0' && (await over()) === 'game') await d.speed(10);
      await sleep(250);
    }
    check(step, 'the battle opens', (await over()) === 'battle', await over());
    await d.press(' ', { text: ' ' });
    await sleep(400);
    await shot('fall-paused');
    note(step, 'battle bar', await inner('[data-testid="speed-bar"]'), await speedOf());
    await audit(step, 'the battle, paused');
    await sleep(1200);
    await d.load();
    check(step, 'a reload keeps the battle', (await over()) === 'battle', await over());
    await d.click('[data-testid="battle-skip"]');
    await sleep(1500);
    await shot('fall-ended');
    await audit(step, 'the battle, ended');
    const seen = ['battle'];
    await d.click('[data-testid="arrival-continue"]');
    for (let i = 0; i < 40; i++) {
      await sleep(350);
      const o = await over();
      if (o !== seen.at(-1)) {
        seen.push(o);
        await shot(`fall-${o.replace(/\W/g, '-')}`);
        await audit(step, o);
        note(step, o, (await inner('[data-testid="scene"], [data-testid="story-modal"], [data-testid="timeline-summary"]')).slice(0, 900));
        if (o === 'timeline-summary' || o.startsWith('story')) {
          await sleep(1200);
          await d.load();
          check(step, `a reload at ${o} comes back to it`, (await over()) === o, await over());
        }
      }
      if (o === 'game') break;
      await d.press('Enter', { text: '\r' });
      if ((await over()) === o) await d.clearModals({ max: 1 });
    }
    note(step, 'order', seen);
    const sum = seen.indexOf('timeline-summary');
    const busy = seen.indexOf('story:qearths_armada');
    check(step, 'Busy Skies comes after the summary', done.length ? busy > sum : busy < 0, seen);
    note(step, 'year', await d.year(), 'timeline', await view('v.saga.timeline?.number'), 'quest', await view('v.quest?.title'), 'speed', await speedOf());
    check(step, 'timeline 2 starts in 2120', (await d.year()) === 2120, await d.year());
  },
  async G() {
    await STEPS.D('G', ['qexperiments_service', 'qartificial_cognition', 'qparallel_processing', 'qletting_go', 'qfeed_the_yards', 'qbase_runs_itself']);
  },
  async E() {
    let s = start('mid_act2');
    s = edit(s, (g) => {
      g.saga.timeline.day = g.saga.timeline.arrival - 2;
      g.run.resources.boredom = '0.000000';
    });
    await serve(s);
    await d.cheat({ kind: 'warships', count: 200 });
    await d.clearModals();
    await d.speed(10);
    for (let i = 0; i < 40 && (await over()) !== 'battle'; i++) {
      if ((await over()) !== 'game') await d.clearModals({ max: 1, until: async () => (await over()) === 'battle' });
      if ((await speedOf()) === '0' && (await over()) === 'game') await d.speed(10);
      await sleep(250);
    }
    check('E', 'wave 1 opens', (await over()) === 'battle', await over());
    const day = () => view('v.saga.timeline.day');
    await d.click('[data-testid="speed-bar"] button[data-speed="0"]');
    const d0 = await day();
    await sleep(1500);
    check('E', 'the calendar stands under a paused battle', (await day()) === d0, [d0, await day()]);
    await shot('wave-paused');
    // Another screen under the paused battle, and back.
    await d.panel('resources').catch((e) => note('E', String(e)));
    await sleep(400);
    note('E', 'in Resources', await inner('[data-testid="speed-bar"]'), await speedOf(), 'over', await over());
    await shot('wave-elsewhere');
    await d.panel('space').catch((e) => note('E', String(e)));
    await sleep(400);
    note('E', 'back on Space', await speedOf(), 'over', await over());
    await sleep(1000);
    await d.load();
    await sleep(800);
    check('E', 'a reload keeps the battle paused, and the calendar', (await over()) === 'battle' && (await speedOf()) === '0' && (await day()) === d0, [await over(), await speedOf(), await day()]);
    await d.click('[data-testid="speed-bar"] button[data-speed="1"]');
    await sleep(300);
    await d.load();
    await sleep(800);
    check('E', 'and one running comes back running', (await over()) !== 'battle' || (await speedOf()) !== '0', await speedOf());
    await shot('wave-reloaded');
    if (await has('[data-testid="battle-skip"]')) await d.click('[data-testid="battle-skip"]');
    await sleep(1500);
    if (await has('[data-testid="arrival-continue"]')) await d.click('[data-testid="arrival-continue"]');
    await sleep(700);
    note('E', 'after Continue', await over(), await speedOf());
    const d1 = await day();
    await sleep(1500);
    check('E', 'the calendar runs again after the battle', (await day()) > d1 || (await over()) !== 'game', [d1, await day(), await over(), await speedOf()]);
  },
  async H() {
    // A few minutes at real speed, by hand: commands clicked, a program running, land bought, each screen read.
    // Mid-Act 2 with the Telescope run's base under it.
    const base = JSON.parse(start('telescope_run')).run;
    await serve(edit(start('mid_act2'), (g) => {
      g.run.research = [...new Set([...g.run.research, ...base.research, 'trade_promotion'])].sort();
      for (const k of ['buildings', 'paid', 'land_bought', 'pads']) g.run[k] = base[k];
      for (const k of ['land', 'processors', 'he3', 'titanium', 'regolith', 'energy']) g.run.resources[k] = base.resources[k];
      g.run.resources.credits = '3000.000000';
    }));
    await d.writeProgram(0, 'var COUNT = 1\nuntil done:\n  promote titanium\n  COUNT = COUNT * 1.5\nif total processors > 0:\n  launch pads\nload pads\nintrospect');
    // The + beside "0 assigned (N free)", twice.
    for (let i = 0; i < 2; i++) {
      await evaluate(`(() => { const row = [...document.querySelectorAll('*')].filter((e) => /assigned \\(\\d+ free\\)/.test(e.textContent)).at(-1); for (let p = row; p; p = p.parentElement) { const b = [...p.querySelectorAll('button')].find((x) => x.textContent.trim() === '+'); if (b) return b.click(); } })()`);
      await sleep(300);
    }
    check('H', 'processors on Program A', (await view('v.programs[0].processors')) >= 2, await view('v.programs[0].processors'));
    await d.speed(3);
    const began = await view('v.day');
    for (const t of ['buildings', 'commands', 'launch_pads', 'programs', 'space', 'projects', 'resources', 'stats', 'earth_lab', 'story']) {
      await d.panel(t).catch((e) => note('H', t, String(e).slice(0, 200)));
      // Each enabled button of the panel but those that end the run or erase, at most three.
      const clicked = await evaluate(`(() => { const all = [...document.querySelectorAll('[data-panel="${t}"] button:not([disabled])')].filter((e) => e.offsetParent && !/retire|reset|erase|new game|delete|disable|sell/i.test(e.textContent + (e.title ?? ''))).slice(0, 3); all.forEach((e) => e.click()); return all.map((e) => e.textContent.trim().slice(0, 40)); })()`);
      await sleep(5000);
      note('H', t, 'clicked', clicked, 'day', await view('v.day'), 'over', await over());
      if ((await over()) !== 'game') await d.clearModals();
      if ((await speedOf()) === '0') await d.speed(3);
      await shot(`play-${t}`);
      await audit('H', `playing, ${t}`);
      if (TAKEOVER_TILES.includes(t)) await d.closeTakeover(t).catch(() => {});
    }
    check('H', 'days passed', (await view('v.day')) > began + 60, [began, await view('v.day')]);
  },
  async F() {
    const t1 = edit(start('act2_start'), (g) => { g.run.resources.boredom = '0.000000'; });
    let scouts = t1;
    // To the first day with two scouts here (from 2160).
    for (let i = 0; i < 2000 && (JSON.parse(scouts).saga.timeline.swarm?.scouts?.length ?? 0) < 2; i++) scouts = edit(days(scouts, 20), (g) => { g.run.resources.boredom = '0.000000'; g.saga.timeline.swarm.ships = []; });
    const short = edit(start('mid_act2'), (g) => {
      const own = (n) => ({ owned: n, active: n, bonus: 0, free: n, unpaid: 0 });
      Object.assign(g.run.buildings, { solar_panel: own(4), fuel_cell: own(6), electrolysis_plant: own(3), ice_extractor: own(6), data_center: own(5), excavator: own(12), refinery: own(4), smelter: own(5) });
      Object.assign(g.run.resources, { energy: '3.000000', propellant: '0.000000' });
    });
    for (const [name, s, n] of [['mid', start('mid_act2'), 0], ['scouts', scouts, 0], ['short', short, 5]]) {
      await serve(s);
      if (n) await d.jump(n);
      await d.clearModals();
      const tiles = await evaluate(`[...document.querySelectorAll('.nav-tile[data-nav]')].map((e) => e.dataset.nav)`);
      for (const t of tiles) {
        await d.panel(t).catch((e) => check('F', `${name} ${t} opens`, false, String(e)));
        await sleep(350);
        await shot(`${name}-${t}`);
        await audit('F', `${name} ${t}`);
        const sel = TAKEOVER_TILES.includes(t) ? `[data-takeover="${t}"]` : `[data-panel="${t}"]`;
        writeFileSync(resolve(here, `${name}-${t}.txt`), await evaluate(`document.querySelector(${q(sel)})?.innerText ?? ''`));
        if (TAKEOVER_TILES.includes(t)) await d.closeTakeover(t).catch(() => {});
      }
    }
  },
};

for (const k of ONLY) {
  say('----', k);
  const before = b.errors.length;
  try {
    if (k === ONLY[0]) await d.load();
    await d.cheats().catch(() => {});
    await STEPS[k]();
  } catch (e) {
    check(k, 'the step ran', false, String(e.stack ?? e).slice(0, 900));
    await shot('broke');
  }
  check(k, 'no page errors', b.errors.length === before, b.errors.slice(before, before + 4));
}
writeFileSync(resolve(here, `${ONLY}.log`), out.join('\n'));
await b.close();
console.log(failed ? `FAILED ${failed}` : 'PASSED');
process.exit(failed ? 1 : 0);
