// 606's browser check, against a `vite preview` (HH_URL), after `npm run build` (~30 s):
//   HH_URL=http://localhost:<port>/ node experiments/results/606_earth_tech_gets_science_last/check.mjs
// Timeline 4's start with ten Research Labs and power for them, the slider at 100% and a Science Institute Grant asking
// science. (a) It asks less than the labs make: it gets its full rate, Earth the rest, the stock stands still, and Science's
// breakdown (Stats, Resources) adds up, Earth's row last. (b) It asks more: Earth gets nothing and saved science falls.
// (c) The labs without energy: a muted 0 in Last day beside their average. Shots: out/<item>/shots.
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const out = resolve(root, 'out/606_earth_tech_gets_science_last');
const shots = resolve(out, 'shots');
mkdirSync(shots, { recursive: true });

let failed = 0;
const check = (name, ok, note = '') => {
  if (!ok) failed++;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note !== '' ? `: ${note}` : ''}`);
};

const b = await launch({ width: 1600, height: 1000, profileRoot: resolve(out, 'profile'), portBase: 9360 });
const { evaluate } = b;
const d = driver(b, { url: pageUrl('check606'), settle: 500 });
const view = (js) => evaluate(`((v) => (${js}))(window.hhDebug.view())`);
const science = () =>
  view(`(() => {
    const rows = v.breakdown.find((x) => x.resource === 'science').rows.map((r) => [r.source, Number(r.produced) - Number(r.consumed)]);
    return { rows, by: Object.fromEntries(rows), stock: Number(v.resources.find((r) => r.id === 'science').amount), earth: Number(v.earth_tech.from_funnel) };
  })()`);
// The table's cells as the player reads them: [source, last day, average, is the last day muted].
const table = (sel) =>
  evaluate(`[...document.querySelectorAll('${sel} tr[data-source]')].map((r) => {
    const c = [...r.querySelectorAll('td')];
    return [r.dataset.source, c[1].innerText, c[2]?.innerText ?? null, c[1].classList.contains('muted')];
  })`);
const near = (a, x) => Math.abs(a - x) < 1e-4;
const total = (rows) => rows.reduce((s, [, n]) => s + n, 0);
const number = (s) => Number(s.replace('−', '-').replace('+', ''));

try {
  await d.load();
  await d.cheats();
  await d.namedCheckpoint('mid_act2');
  await d.clearModals();
  const setUp = (rate) => `(g) => {
    const own = (n) => ({ owned: n, active: n, bonus: 0, free: 0, unpaid: 0 });
    g.run.buildings.solar_panel = own(20);
    g.run.buildings.research_lab = own(10);
    g.run.buildings.storage_depot = own(5);
    g.run.programs.forEach((p) => { p.entries = []; });
    Object.assign(g.run.resources, { science: '100.000000', circuits: '50.000000', energy: '50.000000' });
    g.saga.earth_tech.funnel = 100;
    g.run.project_rates.science_institute_grant = { science: '${rate}.000000' };
  }`;
  for (const [part, rate] of [['a', 6], ['b', 40]]) {
    await d.editSave(setUp(rate));
    await d.heldJump(1);
    await d.clearModals();
    await d.speed(0);
    const before = (await science()).stock;
    await d.heldJump(1);
    await d.clearModals();
    await d.speed(0);
    const s = await science();
    const made = s.by['building:research_lab'];
    const sent = -(s.by.funnel ?? 0);
    const took = -(s.by.projects ?? 0);
    const say = `labs +${made}, project −${took}, Earth −${sent}, stock ${before} → ${s.stock}`;
    check(`${part}: the project gets its full rate`, near(took, rate), say);
    check(`${part}: Earth gets the rest`, near(sent, Math.max(0, made - took)));
    check(`${part}: the breakdown adds up to the stock's change`, near(total(s.rows), s.stock - before), String(total(s.rows)));
    if (part === 'b') continue;
    check('a: more was made than the project took', made > took);
    check('a: Earth is the last row', s.rows.at(-1)[0] === 'funnel');
    await d.panel('stats');
    await sleep(400);
    const cells = await table('[data-panel="stats"] [data-breakdown="science"]');
    console.log(`     Stats: ${JSON.stringify(cells)}`);
    const [net, ...rest] = cells;
    check('a: Stats adds up, as shown', net[0] === 'net' && Math.abs(number(net[1]) - rest.reduce((x, r) => x + number(r[1]), 0)) < 0.11);
    check('a: no blank cell in any breakdown', await evaluate(`[...document.querySelectorAll('.breakdown-table td.num')].every((c) => c.innerText.trim() !== '')`));
    await capture(b, resolve(shots, 'a_stats.png'));
    await d.panel('earth_lab');
    await sleep(400);
    const rate100 = await evaluate(`document.querySelector('[data-testid="et-funnel-rate"]').innerText`);
    const words = await evaluate(`document.querySelector('[data-part="funnel"]').innerText.replace(/\\s+/g, ' ')`);
    check("a: the Earth Tech page's rate is what is sent", Math.abs(parseFloat(rate100) - s.earth) < 0.11, `${words} (sent ${s.earth})`);
    await capture(b, resolve(shots, 'a_earth.png'));
    await d.closeTakeover('earth_lab');
  }
  await d.editSave(`(g) => { g.run.buildings.solar_panel.active = 0; g.run.resources.energy = '0.000000'; delete g.run.project_rates.science_institute_grant; }`);
  await d.heldJump(1);
  await d.clearModals();
  await d.speed(0);
  await d.panel('stats');
  await sleep(400);
  const cells = await table('[data-panel="stats"] [data-breakdown="science"]');
  const lab = cells.find((r) => r[0] === 'building:research_lab');
  check('c: the unpowered labs read a muted 0 beside their average', lab?.[1] === '0' && lab[3] && /^\+/.test(lab[2]), JSON.stringify(cells));
  await capture(b, resolve(shots, 'c_stats.png'));
} catch (e) {
  failed++;
  console.log(`FAIL ${e.stack}`);
} finally {
  await b.close();
}
console.log(failed ? `${failed} failed` : 'all ok');
process.exit(failed ? 1 : 0);
