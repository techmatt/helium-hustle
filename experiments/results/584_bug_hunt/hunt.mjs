// 584's bug hunt driver: what 571-583 changed, driven through the page's own controls. Against a
// `vite preview` (HH_URL), from the repo root:
//   HH_URL=http://localhost:<port>/ HH_ONLY=ABCDEFGH node experiments/results/584_bug_hunt/hunt.mjs
// HH_WIDTH (default 1280), HH_THEME (light|dark). Output (shots, log text) goes to
// out/584_bug_hunt/hunt/<width>-<theme>/. Exit 1 on a FAIL. A step's state is built in Node by the
// page's own engine (web/scripts/engine.mjs) and served as the Mid-Act 2 start. Steps:
//  A  Overclock (577): both commands to the limit, the cards, breakdown, Stats and Commands beside
//     what the day did, with the talent and Overclock Boost
//  B  Meditation Gardens (577): some switched off, run by a program, short of energy: the card,
//     Dream's card and what a Dream takes off
//  C  Compact (578): a long program, short windows, takeovers, a shrinking program, a tab switch,
//     a reload
//  D  the main quest line (582): a save from the old order, a quest finished by the Retire itself, a
//     win that skips quests, each popup in turn
//  E  a skipped line's reason (581) while its block is edited, in every place
//  F  Fringe Research (582) when a retirement's gap passes 2140
//  G  Overclock (577) with Overclock Boost and the talent, then short of regolith: what the cards say
//     beside what the day made and used
//  H  a line dragged in the Compact window, a breakpoint there, and 20 s at 1x, 10x and 50x
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { launch, driver, capture, sleep, q, TAKEOVER_TILES } from '../../../web/scripts/cdp.mjs';
import { AUDIT } from '../../../web/scripts/audit.mjs';
import { start, act, edit } from '../../../web/scripts/engine.mjs';

const WIDTH = Number(process.env.HH_WIDTH ?? 1280);
const THEME = process.env.HH_THEME ?? 'light';
const ONLY = process.env.HH_ONLY ?? 'ABCDEFGH';
const here = resolve(`out/584_bug_hunt/hunt/${WIDTH}-${THEME}`);
mkdirSync(here, { recursive: true });
const url = process.env.HH_URL;
if (!url) throw new Error('HH_URL: a vite preview of a static build');
const HEIGHT = WIDTH >= 1920 ? 1080 : 800;
const b = await launch({ width: WIDTH, height: HEIGHT, emulate: true, profileRoot: resolve(here, `profile-${ONLY}`), log: true, portBase: Number(process.env.PORT_BASE ?? 9300) });
const { evaluate, send } = b;
const d = driver(b, { url: `${url}?dev`, settle: 700, readyMs: 60000 });

const out = [];
const say = (...x) => {
  const line = x.map((y) => (typeof y === 'string' ? y : JSON.stringify(y) ?? '')).join(' ');
  out.push(line);
  console.log(line.slice(0, 1200));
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
const look = async (step, tile, name = tile) => {
  await d.panel(tile);
  await sleep(500);
  await shot(name);
  await audit(step, name);
  const text = await inner(TAKEOVER_TILES.includes(tile) ? `[data-takeover="${tile}"]` : `[data-panel="${tile}"]`);
  if (TAKEOVER_TILES.includes(tile)) await d.closeTakeover(tile).catch(() => {});
  return text;
};
const hover = async (find) => {
  const p = await evaluate(`(() => { const e = ${find}; if (!e) return null; e.scrollIntoView({ block: 'center' }); const r = e.getBoundingClientRect(); return [r.left + Math.min(r.width / 2, 40), r.top + r.height / 2]; })()`);
  if (!p) return '(nothing to hover)';
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 3, y: 3 });
  await sleep(100);
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: p[0], y: p[1] });
  await sleep(450);
  return flat(await evaluate(`[...document.querySelectorAll('.hc-tip, .help-card, [role="tooltip"]')].map((e) => e.innerText).join(' || ')`));
};
/** What stands on screen, read through page by page. */
const read = async (name) => {
  const seen = [];
  for (let i = 0; i < 30; i++) {
    await sleep(350);
    const s = await evaluate(`(() => {
      const sum = document.querySelector('[data-testid="summary"]');
      const scene = document.querySelector('[data-testid="scene"]');
      if (scene) return { scene: scene.dataset.scene, text: scene.innerText.replace(/\\s+/g, ' ') };
      const m = document.querySelector('[data-testid="story-modal"]');
      if (m) return { quest: m.dataset.quest, kind: m.dataset.kind, text: m.innerText.replace(/\\s+/g, ' ') };
      return sum ? { summary: true, text: sum.innerText.replace(/\\s+/g, ' ') } : null;
    })()`);
    if (!s) break;
    seen.push(s);
    if (name) {
      await shot(`${name}-${seen.length}`);
      await audit(name, `popup ${seen.length} (${s.scene ?? s.quest ?? 'summary'})`);
    }
    if (s.summary) await d.clearModals({ max: 1 });
    else await d.click(s.scene ? '[data-testid="scene"]' : '[data-testid="story-next"]');
  }
  return seen;
};
const brief = (pages) => pages.map((p) => (p.summary ? 'summary' : p.scene ?? `${p.quest}/${p.kind}`)).join(' > ');
const own = (n) => ({ owned: n, active: n, bonus: 0, free: n, unpaid: 0 });
const MAIN = ['qpower_boot_sequence', 'qsmelting', 'qfirst_shipment', 'qfull_load', 'qtrade', 'qa_voice', 'qdeep_space_telescope', 'qexperiments_service', 'qartificial_cognition', 'qparallel_processing', 'qletting_go', 'qfeed_the_yards', 'qearths_armada', 'qbase_runs_itself'];
const SIDE = ['qfull_cluster', 'qthree_voices', 'qknow_thyself', 'qship_of_your_own', 'qknown_on_earth', 'qearly_warning', 'qcharged_start', 'qbig_launch', 'qelectric_sheep'];
/** Mid-Act 2's start at main quest `quest`, with a base. */
const at = (quest, more = () => {}) =>
  edit(start('mid_act2'), (g) => {
    const i = quest ? MAIN.indexOf(quest) : MAIN.length;
    const done = new Set([...g.career.completed_quests.filter((x) => !MAIN.includes(x)), ...SIDE]);
    for (const p of g.run.programs) Object.assign(p, { entries: [], entry: 0, step: 0 });
    for (const x of MAIN.slice(0, i)) done.add(x);
    g.career.completed_quests = [...done].sort();
    // 595: the run counts for a quest that was open as it began.
    if (['qletting_go', 'qbase_runs_itself'].includes(quest)) g.run.quest_at_start = quest;
    g.run.buildings = { ...g.run.buildings, data_center: own(8), solar_panel: own(40), battery: own(10), storage_depot: own(20), excavator: own(10), refinery: own(2), smelter: own(2) };
    g.run.research = [...new Set([...g.run.research, 'dream_protocols'])].sort();
    Object.assign(g.run.resources, { energy: '400.000000', credits: '5000.000000', processors: '8.000000', science: '3000.000000', regolith: '500.000000', he3: '100.000000' });
    more(g);
  });
const reach = (g, ...ids) => {
  for (const id of ids) g.saga.timeline.earth_tech.reached[id] = 0;
};
const steps = {};

steps.A = async () => {
  await serve(at('qearths_armada', (g) => reach(g, 'overclocking')));
  await d.writeProgram(0, 'overclock mining');
  await d.writeProgram(1, 'overclock factories');
  await d.closeTakeover('programs');
  await d.editSave(`(g) => { g.run.programs[0].processors = 2; g.run.programs[1].processors = 2; }`);
  await d.speed(0);
  const shown = () => view(`({ day: v.day, oc: v.overclocks, exc: v.buildings.find((x) => x.id === 'excavator').lines, ref: v.buildings.find((x) => x.id === 'refinery').lines, notes: v.breakdown.filter((x) => x.overclocks.length).map((x) => [x.resource, x.overclocks, x.rows]) })`);
  for (const n of [1, 2, 3, 4]) {
    await d.jump(n === 4 ? 12 : 1);
    await d.clearModals();
    note('A', `after ${n}`, await shown());
  }
  note('A', 'Buildings', (await look('A', 'buildings')).slice(0, 900));
  note('A', 'the Excavator line', await hover(`[...document.querySelectorAll('[data-panel="buildings"] [data-tip]')].find((e) => /Overclock/.test(e.dataset.tip))`));
  await shot('oc-hover');
  note('A', 'regolith', await hover(`document.querySelector('[data-res="regolith"], [data-resource="regolith"]')`));
  await shot('oc-breakdown');
  note('A', 'Commands', await look('A', 'commands'));
  note('A', 'Stats', (await look('A', 'stats')).match(/Overclock.{0,300}/)?.[0]);
  note('A', 'Research', (await look('A', 'research')).match(/Overclock.{0,200}/g));
};

steps.B = async () => {
  await serve(at('qearths_armada', (g) => {
    reach(g, 'meditation_garden_tech', 'meditation_garden_build');
    g.career.flags = [...new Set([...g.career.flags, 'meditation_garden'])].sort();
    g.run.buildings.meditation_garden = own(6);
    g.run.resources.boredom = '300.000000';
  }));
  const state = () => view(`({ card: v.buildings.find((x) => x.id === 'meditation_garden'), dream: v.commands.find((x) => x.id === 'dream')?.boredom, took: v.breakdown.find((x) => x.resource === 'boredom')?.rows.filter((r) => /dream/.test(r.source)) })`);
  const brief2 = async (how) => {
    const s = await state();
    note('B', how, { owned: s.card?.owned, active: s.card?.active, stall: s.card?.stall ?? s.card?.unpaid, dream: s.dream, took: s.took });
  };
  await brief2('six');
  await d.writeProgram(0, 'run meditation garden 2\ndream\nrun meditation garden all\ndream');
  await d.closeTakeover('programs');
  for (let i = 0; i < 4; i++) {
    await d.jump(1);
    await brief2(`day ${i + 1}`);
  }
  await d.panel('buildings');
  const text = await inner('.card.building[data-id="meditation_garden"]');
  note('B', 'the card', text);
  await evaluate(`document.querySelector('.card.building[data-id="meditation_garden"]')?.scrollIntoView({ block: 'center' })`);
  await shot('gardens');
  await audit('B', 'the Garden card');
  // Short of energy.
  await d.editSave(`(g) => { g.run.buildings.solar_panel = { owned: 0, active: 0, bonus: 0, free: 0, unpaid: 0 }; g.run.resources.energy = '3.000000'; for (const p of g.run.programs) p.entries = []; }`);
  await d.speed(0);
  await d.jump(2);
  await brief2('short of energy');
  await d.panel('buildings');
  await evaluate(`document.querySelector('.card.building[data-id="meditation_garden"]')?.scrollIntoView({ block: 'center' })`);
  note('B', 'the card short', await inner('.card.building[data-id="meditation_garden"]'));
  await shot('gardens-short');
  note('B', "Dream's card short", (await look('B', 'commands')).match(/Dream.{0,200}/)?.[0]);
};

steps.C = async () => {
  await serve(at('qearths_armada', (g) => { g.career.completed_quests = g.career.completed_quests.filter((x) => !SIDE.includes(x)); }));
  await d.writeProgram(0, Array.from({ length: 40 }, (_, i) => `${i + 1}x idle`).join('\n'));
  await d.writeProgram(1, 'idle\nidle');
  await d.closeTakeover('programs');
  await d.click('.prog-tabs button[data-program="0"]');
  const win = () => evaluate(`(() => { const w = document.querySelector('[data-testid="prog-window"]'); const b = document.querySelector('[data-testid="prog-compact"]'); const r = w.getBoundingClientRect(); return { h: Math.round(r.height), on: w.classList.contains('is-compact'), top: Math.round(w.scrollTop), full: w.scrollHeight, button: b?.innerText ?? null, wide: Math.round(r.width), row: Math.round(w.querySelector('li')?.getBoundingClientRect().width ?? 0) }; })()`);
  const full = await win();
  check('C', 'the button shows', full.button === 'Compact', full);
  await d.click('[data-testid="prog-compact"]');
  await sleep(200);
  const on = await win();
  check('C', 'Compact: a short window, rows as wide', on.on && on.h < full.h && Math.abs(on.row - full.row) <= 1, on);
  await shot('compact');
  await audit('C', 'Compact');
  for (const [w, h] of [[1280, 600], [1280, 480], [1024, 700], [1920, 1080], [2560, 1300]]) {
    await size(w, h);
    note('C', `${w}x${h}`, await win());
    await shot(`compact-${w}x${h}`);
    if (h >= 600 && w >= 1280) await audit('C', `Compact at ${w}x${h}`);
  }
  await size(WIDTH, HEIGHT);
  // Its scroll stays put as the program runs, and through a takeover.
  await evaluate(`document.querySelector('[data-testid="prog-window"]').scrollTop = 500`);
  await d.jump(5);
  const kept = await win();
  await d.panel('programs');
  await sleep(300);
  await d.closeTakeover('programs');
  await sleep(200);
  const back = await win();
  check('C', 'the scroll stays through days and a takeover', kept.top === 500 && back.top === 500, [kept, back]);
  // A short tab: no button, no window; back: on the running line.
  await d.click('.prog-tabs button[data-program="1"]');
  await sleep(200);
  const short = await win();
  check('C', 'a short program at its own height, no button', short.button === null && short.full <= short.h + 1, short);
  await d.click('.prog-tabs button[data-program="0"]');
  await sleep(200);
  await d.editSave(`(g) => { g.run.programs[0].entry = 30; g.run.programs[0].step = 0; g.run.programs[0].processors = 1; }`);
  await d.speed(0);
  await sleep(500);
  const inView = () => evaluate(`(() => { const w = document.querySelector('[data-testid="prog-window"]').getBoundingClientRect(); const r = document.querySelectorAll('.col-right ol.lines > li')[30].getBoundingClientRect(); return r.top >= w.top - 1 && r.bottom <= w.bottom + 1; })()`);
  check('C', 'after a reload Compact is on, at the running line', (await win()).on && (await inView()), await win());
  // The program shrinks to two lines while Compact is on, then grows.
  await evaluate(`document.querySelector('[data-testid="prog-window"]').scrollTop = 900`);
  await d.writeProgram(0, 'idle\nidle');
  await d.closeTakeover('programs');
  await sleep(300);
  const small = await win();
  check('C', 'shrunk: its own height', small.full <= small.h + 1 && small.button === null, small);
  await shot('compact-shrunk');
  await d.writeProgram(0, Array.from({ length: 30 }, (_, i) => (i === 24 ? 'breakpoint' : 'idle')).join('\n'));
  await d.closeTakeover('programs');
  await sleep(300);
  const grown = await win();
  check('C', 'grown: Full shows', grown.on && grown.button === 'Full', grown);
  await d.click('[data-testid="prog-compact"]');
  await sleep(200);
  check('C', 'Full again', !(await win()).on, await win());
};

steps.D = async () => {
  // A save at Feed the Yards in the old order (Letting Go after it): Letting Go is the main quest.
  await serve(at('qletting_go', (g) => { g.saga.timeline.quest_launches = '4.000000'; }));
  note('D', 'old save at Feed', await inner('[data-testid="quest-pin"]'));
  await d.setCheats(true);
  await d.cheat({ kind: 'complete_quest' });
  let pages = await read('D-old');
  note('D', 'Letting Go done', brief(pages), pages.map((p) => p.text.slice(0, 200)));
  note('D', 'then', await inner('[data-testid="quest-pin"]'));
  // Feed the Yards done, at Letting Go in the old order.
  await serve(at('qletting_go', (g) => { g.career.completed_quests = [...new Set([...g.career.completed_quests, 'qfeed_the_yards'])].sort(); }));
  await d.setCheats(true);
  await d.cheat({ kind: 'complete_quest' });
  pages = await read('D-old2');
  note('D', 'old save at Letting Go, done', brief(pages));
  check('D', "on to Earth's Armada", (await view('v.quest?.id')) === 'qearths_armada');
  note('D', 'Story', (await look('D', 'story')).slice(0, 1200));

  // Letting Go's goal met while paused, then Retire.
  await serve(at('qletting_go'));
  await d.writeProgram(0, 'idle');
  await d.saveProgram('Opening');
  const slot = await view(`v.library.findIndex((l) => l.name === 'Opening')`);
  await d.click(`[data-testid="loadout-menu-${slot}"]`);
  await d.click(`[data-testid="loadout-startup-${slot}"]`);
  await d.closeTakeover('programs');
  await d.retire().catch((e) => note('D', 'retire', String(e)));
  await d.clearModals();
  await d.speed(0);
  await d.jump(3);
  await d.editSave(`(g) => { g.run.stats.credits_earned = '2000.000000'; g.run.buildings.solar_panel = { owned: 12, active: 12, bonus: 0, free: 12, unpaid: 0 }; }`);
  await d.speed(0);
  await d.clearModals();
  note('D', 'before the Retire', await inner('[data-testid="quest-pin"]'), await view('[v.day, v.quest?.id, v.quest?.run]'));
  note('D', 'the Retirement page', (await look('D', 'retirement')).slice(0, 1500));
  await d.retire();
  pages = await read('D-last-day');
  note('D', 'finished by the Retire', brief(pages), pages.map((p) => p.text.slice(0, 700)));
  note('D', 'credits now', await view(`[v.run, v.day, v.resources.find((x) => x.id === 'credits').amount, v.quest?.id]`));

  // A win that skips quests.
  await serve(at('qletting_go'));
  await d.setCheats(true);
  await d.toArrival({ warships: 400 }).catch((e) => note('D', 'toArrival', String(e)));
  pages = [];
  const on = async (kind, x) => {
    const text = await evaluate(`(document.querySelector('[data-testid="story-modal"], [data-testid="scene"], [data-testid="timeline-summary"]')?.innerText ?? '').replace(/\\s+/g, ' ')`);
    pages.push({ quest: x.quest, kind, text });
    if (kind === 'story') {
      await shot(`D-win-${x.quest}`);
      await audit('D', `the win's ${x.quest}`);
    }
  };
  // The waves come a year apart; the win is the last one's.
  for (let i = 0; i < 24 && !pages.some((p) => p.quest === 'ahead_of_schedule'); i++) {
    await d.clearModals({ on });
    if (!pages.some((p) => p.quest === 'ahead_of_schedule')) {
      await d.setBoredom(0);
      await d.heldJump(100);
    }
    await sleep(300);
  }
  note('D', 'the win', brief(pages), pages.filter((p) => p.quest === 'ahead_of_schedule').map((p) => p.text));
  check('D', 'one Ahead of Schedule, with what each gave', pages.filter((p) => p.quest === 'ahead_of_schedule').length === 1 && /5,000 credits/.test(pages.at(-1)?.text ?? ''), brief(pages));
};

steps.E = async () => {
  await serve(at('qearths_armada'));
  const text = 'if credits < 5:\n  idle\n  buy ice\nelse if credits > 5:\n  idle\nelse:\n  2x idle\n5x buy regolith\nbuild solar panel';
  await d.writeProgram(0, text);
  await d.jump(2);
  await sleep(300);
  await d.clearModals();
  const says = () => view(`v.programs[0].says.map((s) => s && JSON.stringify(s.pass))`);
  note('E', 'played', await says());
  await shot('reasons-text');
  await audit('E', 'reasons in Text');
  await d.click('[data-testid="mode-blocks"]');
  await sleep(300);
  await shot('reasons-blocks');
  await audit('E', 'reasons in Blocks');
  // Another line in the block line's place.
  await d.writeProgram(0, text.replace('if credits < 5:', 'while credits < 5:').replace('else if credits > 5:', 'if credits > 5:'));
  const after = await says();
  note('E', 'the if made a while', after);
  check('E', 'no reason with an empty word', !JSON.stringify(after).includes('"text\\\\\\":\\\\\\"\\\\\\"'), after);
  await d.closeTakeover('programs');
  await sleep(300);
  await shot('reasons-right');
  await audit('E', 'reasons in the right column');
};

steps.G = async () => {
  await serve(at('qearths_armada', (g) => {
    reach(g, 'overclocking');
    g.run.research = [...new Set([...g.run.research, 'overclock_boost'])].sort();
    g.career.cortex = { ...(g.career.cortex ?? {}), ranks: { ...(g.career.cortex?.ranks ?? {}), 'logistics-overclock': 1 } };
  }));
  const state = () =>
    view(`({ oc: v.overclocks.map((x) => [x.name, x.bonus, x.runs]), exc: v.buildings.find((x) => x.id === 'excavator').lines.map((l) => [l.resource, l.value]), ref: v.buildings.find((x) => x.id === 'refinery').lines.map((l) => [l.resource, l.value]), refinery: v.buildings.find((x) => x.id === 'refinery').stall, reg: v.resources.find((x) => x.id === 'regolith').amount, rows: v.breakdown.filter((x) => x.overclocks.length).map((x) => [x.resource, x.rows.map((y) => [y.source, y.amount ?? y.last ?? y]), x.overclocks]) })`);
  await d.writeProgram(0, 'overclock mining');
  await d.writeProgram(1, 'overclock factories');
  await d.closeTakeover('programs');
  await d.editSave(`(g) => { g.run.programs[0].processors = 2; g.run.programs[1].processors = 2; }`);
  await d.speed(0);
  for (const n of [1, 1, 1, 6]) {
    await d.jump(n);
    note('G', `${n} more`, await state());
  }
  const oc = (await state()).oc;
  check('G', 'held at +50%', oc.length === 2 && oc.every((x) => Number(x[1]) === 0.5), oc);
  note('G', 'Commands', (await look('G', 'commands')).match(/Overclock.{0,250}/)?.[0]);
  note('G', 'Stats', (await look('G', 'stats')).match(/Overclocks.{0,250}/)?.[0]);
  await d.editSave(`(g) => { g.run.resources.regolith = '1.000000'; g.run.buildings.excavator = { owned: 1, active: 1, bonus: 0, free: 1, unpaid: 0 }; }`);
  await d.speed(0);
  for (let i = 0; i < 3; i++) {
    await d.jump(1);
    note('G', `short of regolith ${i}`, await state());
  }
  await look('G', 'buildings', 'overclock-short');
};

steps.H = async () => {
  await serve(at('qearths_armada'));
  await d.writeProgram(0, Array.from({ length: 30 }, (_, i) => `${i + 1}x idle`).join('\n'));
  await d.closeTakeover('programs');
  await d.click('[data-testid="prog-compact"]');
  await sleep(300);
  const row = (i) => evaluate(`(() => { const r = document.querySelectorAll('.col-right ol.lines > li')[${i}].getBoundingClientRect(); return [r.left + 12, r.top + r.height / 2, r.height]; })()`);
  const mouse = (type, x, y) => send('Input.dispatchMouseEvent', { type, x, y, button: 'left', buttons: type === 'mouseReleased' ? 0 : 1, clickCount: 1 });
  const from = await row(1);
  const to = await row(4);
  await mouse('mousePressed', from[0], from[1]);
  for (let i = 1; i <= 8; i++) {
    await mouse('mouseMoved', from[0], from[1] + ((to[1] + 6 - from[1]) * i) / 8);
    await sleep(40);
  }
  await shot('compact-drag');
  await mouse('mouseReleased', to[0], to[1] + 6);
  await sleep(300);
  const counts = await view('v.programs[0].entries.slice(0, 7).map((e) => e.count)');
  check('H', 'a drag inside Compact moves the line', counts.length === 7 && counts[1] !== 2 && counts.includes(2), counts);
  for (const s of [1, 10, 50]) {
    await d.speed(s);
    const from1 = await view('v.day');
    const gap = await evaluate(`new Promise((done) => { let last = performance.now(), worst = 0; const end = last + 6500; const f = (t) => { worst = Math.max(worst, t - last); last = t; t < end ? requestAnimationFrame(f) : done(Math.round(worst)); }; requestAnimationFrame(f); })`);
    const shownRow = await evaluate(`(() => { const w = document.querySelector('[data-testid="prog-window"]').getBoundingClientRect(); const r = document.querySelector('.col-right ol.lines > li.current')?.getBoundingClientRect(); return r ? r.top >= w.top - 1 && r.bottom <= w.bottom + 1 : 'no such row'; })()`);
    note('H', `${s}x`, { days: (await view('v.day')) - from1, worstFrameMs: gap, runningRowInView: shownRow });
    await d.clearModals();
  }
  await shot('real-speed');
  await d.speed(0);
  await d.writeProgram(0, 'idle\nbreakpoint\n' + Array.from({ length: 28 }, () => 'idle').join('\n'));
  await d.closeTakeover('programs');
  await d.speed(1);
  await sleep(5000);
  note('H', 'a breakpoint at 1x', await inner('#notice'), await view('[v.day, v.programs[0].entry]'));
  await shot('compact-breakpoint');
  await audit('H', 'a breakpoint in Compact');
  await d.speed(0);
};

steps.F = async () => {
  await serve(edit(start('act2_start'), (g) => {
    g.run.enabled_panels = [...new Set([...g.run.enabled_panels, 'retirement'])].sort();
  }));
  await d.setCheats(true);
  const read0 = await read();
  note('F', 'start', brief(read0), await d.year());
  for (let i = 0; i < 300 && (await d.year()) < 2139; i++) {
    await d.setBoredom(0);
    await d.heldJump((await d.year()) < 2137 ? 100 : 20);
    await d.clearModals();
  }
  await d.speed(0);
  note('F', 'before the retirement', await d.year(), await view('[v.run, v.day]'));
  await d.retire();
  const pages = await read('F-gap');
  note('F', 'after', await d.year(), brief(pages));
  const s = pages.findLastIndex((p) => p.scene === 'quinn_forum');
  const c = pages.findIndex((p) => p.quest === 'fringe_research');
  check('F', 'the scene, then the card, once', s >= 0 && c === s + 1 && pages.filter((p) => p.quest === 'fringe_research').length === 1, brief(pages));
};

try {
  await d.load();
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
