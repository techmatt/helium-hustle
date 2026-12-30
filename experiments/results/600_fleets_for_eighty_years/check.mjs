// 600's browser check, against a `vite preview` (HH_URL), from web/ after `npm run build` (~1 min):
//   HH_URL=http://localhost:<port>/ node ../experiments/results/600_fleets_for_eighty_years/check.mjs
// At the Mid-Act 2 checkpoint: a light ship's card at 60% of revision 264's price, the Shipyard output breakdown's
// base and yearly growth, Timeline Tycoon's 600,000. Then a played fall's summary shows the new line. Shots: out/<item>/shots.
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const out = resolve(root, 'out/600_fleets_for_eighty_years');
const shots = resolve(out, 'shots');
mkdirSync(shots, { recursive: true });
let failed = 0;
const check = (name, ok, note = '') => {
  if (!ok) failed++;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}: ${typeof note === 'string' ? note : JSON.stringify(note)}`);
};
const b = await launch({ width: 1600, height: 1000, emulate: true, profileRoot: resolve(out, 'profile') });
const { evaluate } = b;
const d = driver(b, { url: pageUrl('check600') });
const inner = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.innerText.replace(/\\s+/g, ' ').trim() ?? null`);
const shot = (name) => capture(b, resolve(shots, `${name}.png`));

try {
  await d.load();
  await d.setCheats(true);
  await d.namedCheckpoint('mid_act2');
  await d.clearModals();
  await d.setCheats(true);
  await d.speed(0);

  await d.panel('projects');
  await sleep(400);
  const card = await evaluate(`[...document.querySelectorAll('[data-panel="projects"] .project')].map((x) => x.innerText.replace(/\\s+/g, ' ').trim()).find((t) => t.startsWith('Tender')) ?? null`);
  check("a Tender's card: 138K credits and 15.3K titanium on main, 82.6K and 9,180 now", /\/ 82\.6K/.test(card ?? '') && /\/ 9,180\b/.test(card ?? ''), card ?? 'no card');
  const costs = await evaluate(`window.hhDebug.view().projects.find((p) => p.id === 'ship_tender').costs`);
  check("the Tender's exact costs, 60% of 137,700 and 15,300", Number(costs.credits) === 82620 && Number(costs.titanium) === 9180, costs);
  await shot('tender');

  await d.panel('achievements');
  await sleep(400);
  const tycoon = await inner('[data-achievement="billionaire"] .badge-desc');
  check('Timeline Tycoon', tycoon === 'Earn 600,000 credits in a timeline.', tycoon ?? 'no badge');
  await shot('tycoon');

  await d.panel('space');
  await sleep(400);
  await evaluate(`document.querySelector('[data-testid="space-more-production"]').open = true`);
  await sleep(200);
  const yards = await inner('[data-testid="space-more-production"]');
  check('the breakdown names 750', /\b750\b/.test(yards ?? ''), yards ?? 'no breakdown');
  const sw = await evaluate(`((s) => ({ parts: s.production_parts, mults: s.production_mult_parts, growth: s.production_growth_per_year }))(window.hhDebug.view().swarm)`);
  const mult = sw.mults.reduce((a, p) => a * Number(p.value ?? p.factor ?? p.amount), 1);
  check('30 a year times the multipliers', Math.abs(Number(sw.growth) - 30 * mult) < 0.1 * mult, sw);
  // The output runs on the figure kept from the timeline's first day, so a state from before 600 falls short here.
  const year = Number(await inner('#day'));
  const grown = Number(sw.parts.at(-1).amount);
  check(`by ${year} the years added 30 each`, grown >= 30 * (year - 2100) - 0.01 && grown <= 30 * (year - 2099), String(grown));
  await shot('shipyard_output');
  await d.closeTakeover('space');

  await d.namedCheckpoint('act2_start');
  await d.clearModals();
  await d.setCheats(true);
  let fell = null;
  await d.toArrival({ on: async () => {} });
  await d.clearModals({
    on: async (kind) => {
      if (kind !== 'timeline-summary') return;
      fell = await inner('[data-testid="timeline-summary"]');
      await shot('fall');
    },
  });
  check('a fall shows the new line', (fell ?? '').includes('The swarm arrived and Earth fell. Your mind goes back into the past: timeline 2 begins in 2120.'), (fell ?? 'no summary').slice(0, 260));
  check('no page errors', b.errors.length === 0, b.errors);
} catch (e) {
  failed++;
  console.log(`FAIL ${e.stack}`);
  await shot('failed');
}
await b.close();
process.exit(failed ? 1 : 0);
