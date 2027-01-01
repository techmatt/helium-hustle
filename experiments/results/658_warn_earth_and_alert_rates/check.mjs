// 658's browser check, against a `vite preview` (HH_URL), after `npm run build` (~1 min):
//   HH_URL=http://localhost:<port>/ node experiments/results/658_warn_earth_and_alert_rates/check.mjs
// The Act 2 start: Space and Warn Earth are not there before timeline 1's first scout. On to the fall; timeline 2's first
// day, no day played: Space opens, the bar at 0 with nothing raising it, the help card names Warn Earth. A `warn earth`
// program raises the bar and has its line; at a full bar the line says so and its credits stay. A Tender's price.
// Shots: out/<item>/shots.
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const out = resolve(root, 'out/658_warn_earth_and_alert_rates');
const shots = resolve(out, 'shots');
mkdirSync(shots, { recursive: true });

let failed = 0;
const check = (name, ok, note = '') => {
  if (!ok) failed++;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note !== '' ? `: ${note}` : ''}`);
};
const b = await launch({ width: 1600, height: 1000, profileRoot: resolve(out, 'profile') });
const { evaluate } = b;
const d = driver(b, { url: pageUrl('check658'), settle: 500 });
const inner = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.innerText.replace(/\\s+/g, ' ').trim() ?? null`);
const view = (js) => evaluate(`((v) => (${js}))(window.hhDebug.view())`);
const shot = (name) => capture(b, resolve(shots, `${name}.png`));
const SPACE = '.nav-tile[data-nav="space"]';
const warnShown = () => view(`v.commands.some((c) => c.id === 'warn_earth' && c.visible)`);
const credits = () => view(`Number(v.resources.find((r) => r.id === 'credits').amount)`);

try {
  await d.load();
  await d.cheats();
  await d.namedCheckpoint('act2_start');
  await d.clearModals();
  await d.speed(0);
  check('timeline 1, before its first scout: no Space tile, no Warn Earth, no bar', (await view('v.saga.timeline.number')) === 1 && !(await evaluate(`!!document.querySelector('${SPACE}')`)) && !(await warnShown()) && (await view('v.swarm === null')));

  // On to the arrival and the fall, no fleet helping.
  await d.toArrival({});
  for (let i = 0; i < 60 && (await view('v.saga.timeline.number')) === 1; i++) {
    await d.clearModals();
    if ((await view('v.saga.timeline.number')) === 1) await d.heldJump(1);
  }
  await d.clearModals();
  await d.speed(0);
  check("timeline 2's first day", (await view('v.saga.timeline.number')) === 2 && (await view('v.day')) === 0, `${await d.year()}, run day ${await view('v.day')}`);
  await shot('t2_day_0');
  check('Space has its tile, Warn Earth its card', (await evaluate(`!!document.querySelector('${SPACE}')`)) && (await warnShown()));
  await d.panel('space');
  await sleep(600);
  const bar = await inner('[data-testid="space-alert"]');
  check('Space opens and shows the alert bar at 0', /^Alert 0(\.0)?%/.test(bar ?? ''), bar);
  await evaluate(`document.querySelector('[data-testid="space-alert"]').click()`);
  await sleep(300);
  const more = await inner('[data-testid="space-more-concern"]');
  check('its breakdown says nothing raises it', /Nothing raises it now\./.test(more ?? ''), more);
  await shot('t2_space');
  await d.hover('[data-testid="space-more-concern"] .space-card-title *');
  const help = await inner('#help-card');
  check('the help card names Warn Earth', /Warn Earth raises it/.test(help ?? ''), help);
  await shot('t2_help');
  await evaluate(`document.querySelector('[data-testid="space-alert"]').click()`);
  await d.hover('[data-testid="space-alert"]');
  console.log(`     hover: ${await inner('#help-card')}`);
  for (const id of ['production', 'shipyards', 'matchup']) console.log(`     ${id}: ${await inner(`[data-testid="space-card-${id}"]`)}`);
  await d.closeTakeover('space');
  if (await view(`v.nav.some((t) => t.id === 'ideologies' && t.visible)`)) {
    await d.panel('ideologies');
    await sleep(300);
    console.log(`     ideologies: ${await inner('[data-panel="ideologies"]')}`);
    await shot('t2_ideologies');
  }

  // The program.
  await d.writeProgram(0, 'warn earth');
  check('the line is taken', (await view(`v.programs[0].entries.length`)) === 1, await view('JSON.stringify(v.programs[0].entries)'));
  await d.grant('credits', 1000);
  await d.grant('energy', 50);
  const was = await credits();
  await d.heldJump(5);
  await d.clearModals();
  await d.closeTakeover('programs');
  const built = await view(`JSON.stringify(v.swarm.concern_built.map((p) => [p.label, p.amount]))`);
  check('it raises the bar, on its own line', /"Warn Earth"/.test(built) && (await view('Number(v.swarm.concern)')) > 0, `${built}, credits ${was} to ${await credits()}`);
  await d.panel('space');
  await sleep(400);
  await evaluate(`document.querySelector('[data-testid="space-alert"]').click()`);
  await sleep(300);
  const now = await inner('[data-testid="space-more-concern"]');
  check('Space lists it', /What built it so far:.*Warn Earth/.test(now ?? '') && /Warn Earth, the last day/.test(now ?? ''), now);
  await shot('t2_space_warned');
  await d.closeTakeover('space');

  // The bar full: the same line, the same day's other income aside (no building, no upkeep).
  await d.editSave(`(g) => { g.saga.timeline.swarm.concern = '10000.000000'; g.run.buildings = {}; }`);
  await d.speed(0);
  const before = await credits();
  await d.heldJump(1);
  await d.clearModals();
  const after = await credits();
  check('with the bar full, credits do not move', before === after && before > 2, `${before} to ${after}`);
  check('and the line is done', (await view('v.programs[0].outcomes[0]')) === 'done', await view('JSON.stringify(v.programs[0].outcomes)'));
  await d.openText();
  await d.panel('programs');
  if (await evaluate(`!!document.querySelector('[data-testid="mode-blocks"]')`)) await d.click('[data-testid="mode-blocks"]', 'Blocks mode');
  await sleep(300);
  const tipped = await evaluate(`(() => {
    const e = [...document.querySelectorAll('.block-lines [data-tip]')].find((x) => /Alert is full/.test(x.dataset.tip));
    if (e) e.id = 'full-tip';
    return e?.dataset.tip ?? null;
  })()`);
  if (tipped) await d.hover('#full-tip');
  const said = await inner('#help-card');
  check('the line says "Alert is full"', /Alert is full/.test(said ?? ''), said ?? tipped);
  await shot('t2_line_full');
  await d.closeTakeover('programs');

  // The Tender's price.
  check('Tender-class opens (cheat)', await d.cheat({ kind: 'earth_tech_row', upgrade: 'tender_yards' }));
  await d.heldJump(1);
  await d.clearModals();
  await d.heldJump(1);
  await d.clearModals();
  await d.panel('projects');
  await sleep(300);
  const card = await evaluate(`[...document.querySelectorAll('[data-testid="projects-group-ships"] .card.project')].find((c) => /Tender/.test(c.querySelector('h3')?.innerText ?? ''))?.innerText.replace(/\\s+/g, ' ') ?? null`);
  const price = await view(`JSON.stringify(Object.fromEntries(Object.entries(v.projects.find((p) => p.id === 'ship_tender').costs).map(([k, x]) => [k, Number(x)])))`);
  check('a Tender costs 60,000 credits and 6,750 titanium', /\/ 60K/.test(card ?? '') && /\/ 6,750/.test(card ?? '') && price === '{"credits":60000,"titanium":6750}', `${price}; ${card}`);
  await shot('t2_tender');
  check('no page errors', b.errors.length === 0, b.errors.join(' | ').slice(0, 400));
} catch (e) {
  failed++;
  console.log(`FAIL threw: ${e.stack}`);
  await shot('threw').catch(() => {});
} finally {
  await b.close();
}
console.log(`CHECK-END ${failed} failed`);
process.exit(failed ? 1 : 0);
