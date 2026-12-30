// 586: Promote past 100% demand, and Big Launch at 110% and 125%, in the page.
// Act 2's start with 40 processors promoting titanium: each day's level must be the drift, then 40 closings of
// 1.5% of the gap to 125%, for 2 credits and 1 energy each. Then full launches at 105% and 110%, and the next
// run's first full launch.
// Run from web/: HH_URL=http://localhost:<port>/ node ../experiments/results/586_promote_buff_and_big_launch/check.mjs
// Output: out/586_promote_buff_and_big_launch/check/. About a minute.
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const out = resolve(dirname(fileURLToPath(import.meta.url)), '../../../out/586_promote_buff_and_big_launch/check');
mkdirSync(out, { recursive: true });
let failures = 0;
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures++;
};
const near = (a, b, by = 2e-4) => Math.abs(a - b) <= by;

const b = await launch({ width: 1600, height: 950, emulate: true, profileRoot: resolve(out, 'profile'), portBase: 9300 });
const page = driver(b, { url: pageUrl('check'), settle: 700, readyMs: 30000 });
const { evaluate } = b;
const PROCS = 40;
const view = (expr) => evaluate(`(() => { const v = window.hhDebug.view(); const m = v.markets.find((x) => x.good === 'titanium'); const has = (id) => Number(v.resources.find((r) => r.id === id).amount); return ${expr}; })()`);
const now = () => view(`({ level: Number(m.parts.level), demand: Number(m.demand), max: Number(m.parts.max), credits: has('credits'), energy: has('energy') })`);
/** The Launch Pads table's demand cell and its hover. */
const cell = async () => {
  await page.panel('launch_pads');
  await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 2, y: 2 });
  await sleep(150);
  const at = await evaluate(`(() => { const e = document.querySelector('[data-demand="titanium"]'); e.scrollIntoView({ block: 'center' }); const r = e.getBoundingClientRect(); return { x: r.x + r.width / 2, y: r.y + r.height / 2, text: e.textContent }; })()`);
  await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: at.x, y: at.y });
  await sleep(500);
  const tip = await evaluate(`[...document.querySelectorAll('[role="tooltip"], .tooltip, .tip')].map((e) => e.innerText).join(' ')`);
  return `${at.text} | ${tip.replace(/\s+/g, ' ')}`;
};
/** Titanium's market at `demand` (a plain swing, no speculators) and full pads of it. */
const atDemand = (demand) =>
  page.editSave(`(g) => {
    Object.assign(g.run.markets.titanium, { demand: '${demand}', level: '${demand}', swing: '1.000000', speculators: '0.000000' });
    g.run.pads = [0, 1].map(() => ({ good: 'titanium', paused: false, cargo: '100.000000', cooldown: 0 }));
    g.run.buildings.launch_pad = { owned: 2, active: 2, bonus: 0, free: 0, unpaid: 0 };
    g.run.resources.propellant = '40.000000';
    g.run.resources.energy = '300.000000';
  }`);
const big = () => view(`(() => { const q = v.side_quests.find((x) => x.id === 'qbig_launch'); return q && { done: q.done, goal: q.goal, reward: q.reward, progress: q.progress }; })()`);
/** Launches pad `i` by hand; the credits it paid. */
const fly = async (i) => {
  await page.panel('launch_pads');
  const was = (await now()).credits;
  await page.click(`[data-testid="launch-${i}"]`, 'Launch');
  await sleep(300);
  return (await now()).credits - was;
};

try {
  await page.load();
  await page.namedCheckpoint('act2_start');
  await page.autoStory();
  await page.clearModals();
  await page.speed(0);

  // 1. Promotes.
  await page.editSave(`(g) => {
    g.run.programs.forEach((p) => { p.entries = []; p.entry = 0; p.step = 0; });
    g.run.programs[0].entries = [{ op: 'command', command: 'promote', target: 'titanium', count: 1 }];
    g.run.programs[0].processors = ${PROCS};
    g.run.buildings.data_center = { owned: ${PROCS}, active: ${PROCS}, bonus: 0, free: ${PROCS}, unpaid: 0 };
    g.run.buildings.battery = { owned: 40, active: 40, bonus: 0, free: 40, unpaid: 0 };
    g.run.buildings.solar_panel = { owned: 400, active: 400, bonus: 0, free: 400, unpaid: 0 };
    g.run.resources.processors = '${PROCS}.000000';
    g.run.resources.energy = '3000.000000';
    g.run.resources.credits = '50000.000000';
    g.run.research = ['market_awareness', 'trade_promotion'];
  }`);
  const card = await view(`(() => { const c = v.commands.find((x) => x.id === 'promote_titanium'); return { costs: c.costs, description: c.description }; })()`);
  check(Number(card.costs.credits) === 2 && Number(card.costs.energy) === 1, `a Promote costs ${JSON.stringify(card.costs)}: "${card.description}"`);
  let top = 0;
  for (let day = 1; day <= 12; day++) {
    const was = await now();
    await page.jump(1);
    await page.clearModals();
    const is = await now();
    const ran = await view(`v.programs[0].processors`);
    let want = was.level + (0.5 - was.level) * 0.02;
    for (let i = 0; i < ran; i++) want += (1.25 - want) * 0.015;
    top = Math.max(top, is.level, is.demand);
    if (day < 4 || day === 12) {
      check(ran === PROCS && near(is.level, want), `day ${day}: ${ran} Promotes take the level ${was.level} to ${is.level} (by the rule ${want.toFixed(6)}); demand ${is.demand}`);
      check(near(was.credits - is.credits, 2 * ran, 0.01), `day ${day}: they cost ${(was.credits - is.credits).toFixed(2)} credits`);
    }
  }
  const held = await now();
  check(held.level > 1.15 && top <= 1.25 && held.max === 1.25, `the level holds at ${held.level}, never over 1.25 (most seen ${top})`);
  console.log(`     the table: ${await cell()}`);
  await capture(b, resolve(out, 'promoted.png'));

  // 2. What a launch pays, by its demand, and Big Launch.
  // The day's energy rate (no cap in it) with the Promotes, then without.
  const rate = () => view(`Number(v.resources.find((r) => r.id === 'energy').per_day)`);
  const promoting = await rate();
  await page.editSave(`(g) => { g.run.programs[0].entries = []; }`);
  await page.jump(1);
  await page.clearModals();
  const idle = await rate();
  check(near(idle - promoting, PROCS, 0.01), `${PROCS} Promotes use ${(idle - promoting).toFixed(2)} energy a day`);
  await atDemand('1.050000');
  console.log(`     at 105%: ${await cell()}`);
  const q0 = await big();
  check(q0 && !q0.done && q0.goal.includes('110%') && q0.reward.includes('125%'), `Big Launch is open: "${q0?.goal}" / "${q0?.reward}"`);
  const paid105 = await fly(0);
  await page.jump(1);
  await page.clearModals();
  const q1 = await big();
  check(q1 && !q1.done, `a full launch at 105% paid ${paid105.toFixed(1)} and leaves it open: ${JSON.stringify(q1?.progress)}`);
  await atDemand('1.100000');
  const paid110 = await fly(0);
  check(near(paid110 / paid105, 1.1 / 1.05, 1e-3), `at 110% it paid ${paid110.toFixed(1)}, ${(paid110 / paid105).toFixed(4)} times as much`);
  await page.jump(1);
  await page.clearModals();
  check((await big())?.done === true, 'that launch finishes it');
  await atDemand('1.250000');
  console.log(`     at the ceiling: ${await cell()}`);
  const paid125 = await fly(0);
  check(near(paid125 / paid105, 1.25 / 1.05, 1e-3), `at 125% a launch paid ${paid125.toFixed(1)}`);

  // 3. The next run's first full launch.
  await page.endRun();
  await page.clearModals();
  await page.speed(0);
  await page.editSave(`(g) => { g.run.research = ['market_awareness']; }`);
  await atDemand('0.400000');
  await page.panel('launch_pads');
  const note = await evaluate(`document.querySelector('[data-testid="top-price"]')?.textContent ?? ''`);
  const table = await evaluate(`document.querySelector('[data-testid="top-price-table"]')?.textContent ?? ''`);
  check(note.includes('125% demand') && table.includes('125% demand'), `the pad says "${note}", the table "${table}"`);
  const why = await view(`v.pads[0].top_price`);
  const unit = await view(`({ base: Number(m.pay.base), bonus: Number(m.pay.bonus) })`);
  await capture(b, resolve(out, 'top_price.png'));
  const first = await fly(0);
  check(near(first, unit.base * 100 * 1.25 * unit.bonus, 0.05), `the first full launch, the market at 40%, paid ${first.toFixed(2)} (${JSON.stringify(why)})`);
  const second = await fly(1);
  check(second < first * 0.4, `the second sells at the market's: ${second.toFixed(2)}`);
  check(b.errors.length === 0, `page errors: ${JSON.stringify(b.errors)}`);
} finally {
  await b.close();
}
console.log(failures ? `${failures} FAILED` : 'all ok');
process.exit(failures ? 1 : 0);
