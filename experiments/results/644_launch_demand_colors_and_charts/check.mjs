// 644's browser checks, against a `vite preview` of this tree's build (from the repo root), a part a browser:
//
//   HH_URL=http://localhost:PORT/ node experiments/results/644_launch_demand_colors_and_charts/check.mjs <part>
//
//   looks   a good at each of the four labels: its color on a pad, the Mass Driver, in Markets and on its launch's line,
//           without and with Market Awareness, with speculators, at 1280 and 2560, both themes
//   charts  each chart against the demand read day by day, its hover, a young run's, a game from before the charts
//           (650 redrew the charts, its dotted line gone: this part no longer runs, 650's `check.mjs charts` does)
//   speed   200x with the page open, three times (HH_BASE=1 on a build from before the charts, to compare)
// Screenshots go to out/.
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, q, sleep } from '../../../web/scripts/cdp.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const PART = process.argv[2];
const out = resolve(root, 'out/644_launch_demand_colors_and_charts/check');
mkdirSync(out, { recursive: true });
let failed = false;
const check = (name, ok, note = '') => {
  if (!ok) failed = true;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note === '' ? '' : `: ${typeof note === 'string' ? note : JSON.stringify(note)}`}`);
};
const b = await launch({ width: 1280, height: 1000, emulate: true, profileRoot: resolve(out, `profile-${PART}`), portBase: { looks: 9300, charts: 9800, speed: 10300 }[PART] });
const { evaluate } = b;
const d = driver(b, { url: pageUrl('check644'), readyMs: 30000 });
const shot = (name) => capture(b, resolve(out, `${name}.png`));
const size = (w, h) => b.send('Emulation.setDeviceMetricsOverride', { width: w, height: h, deviceScaleFactor: 1, mobile: false });
const AT = { circuits: ['0.1', 'LOW'], he3: ['0.3', 'MEDIUM'], propellant: ['0.6', 'HIGH'], titanium: ['0.9', 'VERY HIGH'] };
const GOODS = Object.keys(AT);

const fresh = async () => {
  await d.load();
  await d.namedCheckpoint('mid_act2');
  await d.clearModals();
  await d.speed(0);
};
/** Four full pads and a full Mass Driver, each good at its demand; `crowd`: speculators on he3, its demand theirs in. */
const pads = async (aware, crowd = false) => {
  await d.editSave(`(g) => {
    const at = ${q(AT)};
    for (const [good, [demand]] of Object.entries(at)) Object.assign(g.run.markets[good], { demand: demand + '00000', level: demand + '00000', swing: '1.000000', speculators: '0.000000' });
    g.run.waves.landed = ${crowd} ? 1 : 0;
    if (${crowd}) Object.assign(g.run.markets.he3, { level: '0.800000', speculators: '100.000000', demand: '0.200000' });
    g.run.pads = Object.keys(at).map((good) => ({ good, paused: false, cargo: '100.000000', cooldown: 0 }));
    for (const [id, n] of [['launch_pad', 4], ['mass_driver', 1], ['battery', 60]]) g.run.buildings[id] = { owned: n, active: n, bonus: 0, free: n, unpaid: 0 };
    g.run.driver = { good: 'titanium', cargo: '100.000000' };
    g.run.resources.propellant = '200.000000';
    g.run.resources.energy = '900.000000';
    g.run.top_price = false;
    g.run.research = g.run.research.filter((x) => x !== 'market_awareness');
    if (${aware}) g.run.research = [...g.run.research, 'market_awareness'].sort();
    g.run.programs.forEach((p) => { p.processors = 0; });
    if (${!process.env.HH_BASE}) g.run.demand_history = Object.fromEntries(Object.keys(at).map((good, k) => [good, Array.from({ length: 59 }, (_, i) => (0.6 + 0.5 * Math.sin(i / 7 + k)).toFixed(6))]));
  }`);
  await d.panel('launch_pads');
  await sleep(300);
};
/** Each color on the page, in one canonical form, by where it is; and the four tokens'. */
const READ = `(() => {
  const color = (e) => e && getComputedStyle(e).color;
  const probe = document.createElement('span');
  document.body.append(probe);
  const token = (v) => { probe.style.color = v; return getComputedStyle(probe).color; };
  const tokens = { LOW: token('var(--neg)'), MEDIUM: token('var(--text)'), HIGH: token('var(--demand-high)'), 'VERY HIGH': token('var(--demand-top)') };
  probe.remove();
  const row = (g) => document.querySelector('[data-panel="launch_pads"] tr[data-good="' + g + '"]');
  const table = document.querySelector('.pay-table');
  const wrap = table.parentElement;
  const lines = (e) => { const range = document.createRange(); range.selectNodeContents(e); return new Set([...range.getClientRects()].filter((x) => x.width > 1).map((x) => Math.round(x.top / 12))).size; };
  return {
    tokens,
    pads: [...document.querySelectorAll('[data-pad]')].map((e) => { const x = e.querySelector('[data-testid^="pays-"] [data-tier]'); return [x?.dataset.tier ?? null, color(x), x?.textContent]; }),
    driver: (() => { const x = document.querySelector('[data-testid="driver-pays"] [data-tier]'); return [x?.dataset.tier, color(x)]; })(),
    rows: Object.fromEntries(${q(GOODS)}.map((g) => { const r = row(g); const cell = r.querySelector('[data-pay="demand"]'); const unit = r.querySelector('[data-pay="unit"] [data-tier]'); return [g, { text: cell.textContent.trim(), demand: color(cell.querySelector('span') ?? cell), unit: color(unit), unitTier: unit.dataset.tier, chart: !!r.querySelector('polyline'), height: Math.round(r.getBoundingClientRect().height) }]; })),
    lines: [...document.querySelectorAll('[data-testid="activity-list"] li[data-kind="shipment"]')].slice(0, 4).map((l) => { const x = l.querySelector('[data-tier]'); return [l.textContent, x?.dataset.tier, color(x)]; }),
    cols: [...table.querySelectorAll('th')].map((e) => Math.round(e.getBoundingClientRect().width)),
    wide: [table.scrollWidth - wrap.clientWidth, wrap.scrollWidth - wrap.clientWidth, document.documentElement.scrollWidth - innerWidth],
    wraps: [...table.querySelectorAll('td > .help-term, .demand-cell > .help-term, [data-pay="unit"]')].filter((e) => e.getBoundingClientRect().height > 60 || lines(e) > 2).map((e) => e.textContent),
    head: [...table.querySelectorAll('th')].map((e) => e.textContent),
  };
})()`;
const tipAt = async (sel) => {
  await d.hover(sel);
  return evaluate(`(() => { const c = document.querySelector('#help-card'); return c && getComputedStyle(c).visibility !== 'hidden' ? c.innerText.trim() : null; })()`);
};
const charts = () =>
  evaluate(`Object.fromEntries([...document.querySelectorAll('[data-demand-chart]')].map((e) => [e.dataset.demandChart, { points: e.querySelector('polyline').getAttribute('points').split(' ').map((p) => p.split(',').map(Number)), rest: Number(e.querySelector('.spark-rest').getAttribute('y1')) }]))`);
const demands = () => evaluate(`Object.fromEntries(window.hhDebug.view().markets.map((m) => [m.good, Number(m.demand)]))`);

const parts = {
  async looks() {
    await fresh();
    for (const [aware, crowd] of [[false, false], [true, false], [true, true]]) {
      await pads(aware, crowd);
      const tag = `${aware ? 'aware' : 'unaware'}${crowd ? ', speculators' : ''}`;
      const before = await evaluate(READ);
      const sold = (g) => (crowd && g === 'he3' ? 'LOW' : AT[g][1]);
      GOODS.forEach((g, i) => check(`${tag}: ${g}'s pad is ${sold(g)}`, before.pads[i][0] === sold(g) && before.pads[i][1] === before.tokens[sold(g)], before.pads[i]));
      for (let i = 0; i < 4; i++) {
        await d.click(`[data-testid="launch-${i}"]`);
        await sleep(150);
      }
      const after = await evaluate(READ);
      [...GOODS].reverse().forEach((g, i) => check(`${tag}: ${g}'s line is ${sold(g)}`, after.lines[i]?.[1] === sold(g) && after.lines[i][2] === after.tokens[sold(g)], after.lines[i]));
      check(`${tag}: an empty pad pays nothing and has no color`, after.pads.every((p) => p[0] === null), after.pads);
      // The launches lowered the demands: back to where they were, the lines kept.
      await pads(aware, crowd);
      for (const theme of ['light', 'dark'])
        for (const [w, h] of [[1280, 1000], [2560, 1330]]) {
          await size(w, h);
          await evaluate(`document.documentElement.dataset.theme = '${theme}'`);
          await sleep(300);
          const r = await evaluate(READ);
          const t = `${tag} ${theme} ${w}`;
          check(`${t}: the four differ`, new Set(Object.values(r.tokens)).size === 4, r.tokens);
          for (const g of GOODS) {
            const x = r.rows[g];
            const label = crowd && g === 'he3' ? 'VERY HIGH' : AT[g][1];
            check(`${t}: ${g} in Markets`, x.demand === r.tokens[label] && x.unit === r.tokens[sold(g)] && x.text.includes(label) && x.chart === aware, x);
          }
          check(`${t}: pads, the Mass Driver and lines`, r.pads.every((p, i) => p[1] === r.tokens[sold(GOODS[i])]) && r.driver[1] === r.tokens['VERY HIGH'] && [...GOODS].reverse().every((g, i) => r.lines[i][2] === r.tokens[sold(g)]));
          check(`${t}: the table fits`, r.wide.every((x) => x <= 0) && r.wraps.length === 0, { wide: r.wide, wraps: r.wraps, head: r.head, cols: r.cols });
          await evaluate(`document.querySelector('.pay-table').scrollIntoView({ block: 'end' })`);
          await shot(`looks_${tag.replace(/\W+/g, '_')}_${theme}_${w}`);
        }
      await size(1280, 1000);
    }
  },
  async charts() {
    await fresh();
    await d.editSave(`(g) => {
      delete g.run.demand_history;
      g.run.programs.forEach((p) => { p.processors = 0; });
      if (!g.run.research.includes('market_awareness')) g.run.research = [...g.run.research, 'market_awareness'].sort();
      // As main saved it: its config without the charts' param, and that config's hash on the save.
      delete g.config.modules.demand.params.history_days;
      save.configHash = '36e410d1a089318d';
    }`).catch((e) => check('a game from before the charts loads', false, String(e)));
    await d.panel('launch_pads');
    const seen = [await demands()];
    let c = await charts();
    check('a game from before the charts draws from today on', Object.values(c).every((x) => x.points.length === 1), Object.values(c).map((x) => x.points.length));
    console.log(`     its hover: ${await tipAt('[data-demand-chart="he3"]')}`);
    const max = await evaluate(`Number(window.hhDebug.view().markets[0].parts.max)`);
    const agree = async (tag) => {
      c = await charts();
      const want = seen.slice(-60);
      for (const g of GOODS) {
        const p = c[g].points;
        const off = want.map((x, i) => Math.abs((27 - p[i]?.[1]) / 24 - x[g] / max));
        check(`${tag}: ${g}'s chart is its last ${want.length} days`, p.length === want.length && Math.max(...off) < 0.006 && p.at(-1)[0] === 97, `${p.length} points, most off ${Math.max(...off).toFixed(4)}, from x ${p[0][0]}`);
        const tip = await tipAt(`[data-demand-chart="${g}"]`);
        const m = tip?.match(/last (\d+) days, demand was highest (today|(\d+) days? ago), at ([\d.]+)%, and lowest (today|(\d+) days? ago), at ([\d.]+)%/);
        const on = (ago) => want.at(-1 - Number(ago ?? 0))[g] * 100;
        const all = want.map((x) => x[g] * 100);
        check(`${tag}: ${g}'s hover`, !!m && Number(m[1]) === want.length && Math.abs(on(m[3]) - m[4]) < 0.11 && Math.abs(on(m[6]) - m[7]) < 0.11 && Math.abs(Math.max(...all) - m[4]) < 0.11 && Math.abs(Math.min(...all) - m[7]) < 0.11, tip);
      }
      check(`${tag}: one scale`, new Set(Object.values(c).map((x) => x.rest)).size === 1, `rest at y ${c.he3.rest}`);
    };
    for (let day = 1; day <= 75; day++) {
      await d.jump(1);
      await d.clearModals();
      seen.push(await demands());
      if (day === 20) await agree('20 days on');
    }
    await d.panel('launch_pads');
    await agree('75 days on');
    await evaluate(`document.querySelector('.pay-table').scrollIntoView({ block: 'center' })`);
    await d.hover('[data-demand-chart="titanium"]');
    await shot('charts_hover');
    const was = (await charts()).he3.points.length;
    await d.load();
    await d.speed(0);
    await d.panel('launch_pads');
    check('a reload keeps them', (await charts()).he3.points.length === was);
  },
  async speed() {
    for (let i = 0; i < 3; i++) {
      await fresh();
      await pads(true);
      await d.editSave(`(g) => { g.run.resources.boredom = '0.000000'; g.run.day = 20; }`);
      await d.jump(70);
      await d.clearModals();
      await d.autoStory();
      await d.panel('launch_pads');
      await b.send('Performance.enable');
      const cpu = async () => (await b.send('Performance.getMetrics')).result.metrics.find((m) => m.name === 'TaskDuration').value;
      await d.speed(200);
      await sleep(500);
      const [c0, d0, t0] = [await cpu(), await d.day(), Date.now()];
      await sleep(5000);
      const [c1, d1, t1] = [await cpu(), await d.day(), Date.now()];
      const open = await evaluate(`!!document.querySelector('.pay-table')`);
      await d.speed(0);
      console.log(`     ${(((c1 - c0) * 1000) / (d1 - d0)).toFixed(2)} ms CPU a day, ${(((d1 - d0) * 1000) / (t1 - t0)).toFixed(0)} days a second (Markets there: ${open}, ${d1 - d0} days)`);
    }
  },
};
try {
  await parts[PART]();
} catch (e) {
  check(`${PART} ran`, false, String(e.stack ?? e));
  await shot(`error_${PART}`).catch(() => {});
}
if (b.errors?.length) check('no page error', false, b.errors);
await b.close?.();
console.log(failed ? 'FAILED' : 'DONE');
process.exit(failed ? 1 : 0);
