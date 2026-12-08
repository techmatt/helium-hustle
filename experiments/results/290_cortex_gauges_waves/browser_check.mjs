// 290's browser check against `vite preview` (HH_URL, default port 50975), the item's four
// done-when bars and the nav tile:
//   A. Act 2 (checkpoint), quests completed by cheat through 2.2 Artificial Cognition: the
//      Cortex nav tile (icon, ordinary width) with its green point dot; 1 talent point free.
//   B. Four talents taken by hand, saved as a setup into a program loadout.
//   C. Process Telemetry bought; a program `if years to the arrival > 0` / `research cheapest`
//      applies clean and buys research as days run.
//   D. Wave achievements "??" with cheats off before the arrival, named with cheats on.
//   E. A strong fleet by cheat, the arrival fought: the next timeline's first run starts
//      with the wave 1 credits; the wave achievements show earned.
//   F. In the new timeline (1 point): the 4-talent setup loads, takes the first in its saved
//      order, and takes the next by itself once Insight earns a point.
// Run from web/: HH_URL=http://127.0.0.1:50975/ node ../experiments/results/290_cortex_gauges_waves/browser_check.mjs
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = process.env.HH_URL ?? 'http://127.0.0.1:50975/';
const out = resolve(here, '../../../out/290_cortex_gauges_waves');
const shots = resolve(out, 'shots');
mkdirSync(shots, { recursive: true });
const b = await launch({ width: 1600, height: 1000, profileRoot: resolve(out, 'profile') });
const { evaluate, send } = b;
const d = driver(b, { url, settle: 700 });
const { waitFor, exists, click, setValue } = d;
const results = [];
const check = (name, ok, note = '') => {
  results.push({ name, ok, note });
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note ? `: ${note}` : ''}`);
};
const shot = async (name) => {
  await capture(b, resolve(shots, `${name}.png`));
  console.log(`shot ${name}`);
};
const settle = () => sleep(600);
const key = (k) => evaluate(`window.dispatchEvent(new KeyboardEvent('keydown', { key: ${JSON.stringify(k)}, bubbles: true }))`);
const text = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.textContent ?? null`);
const cheat = (c) => evaluate(`window.hhDebug.cheat(${JSON.stringify(c)})`);
const clearModals = async (until = async () => false) => {
  for (let i = 0; i < 80; i++) {
    if (await until()) return;
    if (await exists('[data-testid="arrival-continue"]')) {
      await waitFor(`!document.querySelector('[data-testid="arrival-continue"]').disabled`, 'the battle ends', 150000);
      await click('[data-testid="arrival-continue"]');
    } else if (await exists('[data-testid="timeline-summary"]')) {
      console.log('summary:', (await text('[data-testid="timeline-summary"]'))?.slice(0, 400));
      const waves = await text('[data-testid="timeline-summary-waves"]');
      if (waves) console.log('summary waves:', waves);
      await shot('timeline-summary');
      await click('[data-testid="continue-timeline"]');
    } else if (await exists('[data-testid="scene"]')) await key('Escape');
    else if (await exists('[data-testid="story-next"]')) await click('[data-testid="story-next"]');
    else if (await exists('[data-testid="continue"]')) await click('[data-testid="continue"]');
    else break;
    await settle();
  }
};
const center = (sel) =>
  evaluate(`(() => { const e = document.querySelector(${JSON.stringify(sel)}); if (!e) return null;
    const r = e.getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()`);
const press = async (sel) => {
  const c = await center(sel);
  if (!c) throw new Error(`nothing at ${sel}`);
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: c.x, y: c.y });
  await sleep(200);
  for (const type of ['mousePressed', 'mouseReleased']) await send('Input.dispatchMouseEvent', { type, x: c.x, y: c.y, button: 'left', clickCount: 1 });
  await sleep(400);
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 5, y: 5 });
};
const ranks = () =>
  evaluate(`Object.fromEntries([...document.querySelectorAll('[data-node]')].filter((e) => Number(e.dataset.rank) > 0).map((e) => [e.dataset.node, Number(e.dataset.rank)]))`);
const buyable = () => evaluate(`[...document.querySelectorAll('[data-node][data-state="buyable"]')].map((e) => e.dataset.node)`);
const tp = async () => Number(await text('#cortex-tp'));
const openCortex = async () => {
  if (!(await exists('[data-testid="cortex"]'))) await click('.nav-tile[data-nav="cortex"]');
  await waitFor(`!!document.querySelector('[data-testid="cortex"]')`, 'the Cortex', 4000);
  await settle();
};
const openText = async () => {
  if (!(await exists('[data-testid="mode-text"]'))) await click('.nav-tile[data-nav="programs"]');
  await waitFor(`!!document.querySelector('[data-testid="mode-text"]')`, 'the Programs view', 3000);
  if (!(await exists('[data-testid="text-editor"]'))) await click('[data-testid="mode-text"]');
  await waitFor(`!!document.querySelector('[data-testid="text-editor"]')`, 'Text mode', 3000);
};
const closeTakeover = async () => {
  await key('Escape');
  await settle();
};
const step = async (name, f) => {
  try {
    await f();
  } catch (e) {
    check(`${name} ran`, false, String(e.stack ?? e).slice(0, 400));
    await capture(b, resolve(shots, `error-${name}.png`)).catch(() => {});
  }
};

let order = [];
try {
  await d.load(url);
  await d.clearModals().catch(() => {});
  await d.toAct2();
  await d.speed(0);

  await step('A-unlock', async () => {
    check('no Cortex tile before 2.2', !(await exists('.nav-tile[data-nav="cortex"]')));
    for (let i = 0; i < 8 && !(await exists('.nav-tile[data-nav="cortex"]')); i++) {
      await cheat({ kind: 'complete_quest' });
      await settle();
      await clearModals();
    }
    check('the Cortex tile shows once 2.2 completes', await exists('.nav-tile[data-nav="cortex"]'));
    const tile = await evaluate(`(() => { const t = document.querySelector('.nav-tile[data-nav="cortex"]'); const o = document.querySelector('.nav-tile[data-nav="buildings"]');
      return { w: t.getBoundingClientRect().width, other: o.getBoundingClientRect().width, img: !!t.querySelector('img'), label: t.textContent.trim(),
        order: [...document.querySelectorAll('.nav-tile')].map((n) => n.dataset.nav) }; })()`);
    check('the tile is ordinary width with an icon', tile.img && Math.abs(tile.w - tile.other) < 1, JSON.stringify(tile));
    check('the green point dot shows', await exists('[data-testid="cortex-point-dot"]'));
    await shot('A-nav-dot');
    await openCortex();
    check('one talent point free from the unlock', (await tp()) === 1, await text('.cx-bar'));
    await shot('A-cortex-one-point');
  });

  await step('B-setup', async () => {
    // A program loadout to hold the setup (Programming first: the checkpoint lacks it).
    await closeTakeover();
    await cheat({ kind: 'grant', resource: 'science', amount: '100000' });
    await d.panel('research');
    await settle();
    if (await exists('.card.research[data-id="programming"]:not(.done)')) await click('.card.research[data-id="programming"]');
    await settle();
    // Program A gets a line (an empty program can't be saved), then the right column's Save.
    await openText();
    await setValue('[data-testid="text-editor-area"]', 'introspect\n');
    await sleep(500);
    await click('[data-testid="text-editor-apply"]');
    await settle();
    await closeTakeover();
    await click('[data-testid="loadout-save"]');
    await settle();
    await setValue('[data-testid="loadout-name"]', 'Four talents');
    await click('[data-testid="loadout-save-new"]');
    await settle();
    await closeTakeover();
    await openCortex();
    const first = (await buyable())[0];
    await press(`[data-node="${first}"]`);
    order.push(first);
    check('the dot goes once the point is spent', !(await exists('[data-testid="cortex-point-dot"]')));
    await cheat({ kind: 'grant', resource: 'insight', amount: '7000' });
    await settle();
    // Three more, each a node a click takes (a split's click opens its picker instead: skip it).
    const tried = new Set(order);
    for (let i = 0; i < 12 && order.length < 4; i++) {
      const next = (await buyable()).find((n) => !tried.has(n));
      if (!next) break;
      tried.add(next);
      const had = (await ranks())[next] ?? 0;
      await press(`[data-node="${next}"]`);
      if (((await ranks())[next] ?? 0) > had) order.push(next);
      else if (!(await exists('[data-testid="cortex"]'))) await openCortex();
    }
    const r = await ranks();
    check('four talents taken', Object.values(r).reduce((a, x) => a + x, 0) === 4, JSON.stringify({ order, r }));
    await click('#cortex-save');
    await settle();
    const opt = await text('#cortex-slot');
    check('the loadout reads (4 talents)', /\(4 talents\)/.test(opt ?? ''), opt);
    await shot('B-four-talents');
    await closeTakeover();
  });

  await step('C-telemetry', async () => {
    await cheat({ kind: 'grant', resource: 'science', amount: '100000' });
    await d.panel('research');
    await settle();
    const pt = '.card.research[data-id="process_telemetry"]';
    check('Process Telemetry on sale', await exists(pt));
    await click(pt);
    await settle();
    // `if` needs Conditional Logic (a project; not done at this checkpoint): its costs cut
    // to 1 by cheat, funded at the most, a day run.
    await cheat({ kind: 'project_costs', project: 'conditional_logic', costs: { credits: '1', science: '1' } });
    await d.panel('projects');
    await settle();
    await evaluate(`[...document.querySelectorAll('.card.project[data-id="conditional_logic"] button[title^="Fund at the most"]')].forEach((b) => b.click())`);
    await settle();
    await d.jump(2);
    await settle();
    await clearModals();
    await openText();
    await setValue('[data-testid="text-editor-area"]', 'if years to the arrival > 0\n  research cheapest\n');
    await sleep(500);
    const status = await text('[data-testid="text-editor-status"]');
    const red = await evaluate(`document.querySelectorAll('.text-editor .te-red, .text-editor [data-state="red"], .text-editor [data-state="amber"]').length`);
    check('the program reads clean (no red, amber or locked line)', red === 0 && !/locked|red/i.test(status ?? ''), status);
    await click('[data-testid="text-editor-apply"]');
    await settle();
    await shot('C-program');
    await closeTakeover();
    await d.panel('research');
    const open = () => evaluate(`document.querySelectorAll('.card.research:not(.done)').length`);
    const before = await open();
    await d.jump(3);
    await settle();
    await clearModals();
    await d.panel('research');
    const after = await open();
    const feed = await evaluate(`[...document.querySelectorAll('[data-feed-kind="research"], .feed-row')].slice(0, 6).map((e) => e.textContent.trim().slice(0, 80))`);
    check('research cheapest buys research as days run (fewer left to buy)', after < before, JSON.stringify({ before, after, feed }));
    await shot('C-research-after');
  });

  await step('D-waves-hidden', async () => {
    await d.cheats();
    await click('#cheats-toggle'); // off
    await d.panel('achievements');
    await settle();
    const hidden = await text('[data-testid="wave-achievements"]');
    check('wave achievements read ?? before the arrival, cheats off', /\?\?/.test(hidden ?? '') && !/First Wave Broken/.test(hidden ?? ''), hidden);
    await shot('D-waves-hidden');
    await d.cheats(); // the menu's cheats() turns them back on
    await d.panel('achievements');
    await settle();
    const shown = await text('[data-testid="wave-achievements"]');
    check('cheats reveal them', /First Wave Broken/.test(shown ?? ''), shown);
  });

  await step('E-arrival', async () => {
    const battling = () => exists('[data-testid="arrival-battle"]');
    await cheat({ kind: 'warships', count: 400 });
    await cheat({ kind: 'to_arrival' });
    await settle();
    for (let i = 0; i < 30 && !(await battling()); i++) {
      await cheat({ kind: 'set_boredom', amount: '0' });
      await d.jump(1);
      await clearModals(battling);
    }
    check('the arrival battle starts', await battling());
    await shot('E-battle');
    // Fight on through every wave until a new timeline's first run (the calendar back at 2100).
    const yearNow = async () => Number(((await text('#day')) ?? '').match(/^(\d{4})/)?.[1] ?? 0);
    for (let i = 0; i < 120 && !((await yearNow()) > 0 && (await yearNow()) < 2120); i++) {
      await clearModals();
      if (await battling()) await sleep(3000);
      else {
        // The next wave comes half a full repair later (a year): jump in long steps.
        await cheat({ kind: 'set_boredom', amount: '0' });
        await d.jump(30);
      }
    }
    await clearModals();
    const credits = Number(await evaluate(`document.querySelector('tr[data-res="credits"]')?.dataset.amount ?? 'NaN'`));
    check('a new timeline began', (await yearNow()) === 2100, await text('#day'));
    check('its first run starts with at least 1,000 credits', credits >= 1000, String(credits));
    await d.panel('achievements');
    await settle();
    const w = await text('[data-testid="wave-achievements"]');
    check('wave achievements earned and shown', /First Wave Broken/.test(w ?? ''), w);
    await shot('E-waves-earned');
  });

  await step('F-load', async () => {
    await openCortex();
    const points = await tp();
    check('the new timeline holds 1 point', points === 1, await text('.cx-bar'));
    await setValue('#cortex-slot', '0');
    await click('#cortex-load');
    await settle();
    let r = await ranks();
    const plan = await text('[data-testid="cortex-plan"]');
    check('the bigger setup loads and takes its first talent', r[order[0]] === 1 && Object.keys(r).length === 1, JSON.stringify({ r, order }));
    check('the plan chip shows what is left', new RegExp(`Plan: ${order.length - 1} to take`).test(plan ?? ''), plan);
    await shot('F-loaded');
    await cheat({ kind: 'grant', resource: 'insight', amount: '2500' });
    await d.jump(1);
    await settle();
    await clearModals();
    await openCortex();
    r = await ranks();
    check('the next talent is taken by itself when a point comes', r[order[1]] === 1, JSON.stringify({ r, order, plan: await text('[data-testid="cortex-plan"]') }));
    await shot('F-auto');
  });
} catch (e) {
  check('script', false, String(e.stack ?? e));
  await capture(b, resolve(shots, 'error.png')).catch(() => {});
} finally {
  const failed = results.filter((x) => !x.ok);
  console.log(`\n${results.length - failed.length}/${results.length} checks ok`);
  await b.close();
}
