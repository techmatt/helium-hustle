// 643's browser checks, against a `vite preview` of this tree's build (from the repo root), a part a browser:
//
//   HH_URL=http://localhost:PORT/ node experiments/results/643_retirement_forecast/check.mjs <part>
//
//   card    no section before the Retirement card, then there as it comes, in the next run and not in Sandbox
//   looks   headline, chart, table and next step agree, at 1280, 2560 and narrow, both themes; folded; the hovers; the swarm first
//   dream   a player starts dreaming: the date moves out for 20 days, then holds, and the headline never turns back
//   speed   200x with the page open, the section there against not (the card unseen), CPU a day
// Screenshots go to out/.
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, q, sleep } from '../../../web/scripts/cdp.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const PART = process.argv[2];
const out = resolve(root, 'out/643_retirement_forecast/check');
mkdirSync(out, { recursive: true });
let failed = false;
const check = (name, ok, note = '') => {
  if (!ok) failed = true;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note === '' ? '' : `: ${typeof note === 'string' ? note : JSON.stringify(note)}`}`);
};
const PORTS = { card: 9300, looks: 9800, dream: 10300, speed: 10800 };
const b = await launch({ width: 1280, height: 1000, emulate: true, profileRoot: resolve(out, `profile-${PART}`), portBase: PORTS[PART] });
const { evaluate } = b;
const d = driver(b, { url: pageUrl('check643'), readyMs: 30000 });
const shot = (name) => capture(b, resolve(out, `${name}.png`));
const size = (w, h) => b.send('Emulation.setDeviceMetricsOverride', { width: w, height: h, deviceScaleFactor: 1, mobile: false });
const SECTION = '[data-testid="boredom-forecast"]';
const forecast = () => evaluate(`window.hhDebug.view().boredom.forecast`);
const text = (sel) => evaluate(`document.querySelector(${q(sel)})?.textContent.replace(/\\s+/g, ' ').trim() ?? null`);
const there = () => evaluate(`!!document.querySelector(${q(SECTION)})`);

/** Act 2 mid-way, on run day `day` with `boredom`, the card seen or not, no program running. */
const start = async ({ day = 498, boredom = 198, card = true, program = null } = {}) => {
  await d.load();
  await d.namedCheckpoint('mid_act2');
  await d.clearModals();
  await d.speed(0);
  await d.editSave(`(g) => {
    g.run.day = ${day};
    g.run.resources.boredom = '${boredom.toFixed(6)}';
    delete g.run.boredom_recent;
    delete g.run.boredom_line;
    g.career.seen_events = g.career.seen_events.filter((e) => e !== 'retirement_card');
    delete g.run.events.retirement_card;
    g.career.flags = g.career.flags.filter((f) => f !== 'retired_in_act2');
    if (${card}) g.career.seen_events = [...g.career.seen_events, 'retirement_card'].sort();
    for (const [id, n] of [['battery', 40], ['storage_depot', 40]]) g.run.buildings[id] = { owned: n, active: n, bonus: 0, free: n, unpaid: 0 };
    g.run.programs.forEach((p, i) => { p.entries = []; p.processors = i === 0 ? 1 : 0; });
  }`);
  await d.completeResearch();
  await d.cheats();
  for (const id of ['energy', 'he3']) await d.grant(id, 500);
  if (program) await d.writeProgram(0, program);
  await d.closeTakeover('programs').catch(() => {});
  await d.clearModals();
  await d.speed(0);
  await d.panel('retirement');
  await sleep(300);
};

/** What the section shows, read off the page. */
const READ = `(() => {
  const s = document.querySelector(${q(SECTION)});
  if (!s) return null;
  const t = (e) => e?.textContent.replace(/\\s+/g, ' ').trim() ?? null;
  const svg = s.querySelector('svg');
  const box = (e) => { const r = e.getBoundingClientRect(); return [r.left, r.top, r.right, r.bottom].map(Math.round); };
  const labels = [...svg.querySelectorAll('text')].map((e) => [t(e), box(e)]);
  const hit = labels.flatMap(([a, x], i) => labels.slice(i + 1).filter(([, y]) => x[0] < y[2] - 1 && y[0] < x[2] - 1 && x[1] < y[3] - 2 && y[1] < x[3] - 2).map(([c]) => a + ' / ' + c));
  const edge = svg.getBoundingClientRect();
  const cut = labels.filter(([, x]) => x[0] < edge.left - 1 || x[2] > edge.right + 1).map(([a]) => a);
  const order = [...document.querySelectorAll('[data-panel="retirement"] .fold-head')].map((e) => t(e).slice(2, 20));
  return {
    headline: t(s.querySelector('[data-testid="forecast-headline"]')), year: t(s.querySelector('[data-testid="forecast-cross"] text')),
    next: t(s.querySelector('[data-testid="forecast-next"]')),
    head: t(s.querySelector('thead')), rows: [...s.querySelectorAll('tbody tr')].map((r) => [r.dataset.source, t(r.children[0]), t(r.children[1])]),
    labels: labels.map(([a]) => a), hit, cut, order,
    chart: box(s.querySelector('.rf-chart')), side: box(s.querySelector('.rf-side')), section: box(s),
    wide: s.scrollWidth > s.clientWidth + 1,
  };
})()`;
const plain = (x) => Number(x.replace('−', '-').replace('+', '').replace(/,/g, ''));
const tipAt = async (sel) => {
  await d.hover(sel);
  return evaluate(`(() => { const c = document.querySelector('#help-card'); return c && getComputedStyle(c).visibility !== 'hidden' ? c.innerText.trim() : null; })()`);
};

const agree = async (tag) => {
  const [r, f] = [await evaluate(READ), await forecast()];
  const days = f.days;
  const words = r.headline.match(/in about (.*) \((\d+)\)/);
  const [, time, year] = words ?? [];
  const n = (unit) => Number(time?.match(new RegExp(`(\\d+) ${unit}`))?.[1] ?? 0);
  const said = n('year') * 365 + n('month') * (365 / 12) + n('day');
  const slack = days < 61 ? 2 : 31;
  check(`${tag}: the headline is the engine's day`, !!words && Math.abs(said - days) <= slack, `${r.headline} (${days} days)`);
  check(`${tag}: the chart's year is the headline's`, r.year === year, `${r.year}`);
  const [net, ...rows] = r.rows;
  const sum = rows.reduce((a, x) => a + plain(x[2]), 0);
  check(`${tag}: the rows add up to the net`, Math.abs(sum - plain(net[2])) < 0.03 && Math.abs(plain(net[2]) - Number(f.net)) < 0.006, r.rows.map((x) => x.slice(1).join(' ')).join(' | '));
  const step = r.next?.match(/to ([\d.]+) a day on day ([\d,]+)/);
  check(`${tag}: the next step is the line's next bend`, !!step && (plain(step[2]) > f.ahead.at(-1)[0] || f.ahead.some(([day]) => day === plain(step[2]))), r.next ?? '');
  check(`${tag}: no label cut or over another`, r.hit.length + r.cut.length === 0 && !r.wide, { hit: r.hit, cut: r.cut, labels: r.labels });
  return { r, f };
};

const parts = {
  async card() {
    await start({ card: false, boredom: 300 });
    const cap = Number(await evaluate(`window.hhDebug.view().boredom.cap`));
    check('no section before the card', !(await there()) && (await forecast()) === null, `cap ${cap}`);
    await d.setBoredom(Math.ceil(cap / 2) + 1);
    await d.jump(1);
    await d.clearModals();
    await d.speed(0);
    await d.panel('retirement');
    const order = (await evaluate(READ)).order;
    const at = order.findIndex((x) => x.startsWith('Boredom forecast'));
    check('the card brings it, after This run and before the next base', await there() && order[at - 1].startsWith('This run') && order[at + 1].startsWith('Your next base'), order);
    await d.retire();
    await d.clearModals();
    await d.speed(0);
    await d.panel('retirement');
    check('there on a later run\'s first days', await there(), `day ${await d.day()}`);
    await evaluate(`document.getElementById('sandbox-toggle').click()`);
    await sleep(300);
    check('not in Sandbox', !(await there()));
  },
  async looks() {
    await start({ program: 'sell cloud compute\ndream' });
    await d.jump(40);
    await d.clearModals();
    await d.speed(0);
    await d.panel('retirement');
    await sleep(300);
    for (const theme of ['light', 'dark'])
      for (const [w, h] of [[1280, 1000], [2560, 1330]]) {
        await size(w, h);
        await evaluate(`document.documentElement.dataset.theme = '${theme}'`);
        await sleep(400);
        await evaluate(`document.querySelector(${q(SECTION)}).scrollIntoView({ block: 'center' })`);
        const { r } = await agree(`${theme} ${w}`);
        const [chart, side] = [r.chart[2] - r.chart[0], r.side[2] - r.side[0]];
        check(`${theme} ${w}: chart two thirds, table one, side by side`, r.side[0] > r.chart[2] && Math.abs(chart / (chart + side) - 2 / 3) < 0.05, `${chart} + ${side}`);
        check(`${theme} ${w}: the column is headed Last 20 days`, r.head === 'Last 20 days', r.head);
        await shot(`looks_${theme}_${w}`);
      }
    await size(1280, 1000);
    await sleep(300);
    console.log(`     headline's hover: ${(await tipAt('[data-testid="forecast-headline"]'))?.replace(/\n+/g, ' / ')}`);
    await shot('hover');
    for (const source of await evaluate(`[...document.querySelectorAll('[data-testid="forecast-table"] tr[data-help], [data-testid="forecast-table"] tr[data-tip]')].map((e) => e.dataset.source)`)) console.log(`     ${source}'s hover: ${(await tipAt(`[data-testid="forecast-table"] tr[data-source="${source}"] td`))?.replace(/\n+/g, ' / ').slice(0, 220)}`);
    await d.click(`${SECTION} .fold-head`);
    console.log(`     folded: ${await text(`${SECTION} .fold-head`)}`);
    check('folded, the title gives the date', /in about .* \(\d{4}\)/.test(await text(`${SECTION} .fold-head`)));
    await d.click(`${SECTION} .fold-head`);
    await size(900, 1000);
    await sleep(400);
    const narrow = await evaluate(READ);
    check('narrow: the table under the chart', narrow.side[1] >= narrow.chart[3], { chart: narrow.chart, side: narrow.side });
    await evaluate(`document.querySelector(${q(SECTION)}).scrollIntoView({ block: 'center' })`);
    await shot('narrow');
    await size(1280, 1000);
    // Near the arrival, little boredom: the swarm comes first.
    await d.editSave(`(g) => { g.saga.timeline.day = g.saga.timeline.arrival - 300; g.run.resources.boredom = '10.000000'; }`);
    await d.clearModals();
    await d.speed(0);
    await d.panel('retirement');
    await sleep(300);
    check('the swarm first', (await text('[data-testid="forecast-headline"]')) === "Boredom won't retire you before the swarm arrives.");
    await shot('never');
    // Dream with nothing left to take off.
    await start({ boredom: 2, program: 'dream' });
    await d.jump(25);
    await d.clearModals();
    await d.speed(0);
    await d.panel('retirement');
    const row = '[data-testid="forecast-table"] tr[data-source="command:dream"]';
    const note = await evaluate(`document.querySelector(${q(row)})?.dataset.helpNote ?? null`);
    check('a relief with too little boredom says so, on its card', /too low/.test(note ?? '') && (await tipAt(`${row} td`))?.includes(note), note ?? '');
    await agree('held at 0');
    await evaluate(`document.querySelector(${q(SECTION)}).scrollIntoView({ block: 'center' })`);
    await shot('held_at_0');
  },
  async dream() {
    await start({ day: 700, boredom: 250 });
    await d.jump(25);
    await d.clearModals();
    await d.speed(0);
    await d.writeProgram(0, 'dream');
    await d.closeTakeover('programs').catch(() => {});
    await d.panel('retirement');
    const seen = [];
    for (let i = 0; i < 45; i++) {
      const f = await forecast();
      seen.push([(await d.day()) + f.days, await text('[data-testid="forecast-headline"]')]);
      await d.jump(1);
    }
    const ends = seen.map((x) => x[0]);
    console.log(ends.join(' '));
    check('moves out for 20 days', ends.slice(1, 21).every((e, i) => e > ends[i]), `${ends[0]} to ${ends[20]}`);
    check('then holds', ends.slice(20).every((e) => e === ends[20]));
    console.log(`     ${seen[0][1]} → ${seen[20][1]} → ${seen[44][1]}`);
  },
  async speed() {
    const read = {};
    for (const card of [true, false, true, false]) {
      await start({ day: 20, boredom: 100, card, program: 'dream\nsell cloud compute\nsell cloud compute' });
      await b.send('Performance.enable');
      const cpu = async () => (await b.send('Performance.getMetrics')).result.metrics.find((m) => m.name === 'TaskDuration').value;
      // Past the popups the first days bring: one open holds the clock.
      await d.jump(60);
      await d.clearModals();
      await d.autoStory();
      await d.speed(200);
      await sleep(500);
      const [c0, d0, t0] = [await cpu(), await d.day(), Date.now()];
      await sleep(5000);
      const [c1, d1, t1] = [await cpu(), await d.day(), Date.now()];
      await d.speed(0);
      await d.clearModals();
      await evaluate(`document.querySelector(${q(SECTION)})?.scrollIntoView({ block: 'center' })`);
      if (card) await shot('after_a_long_run');
      if (card) await agree('after a long run');
      check('the clock ran', d1 - d0 > 800, `${d1 - d0} days`);
      (read[card] ??= []).push([((c1 - c0) * 1000) / (d1 - d0), ((d1 - d0) * 1000) / (t1 - t0), await there()]);
    }
    for (const [card, r] of Object.entries(read)) console.log(`     section ${card === 'true' ? 'there' : 'not there'}: ${r.map(([ms, rate, s]) => `${ms.toFixed(2)} ms CPU a day, ${rate.toFixed(0)} days a second (${s})`).join('; ')}`);
  },
};
try {
  await parts[PART]();
} catch (e) {
  check(`${PART} ran`, false, String(e.stack ?? e));
  await shot(`error_${PART}`).catch(() => {});
}
await b.close?.();
console.log(failed ? 'FAILED' : 'DONE');
process.exit(failed ? 1 : 0);
