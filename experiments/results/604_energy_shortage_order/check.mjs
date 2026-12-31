// 604's browser check (~20 s), against a `vite preview` (HH_URL), after `npm run build`:
//   HH_URL=http://localhost:<port>/ node experiments/results/604_energy_shortage_order/check.mjs
// A base with Matt's counts but fewer Solar Panels, so a day stays short: Energy's breakdown in Resources and in Stats
// has its line, then the programs, then the buildings in content/upkeep_order.json's order, each short one's
// shortfall in its own row and no list under the table; Regolith's has no line. Then with 14 panels: all paid in 3 days.
// Shots: out/604_energy_shortage_order/shots.
import { mkdirSync, readFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const out = resolve(root, 'out/604_energy_shortage_order');
const shots = resolve(out, 'shots');
mkdirSync(shots, { recursive: true });
const ORDER = JSON.parse(readFileSync(resolve(root, 'content/upkeep_order.json'), 'utf8')).flatMap((r) => r.buildings);
const LINE = 'Programs are paid first, then buildings from the top of this list down.';
const BASE = {
  data_center: 7, excavator: 11, ice_extractor: 8, smelter: 3, refinery: 3, fabricator: 4, electrolysis: 4, launch_pad: 3,
  research_lab: 3, arbitrage_engine: 2, fuel_cell: 4, meditation_garden: 4, battery: 3, storage_depot: 6,
};

let failed = 0;
const check = (name, ok, note = '') => {
  if (!ok) failed++;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note ? `: ${note}` : ''}`);
};

const b = await launch({ width: 1600, height: 1000, profileRoot: resolve(out, 'profile'), portBase: 9300 });
const { evaluate } = b;
const d = driver(b, { url: pageUrl('check604'), settle: 500 });
/** The base with `panels` Solar Panels, no energy or propellant, and Cloud Compute on 4 processors. */
const setBase = (panels) =>
  d.editSave(`(g) => {
    const own = { ...${JSON.stringify(BASE)}, solar_panel: ${panels} };
    g.run.buildings = Object.fromEntries(Object.entries(own).sort().map(([id, n]) => [id, { owned: n, active: n, bonus: 0, free: 0, unpaid: 0 }]));
    const r = g.run.resources;
    Object.assign(r, { energy: '0', propellant: '0', ice: '270', regolith: '516', titanium: '260', he3: '200', circuits: '1', processors: '7' });
    g.run.programs[0].processors = 4;
  }`);
/** The rows of the breakdown inside \`sel\`: its source, text, and shortfalls told in it. */
const table = (sel) =>
  evaluate(`(() => {
    const at = document.querySelector(${JSON.stringify(sel)});
    if (!at) return null;
    return {
      rows: [...at.querySelectorAll('tbody tr')].map((t) => ({ source: t.dataset.source ?? t.dataset.testid, text: t.innerText.replace(/\\s+/g, ' ').trim(), short: t.querySelectorAll('[data-short]').length })),
      list: at.querySelectorAll('.breakdown-shorts li').length,
      wide: at.scrollWidth > at.clientWidth + 1,
    };
  })()`);
const inOrder = (name, t) => {
  const at = t.rows.findIndex((x) => x.source === 'pay-order');
  check(`${name}: the line`, at > 0 && t.rows[at].text === LINE, t.rows[at]?.text);
  const users = t.rows.slice(at + 1).map((x) => x.source);
  const programs = users.filter((x) => x.startsWith('program:'));
  const buildings = users.filter((x) => x.startsWith('building:')).map((x) => x.slice(9));
  check(`${name}: programs, then buildings`, programs.length > 0 && users.join() === [...programs, ...buildings.map((x) => `building:${x}`)].join());
  check(`${name}: buildings in the pay order`, buildings.length > 8 && buildings.join() === ORDER.filter((x) => buildings.includes(x)).join(), buildings.join(' '));
  check(`${name}: short ones in their rows, no list`, t.rows.some((x) => x.short) && t.list === 0);
  check(`${name}: fits`, !t.wide);
};
try {
  await d.load();
  await d.cheats();
  await d.namedCheckpoint('act2_start');
  await d.clearModals();
  await d.speed(0);
  await d.writeProgram(0, 'sell cloud compute');
  await setBase(5);
  await d.clearModals();
  await d.heldJump(1);
  await d.clearModals();
  await d.click('tr.res-row[data-res="energy"]', "Energy's row");
  await sleep(200);
  const left = await table('tr.res-breakdown .breakdown');
  for (const x of left.rows) console.log(`     ${x.source}: ${x.text}`);
  inOrder('Resources', left);
  await capture(b, resolve(shots, 'resources.png'));
  await d.panel('stats');
  await sleep(300);
  inOrder('Stats', await table('[data-panel="stats"] .breakdown[data-breakdown="energy"]'));
  await evaluate(`document.querySelector('[data-panel="stats"] .breakdown[data-breakdown="energy"]').scrollIntoView({ block: 'center' })`);
  await capture(b, resolve(shots, 'stats.png'));
  const other = await table('[data-panel="stats"] .breakdown[data-breakdown="regolith"]');
  check('Regolith: no line', !!other && !other.rows.some((x) => x.source === 'pay-order'));
  await setBase(14);
  await d.clearModals();
  await d.heldJump(3);
  const short = await evaluate(`window.hhDebug.view().buildings.filter((x) => x.starved).map((x) => x.id).join(' ')`);
  check('14 panels: every building paid within 3 days', short === '', short);
  check('no page errors', b.errors.length === 0, b.errors.join(' | '));
} catch (e) {
  check('ran to the end', false, String(e?.stack ?? e));
  await capture(b, resolve(shots, 'failed.png'));
} finally {
  await b.close();
}
process.exit(failed ? 1 : 0);
