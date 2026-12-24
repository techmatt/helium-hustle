// 478's bug hunt driver: what 461-477 added, driven through the page's own controls. Against a
// `vite preview` (HH_URL), from the repo root:
//   HH_URL=http://localhost:<port>/ HH_ONLY=ABCD node experiments/results/478_bug_hunt/hunt.mjs
// HH_WIDTH (default 1280), HH_THEME (light|dark). Output (shots, result.json) goes to
// out/478_bug_hunt/hunt/<width>-<theme>/. Exit 1 on a FAIL. Steps:
//  A  ATLAS (477): his card before the notice, noticed, with a price part paid, met, an effect
//     under way, over a retirement and its empty action, near the arrival; the slider dragged
//     while days pass; every place that shows land's price or his effects
//  B  Pause on popups (475): a story modal, two due together, a run summary, a fall, a reload
//     under one, the speed played on by hand
//  C  "New game from…" with a startup program marked (476), over edits, twice, a mark waiting
//  D  the program language (463-472) in Text and Blocks and back, every new line's row audited
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { launch, driver, capture, sleep, q } from '../../../web/scripts/cdp.mjs';
import { AUDIT } from '../../../web/scripts/audit.mjs';

const WIDTH = Number(process.env.HH_WIDTH ?? 1280);
const THEME = process.env.HH_THEME ?? 'light';
const ONLY = process.env.HH_ONLY ?? 'ABCD';
const here = resolve(`out/478_bug_hunt/hunt/${WIDTH}-${THEME}`);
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

const view = (expr) => evaluate(`(() => { const v = window.hhDebug.view(); return ${expr}; })()`);
const txt = (sel) => evaluate(`document.querySelector(${q(sel)})?.innerText ?? null`);
const pressed = () => evaluate(`document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed ?? null`);
const notice = () => evaluate(`document.getElementById('notice')?.textContent ?? null`);
const tab = async (i) => {
  await evaluate(`document.querySelector('[data-testid="text-editor-tab-${i}"], [data-testid="blocks-tab-${i}"]').click()`);
  await sleep(250);
};
const openPrograms = async (mode) => {
  await d.panel('programs');
  await d.click(`[data-testid="mode-${mode}"]`);
  await sleep(400);
};
const AREA = '[data-testid="text-editor-area"]';
const write = async (i, text) => {
  await openPrograms('text');
  await tab(i);
  await evaluate(`(() => { const a = document.querySelector(${q(AREA)}); a.focus(); a.value = ${q(text)}; a.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertText' })); })()`);
  await sleep(700);
  if (await evaluate(`(() => { const x = document.querySelector('[data-testid="text-editor-apply"]'); return !!x && !x.disabled; })()`)) await d.click('[data-testid="text-editor-apply"]');
  await sleep(300);
};
const fresh = async (from = 'act2_timeline4', { auto = true } = {}) => {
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
  if (auto) await d.autoStory();
};
const retire = async () => {
  await d.panel('retirement');
  await d.click('[data-testid="retire"]');
  await sleep(200);
  await d.click('[data-testid="retire-confirm"]');
  await sleep(700);
};
const CARD = '[data-testid="atlas-pay"]';
const card = () => evaluate(`document.querySelector(${q(CARD)})?.closest('.adv-body')?.innerText ?? null`);
const steps = {};

steps.A = async () => {
  await fresh();
  await d.panel('adversaries');
  await d.jump(1);
  await sleep(300);
  note('A', 'before the notice', await card());
  await shot('atlas-away');
  await audit('A', 'Adversaries before the notice');
  await d.grant('land', 60);
  await d.grant('credits', 500000);
  await d.jump(1);
  await d.clearModals();
  await d.panel('adversaries');
  await sleep(300);
  note('A', 'still under the mark (90)', await view('({ land: v.atlas.land_owned, n: v.atlas.noticed })'));
  await d.grant('land', 60);
  await d.jump(1);
  await d.clearModals();
  await d.panel('adversaries');
  await sleep(300);
  note('A', 'noticed', await card());
  await shot('atlas-noticed');
  await audit('A', 'Adversaries, noticed');
  await d.completeResearch();
  await d.grant('insight', 1);
  await d.jump(5);
  await d.clearModals();
  await d.panel('adversaries');
  note('A', 'forecasting', await card());
  await shot('atlas-forecast');
  // The slider moved as a hand does: input events, days between, then change.
  const slide = (v, done) =>
    evaluate(`(() => { const r = document.querySelector('${CARD} input[type=range]'); r.value = ${v}; r.dispatchEvent(new Event('input', { bubbles: true })); ${done ? `r.dispatchEvent(new Event('change', { bubbles: true }));` : ''} })()`);
  await slide(37, false);
  await d.speed(3);
  await sleep(1200);
  const mid = await evaluate(`document.querySelector('${CARD} input[type=range]').value`);
  check('A', 'the thumb holds while dragged over days', mid === '37', mid);
  await slide(37, true);
  await d.speed(0);
  check('A', 'the share is taken', (await view('v.atlas.share')) === 37, await view('v.atlas.share'));
  for (const [name, days] of [['a-landing', 183], ['b-second', 183], ['c-third', 183], ['d-round', 100]]) {
    await d.setBoredom(0);
    await d.jump(days);
    await d.clearModals();
    await d.panel('adversaries');
    await sleep(250);
    note('A', name, await card());
    await shot(`atlas-${name}`);
    await audit('A', `Adversaries ${name}`);
  }
  await d.panel('buildings');
  await sleep(200);
  await shot('atlas-buildings');
  await audit('A', 'Buildings under his effects');
  await retire();
  await shot('atlas-summary');
  await d.clearModals();
  await d.speed(0);
  await d.panel('adversaries');
  await sleep(250);
  note('A', 'after a retirement', await card());
  await shot('atlas-after-retire');
  await audit('A', 'Adversaries after a retirement');
  await d.jump(1);
  await d.panel('story').catch(() => {});
  await shot('atlas-activity');
};

const popup = () => evaluate(`(() => { const m = document.querySelector('[data-testid="story-modal"]'); return m ? m.dataset.quest : document.querySelector('[data-testid="scene"]') ? 'scene' : document.querySelector('[data-testid="summary"]') ? 'summary' : document.querySelector('[data-testid="timeline-summary"]') ? 'fall' : null; })()`);
const PAUSE = '[data-testid="popup-pause"]';
steps.B = async () => {
  // Act 2's start: ATLAS not met yet in this career, so his scene comes with the land.
  await fresh('act2_start', { auto: false });
  await sleep(300);
  note('B', 'open screen', await popup());
  // A popup at 10x: land past his mark, never met in this career's story? Read which opens.
  await d.speed(10);
  await d.grant('land', 160);
  for (let i = 0; i < 40 && !(await popup()); i++) await sleep(100);
  note('B', 'a popup at 10x', { popup: await popup(), pause: await d.exists(PAUSE), speed: await pressed() });
  if (await popup()) {
    await shot('popup');
    await audit('B', 'a popup with Pause');
    for (let i = 0; i < 20 && (await popup()) && !(await d.exists(PAUSE)); i++) {
      await d.click('[data-testid="story-next"], [data-testid="scene"]');
      await sleep(700);
    }
    if (await d.exists(PAUSE)) {
      await sleep(600);
      await d.click(PAUSE);
      await sleep(400);
      for (let i = 0; i < 20 && (await popup()); i++) {
        await d.click('[data-testid="story-next"], [data-testid="scene"]');
        await sleep(700);
      }
      check('B', 'Pause leaves the game paused', (await pressed()) === '0', await pressed());
      await send('Input.dispatchKeyEvent', { type: 'keyDown', key: ' ', code: 'Space', windowsVirtualKeyCode: 32 });
      await send('Input.dispatchKeyEvent', { type: 'keyUp', key: ' ', code: 'Space', windowsVirtualKeyCode: 32 });
      await sleep(300);
      check('B', 'Space plays on at the speed before it', (await pressed()) === '10', await pressed());
    }
  }
  await d.speed(0);
  await d.speed(10);
  await retire();
  note('B', 'summary', { popup: await popup(), pause: await d.exists(PAUSE), uptime: await txt('[data-testid="summary-uptime"]'), longest: await txt('[data-testid="summary-longest"]') });
  await shot('run-summary');
  await audit('B', 'the run summary');
  await sleep(600);
  // A reload under the summary, then its Pause.
  await d.load();
  note('B', 'summary after a reload', { popup: await popup(), pause: await d.exists(PAUSE) });
  await sleep(700);
  if (await d.exists(PAUSE)) await d.click(PAUSE);
  await sleep(500);
  for (let i = 0; i < 20 && (await popup()); i++) {
    await d.click('[data-testid="story-next"], [data-testid="scene"]');
    await sleep(700);
  }
  const t0 = await view('v.tick');
  await sleep(1500);
  check('B', 'the next run starts paused', (await pressed()) === '0' && (await view('v.tick')) === t0, { speed: await pressed(), day: await view('v.run.day') });
  // A fall.
  await d.speed(10);
  await d.toArrival({}).catch((e) => note('B', 'to the arrival', String(e)));
  await d.clearModals({ until: () => d.exists('[data-testid="timeline-summary"]') });
  note('B', 'the fall', { popup: await popup(), pause: await d.exists(PAUSE) });
  await shot('fall');
  await audit('B', 'the timeline summary');
  await sleep(700);
  if (await d.exists(PAUSE)) await d.click(PAUSE);
  await sleep(500);
  for (let i = 0; i < 20 && (await popup()); i++) {
    note('B', 'after the fall', { popup: await popup(), pause: await d.exists(PAUSE) });
    await d.click('[data-testid="story-next"], [data-testid="scene"], [data-testid="continue"]');
    await sleep(700);
  }
  const t1 = await view('v.tick');
  await sleep(1500);
  check('B', 'the new timeline starts paused', (await pressed()) === '0' && (await view('v.tick')) === t1, { speed: await pressed() });
};

const entries = (i) => view(`v.programs[${i}].entries`);
steps.C = async () => {
  await fresh();
  await write(1, 'set speed 3x\nBuy Science\nwhile credits > 5\n  continue');
  await d.click('[data-testid="library-fold"]').catch(() => {});
  if (!(await d.exists('#loadout-name'))) await d.click('[data-testid="library-fold"]');
  await d.setValue('#loadout-name', 'Boot');
  await sleep(150);
  await d.click('[data-testid="loadout-save-new"]');
  await sleep(300);
  const at = await view(`v.library.findIndex((l) => l.name === 'Boot')`);
  await d.click(`[data-testid="loadout-menu-${at}"]`);
  await d.click(`[data-testid="loadout-startup-${at}"]`);
  await sleep(300);
  note('C', 'marked', await view('v.startup'));
  await write(0, 'idle\nidle\nidle');
  for (const from of ['act2_timeline4', 'act2_start', 'act2_timeline4']) {
    await d.namedCheckpoint(from);
    await d.clearModals();
    await sleep(500);
    const got = await entries(0);
    check('C', `${from}: Program A is the startup program`, got.length === 4 && got[0].op === 'act', { got, speed: await pressed(), startup: await view('v.startup'), locked: await view('v.programs[0].locked') });
    await openPrograms('text');
    await tab(0);
    await sleep(300);
    note('C', 'the editor', { text: await evaluate(`document.querySelector(${q(AREA)})?.value`), notice: await notice() });
    await shot(`start-${from}`);
    await audit('C', `Programs after ${from}`);
    // Dirty the tab, so the next start meets unsaved edits.
    await write(0, 'idle');
  }
  await d.load();
  check('C', 'a reload keeps the tab as edited', (await entries(0)).length === 1, await entries(0));
};

const LINES = `set speed 3x
fund ai consciousness act helium-3 2
fund picket up to 3
fund picket max up to 2
fund picket propellant 1 up to 2
fund picket credits max
if picket completed < 3
  breakpoint
while credits > 5
  if daydreaming not researched and credits > 9
    continue
  else
    break
until done:
  buy land up to 40
  set pads titanium up to 2
pay atlas 40%
if atlas ask > 5 or foundation grant complete
  idle
continue`;
steps.D = async () => {
  await fresh();
  await d.jump(1);
  await write(0, LINES);
  await evaluate(`document.activeElement?.blur()`);
  const red = () => evaluate(`[...document.querySelectorAll('.cm-red, .te-red, [data-status="red"]')].map((x) => x.textContent + ' | ' + (x.dataset.tip ?? '')).slice(0, 12)`);
  note('D', 'red lines', await red());
  const before = await entries(0);
  check('D', 'every line reads', !before.some((e) => e.op === 'unparsed'), before.filter((e) => e.op === 'unparsed'));
  await shot('text');
  await audit('D', 'Text with the new lines');
  await openPrograms('blocks');
  await tab(0);
  await shot('blocks');
  await audit('D', 'Blocks with the new lines');
  await openPrograms('text');
  await tab(0);
  check('D', 'Blocks and back changes nothing', str(await entries(0)) === str(before));
  note('D', 'printed back', await evaluate(`document.querySelector(${q(AREA)})?.value`));
  // Every picker of every row changed, one after another, each change on top of the last: the
  // engine refuses none and no row stops reading.
  await openPrograms('blocks');
  await tab(0);
  const PICK = `[...document.querySelectorAll('[data-takeover="programs"] select')]`;
  const bad = [];
  let tried = 0;
  for (let i = 0; i < 80; i++) {
    const r = await evaluate(`(() => { const s = ${PICK}[${i}]; if (!s) return null; const open = [...s.options].filter((o) => !o.disabled && o.value !== s.value); if (s.disabled || !open.length) return { none: true }; const was = s.value; s.value = open[${i} % open.length].value; s.dispatchEvent(new Event('change', { bubbles: true })); return { label: s.getAttribute('aria-label'), was, now: s.value }; })()`);
    if (!r) break;
    if (r.none) continue;
    tried++;
    await sleep(60);
    const refused = await evaluate(`/refused|unknown|not |can't/i.test(document.getElementById('notice')?.textContent ?? '') ? document.getElementById('notice').textContent : null`);
    const un = (await entries(0)).filter((e) => e.op === 'unparsed');
    if (refused || un.length) bad.push({ i, r, refused, un: un.slice(0, 2) });
  }
  check('D', `${tried} pickers changed: none refused, every row reads`, bad.length === 0, bad.slice(0, 4));
  await shot('blocks-changed');
  await audit('D', 'Blocks after the changes');
  const changed = await entries(0);
  await openPrograms('text');
  await tab(0);
  await openPrograms('blocks');
  await tab(0);
  check('D', 'and it goes to Text and back whole', str(await entries(0)) === str(changed));
  // A Fund line with no amount says "max"; a Load row that took code names its program after a
  // change of verb and back (round 3).
  await openPrograms('text');
  await write(1, 'fund picket\nload "Boot" into C');
  await openPrograms('blocks');
  await tab(1);
  const amounts = await evaluate(`[...document.querySelectorAll('[data-takeover="programs"] input[aria-label="Amount"]')].map((x) => x.placeholder)`);
  check('D', 'a Fund row with no amount shows max', amounts[0] === 'max', amounts);
  const LOAD = `[...document.querySelectorAll('[data-takeover="programs"] .line-logic')].at(-1)`;
  const choose = async (label, value) => {
    await evaluate(`(() => { const s = ${LOAD}.querySelector('select[aria-label="${label}"]'); s.value = ${value}; s.dispatchEvent(new Event('change', { bubbles: true })); })()`);
    await sleep(300);
  };
  await choose('Target', `[...s.options].find((o) => o.textContent === 'code…').value`);
  await evaluate(`(() => { const x = ${LOAD}.querySelector('[data-inline-code]'); x.value = 'idle'; x.dispatchEvent(new Event('input', { bubbles: true })); x.dispatchEvent(new Event('change', { bubbles: true })); })()`);
  await sleep(300);
  const coded = (await entries(1)).at(-1);
  check('D', 'the code went in', coded.verb === 'load_inline', coded);
  await choose('Verb', `'retire'`);
  await choose('Verb', `'load_program'`);
  const row = await evaluate(`({ box: !!${LOAD}.querySelector('[data-inline-code]'), target: ${LOAD}.querySelector('select[aria-label="Target"]')?.selectedOptions[0]?.textContent })`);
  check('D', 'back on Load, the row names its program', !row.box && row.target !== 'code…', row);
};

for (const k of ONLY) {
  say('----', k, new Date().toTimeString().slice(0, 8));
  b.errors.length = 0;
  try {
    await steps[k]();
  } catch (e) {
    check(k, 'the step ran', false, String(e).slice(0, 500));
    await shot('threw');
  }
  check(k, 'no page errors', b.errors.length === 0, b.errors.slice(0, 5));
}
writeFileSync(resolve(here, `result-${ONLY}.json`), JSON.stringify(results, null, 1));
b.close();
const failed = results.filter((r) => !r.ok);
say(`${results.length} checks, ${failed.length} failed`);
process.exit(failed.length ? 1 : 0);
