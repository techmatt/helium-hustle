// 613's browser check, against a `vite preview` of this tree's build (from the repo root):
//
//   HH_URL=http://localhost:PORT/ node experiments/results/613_energy_prices_treaty_first_buy_energy/check.mjs
//
// Energy at its cap with the Laser Uplink open and owing energy: before the Power Export Treaty the overflow
// goes to projects; with it, all is sold and the project gets none; with a set rate too, the project is paid
// first. Then Buy Energy's name, and `buy power` as a line that no longer reads.
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const out = resolve(root, 'out/613_energy_prices_treaty_first_buy_energy');
mkdirSync(out, { recursive: true });
let failed = false;
const check = (name, ok, note = '') => {
  if (!ok) failed = true;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note ? `: ${note}` : ''}`);
};
const b = await launch({ width: 1600, height: 1000, emulate: true, profileRoot: resolve(out, 'profile') });
const { evaluate } = b;
const d = driver(b, { url: pageUrl('check613') });

/** What the page says of energy and the Uplink now. */
const read = async () => {
  await d.panel('projects');
  await evaluate(`(() => { const x = [...document.querySelectorAll('[data-panel="projects"] label')].find((l) => /Hide completed/.test(l.textContent))?.querySelector('input'); if (x?.checked) x.click(); })()`);
  if (!(await evaluate(`!!document.querySelector('[data-res-breakdown="energy"]')`))) await evaluate(`document.querySelector('.res-row[data-res="energy"]').click()`);
  await sleep(400);
  return evaluate(`(() => {
    const v = window.hhDebug.view();
    const e = v.resources.find((r) => r.id === 'energy');
    const p = v.projects.find((x) => x.id === 'lunar_laser_uplink');
    const card = (id) => document.querySelector('[data-panel="projects"] .card.project[data-id="' + id + '"]');
    const row = document.querySelector('.res-row[data-res="energy"]');
    const u = card('lunar_laser_uplink');
    return {
      energy: { amount: e.amount, cap: e.cap, per_day: +e.per_day, to_projects: +e.to_projects, sold: +e.sold, overflow: +e.overflow },
      paid: +(p.progress.energy ?? 0), cost: p.costs.energy,
      mark: row.querySelector('.cap-mark')?.textContent ?? null,
      hover: row.querySelector('.capped-rate')?.dataset.tip ?? null,
      breakdown: document.querySelector('[data-res-breakdown="energy"]')?.innerText.replace(/\\s+/g, ' '),
      excess: u?.querySelector('[data-testid="project-excess"]')?.textContent ?? null,
      status: u?.querySelector('[data-testid="project-status"]')?.textContent ?? null,
      uplink: u?.innerText.replace(/\\s+/g, ' '),
      treaty: card('power_exchange')?.innerText.replace(/\\s+/g, ' ') ?? null,
      hint: document.querySelector('[data-testid="projects-excess"]').dataset.tip,
    };
  })()`);
};
const shot = (name) => capture(b, resolve(out, `${name}.png`));

await d.load();
await d.namedCheckpoint('mid_act2');
await d.clearModals();
await d.speed(0);
await d.editSave(`(g) => {
  g.saga.timeline.earth_tech.tracks.space = '300000.000000';
  g.run.buildings.solar_panel = { ...g.run.buildings.solar_panel, owned: 20, active: 20 };
  g.run.resources.energy = '100.000000';
  g.run.programs.forEach((p) => { p.entries = []; });
}`);
await d.clearModals();
await d.jump(2);
await d.clearModals();
// Everything but the Uplink's energy is paid, so its card's time left hangs on energy alone.
await d.editSave(`(g) => { g.career.projects.progress.lunar_laser_uplink = { credits: '6000.000000', circuits: '400.000000' }; }`);
await d.clearModals();
await d.jump(2);
await d.clearModals();

const before = await read();
await shot('no_treaty');
check('no Treaty: overflow goes to projects', before.energy.to_projects > 0 && before.energy.sold === 0, JSON.stringify(before.energy));
check('its mark', /proj/.test(before.mark ?? '') || /cap/.test(before.mark ?? ''), `${before.mark} | ${before.hover}`);
check('the Uplink says so', !!before.excess && /Done in/.test(before.status), `${before.excess} | ${before.status}`);
check('the Uplink costs 8,000 energy and adds 1', before.cost === '8000.000000' && /make 1 more Earth Tech/.test(before.uplink), before.uplink);
check('the hover names no Treaty yet', !/Treaty/.test(before.hint));

await d.editSave(`(g) => { g.career.projects.completions.power_exchange = 1; }`);
await d.clearModals();
const eve = await read();
check('the day it completes: no "Done in" from yesterday\'s excess', !/Done in/.test(eve.status), eve.status);
await d.jump(1);
const paid = (await read()).paid;
await d.jump(1);
const sold = await read();
await shot('treaty');
check('Treaty: all of it is sold, the project gets none', sold.energy.sold > 0 && sold.energy.to_projects === 0 && sold.energy.overflow === 0 && sold.paid === paid, `${JSON.stringify(sold.energy)}, paid ${sold.paid}`);
check('its mark says sold', /sold/.test(sold.mark ?? '') && /sold for credits/.test(sold.hover) && !/projects/.test(sold.hover), `${sold.mark} | ${sold.hover}`);
check('its breakdown names the Treaty and no project', /Power Export Treaty/.test(sold.breakdown) && !/Projects/.test(sold.breakdown.split('Last day').pop()), sold.breakdown);
check('the Uplink shows no excess', sold.excess === null && !/Done in/.test(sold.status), `${sold.excess} | ${sold.status}`);
check('the Treaty\'s card', /before projects get any/.test(sold.treaty ?? ''), sold.treaty);
check('the switch\'s hover', /sells Energy past its cap first/.test(sold.hint), sold.hint);

await evaluate(`window.hhDebug.act?.({ type: 'set_project_rate', project: 'lunar_laser_uplink', resource: 'energy', rate: '20.000000' })`);
if (!(await evaluate(`Number(window.hhDebug.view().projects.find((p) => p.id === 'lunar_laser_uplink').rates.energy ?? 0)`))) {
  // The card's own Max button.
  await evaluate(`[...document.querySelectorAll('.card.project[data-id="lunar_laser_uplink"] button')].find((x) => /Max/.test(x.textContent)).click()`);
}
await sleep(300);
const rate = await evaluate(`Number(window.hhDebug.view().projects.find((p) => p.id === 'lunar_laser_uplink').rates.energy)`);
await d.jump(1);
const rated = await read();
await shot('treaty_rate');
check('a set rate is paid first', Math.abs(rated.paid - sold.paid - rate) < 0.001, `rate ${rate}, paid ${sold.paid} to ${rated.paid}, ${JSON.stringify(rated.energy)}`);
check('the rest is sold', Math.abs(rated.energy.sold - (sold.energy.sold - rate)) < 0.01 && rated.energy.to_projects === 0, `${rated.mark} | ${rated.hover}`);
check('"Done in" counts the rate alone', /Done in/.test(rated.status) && rated.excess === null, `${rated.status}, ${(8000 - rated.paid) / rate} days`);

await d.panel('commands');
// The buys share one card: Buy Energy is picked in its list.
await d.pickCommand('buy_energy');
await sleep(300);
const cmd = await evaluate(`document.querySelector('[data-panel="commands"]')?.innerText.replace(/\\s+/g, ' ') ?? ''`);
const card = await evaluate(`document.querySelector('[data-panel="commands"] .card.command[data-id="buy_energy"]')?.innerText.replace(/\\s+/g, ' ') ?? ''`);
check('Buy Energy on the Commands panel', /Buy energy beamed down/.test(card) && !/Buy Power/i.test(cmd), card);
await d.writeProgram(0, 'buy energy\n');
const entry = await evaluate(`JSON.stringify(window.hhDebug.view().programs[0].entries ?? [])`);
check('`buy energy` reads', /"energy"/.test(entry), entry.slice(0, 200));
await d.writeProgram(0, 'buy power\n');
const said = await evaluate(`document.querySelector('.takeover, [data-takeover]')?.innerText.replace(/\\s+/g, ' ') ?? ''`);
await shot('buy_power_line');
check('`buy power` does not', /can't target/.test(said), said.match(/.{0,60}can't target.{0,120}/)?.[0] ?? said.slice(0, 300));
check('no page errors', b.errors.length === 0, b.errors.join('; '));
await b.close();
console.log(failed ? 'FAILED' : 'PASSED');
process.exit(failed ? 1 : 0);
