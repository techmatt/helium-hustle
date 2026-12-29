// 550's browser check against a `vite preview` (HH_URL), from Act 2's start and Mid-Act 2 (Timeline 4):
//   A. before 2.3 Feed the Yards no Orbital Drydock card; the Aerospace track's order; the Laser Uplink's price;
//   B. after it: the Drydock's card among the timeline's projects, a light ship's price, the credits
//      record's hover, the Shipyard output breakdown with both lines, Rapid Cycling's three effects.
// Run from web/: HH_URL=http://localhost:<port>/ node ../experiments/results/550_growth_without_ceilings/check.mjs
// Output: out/550_growth_without_ceilings/check/. Under a minute.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const out = resolve(dirname(fileURLToPath(import.meta.url)), '../../../out/550_growth_without_ceilings/check');
mkdirSync(out, { recursive: true });
const log = [];
let failures = 0;
const say = (s) => (console.log(s), log.push(s));
const check = (ok, what) => (say(`${ok ? 'ok  ' : 'FAIL'} ${what}`), ok || failures++);

const b = await launch({ width: 1600, height: 950, emulate: true, profileRoot: resolve(out, 'profile'), portBase: 9100 });
const page = driver(b, { url: pageUrl('check'), settle: 700, readyMs: 30000 });
const { evaluate } = b;
const { panel, cheat, clearModals, speed, jump } = page;
const text = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.innerText.replace(/\\s+/g, ' ').trim() ?? null`);
const card = (id) => text(`.project[data-id="${id}"]`);
const project = (id) => evaluate(`window.hhDebug.view().projects.find((p) => p.id === '${id}') ?? null`);
const row = (track) => evaluate(`window.hhDebug.view().earth_tech.tracks.find((t) => t.id === '${track}').upgrades.map((u) => u.row + ' ' + u.id).join(', ')`);
const shot = (name) => capture(b, resolve(out, `${name}.png`));

try {
  await page.load();
  // A
  await page.namedCheckpoint('act2_start');
  await page.autoStory();
  await clearModals();
  await speed(0);
  check((await project('orbital_drydock'))?.unlocked !== true, 'A: the Drydock is not open before 2.3');
  await panel('projects');
  check((await card('orbital_drydock')) === null, 'A: no card for it');

  // B
  await page.namedCheckpoint('mid_act2');
  await page.autoStory();
  await clearModals();
  await speed(0);
  for (const t of ['industry', 'space', 'society', 'fringe']) say(`     ${t}: ${await row(t)}`);
  check((await row('space')).startsWith('1 lunar_laser_uplink_tech') && (await row('space')).includes('6 lava_tube_vaults') && (await row('space')).includes('8 ranger_yards, 9 space_axiom'), 'B: Aerospace: Uplink 1, Vault 6, Ranger 8, Axiom 9');
  for (const u of ['lunar_laser_uplink_tech', 'lava_tube_vaults', 'rapid_cycling_tech', 'ranger_yards', 'space_axiom']) await cheat({ kind: 'earth_tech_row', upgrade: u });
  await jump(1);
  await clearModals();
  await panel('earth_lab');
  await shot('earth-tech');
  const hover = (sel) => evaluate(`(() => { const e = document.querySelector(${JSON.stringify(sel)}); e?.dispatchEvent(new MouseEvent('mouseenter', { bubbles: true })); e?.dispatchEvent(new MouseEvent('mouseover', { bubbles: true })); e?.focus?.(); })()`);
  await hover('[data-node="rapid_cycling_tech"]');
  await sleep(500);
  const rapid = await text('[data-testid="et-card"]');
  check(/20%/.test(rapid ?? '') && /50%|half/i.test(rapid ?? '') && /Mass Driver/.test(rapid ?? ''), `B: Rapid Cycling's card: ${rapid}`);
  await shot('rapid-cycling');

  await panel('projects');
  const dock = await card('orbital_drydock');
  check(dock !== null, `B: the Drydock's card: ${dock}`);
  say(`     Science Institute Grant's card: ${await card('science_institute_grant')}`);
  const tender = await card('ship_tender');
  check(/149[.,]?8|150K|149,850/.test(tender ?? ''), `B: the Tender's card: ${tender}`);
  const uplink = await card('lunar_laser_uplink');
  check(/6,?000|6K/.test(uplink ?? '') && /400/.test(uplink ?? '') && /2,?000|2K/.test(uplink ?? ''), `B: the Uplink's card: ${uplink}`);
  await evaluate(`document.querySelector('.project[data-id="orbital_drydock"]').scrollIntoView({ block: 'center' })`);
  await sleep(300);
  await shot('drydock');

  await panel('timeline');
  const tips = await evaluate(`[...document.querySelectorAll('[data-testid="tl-passes"] [data-tip]')].map((e) => e.innerText + ' :: ' + e.dataset.tip)`);
  check(tips.some((t) => /never levels off/.test(t) && /leave out this bonus itself/.test(t)), `B: the credits record: ${tips.find((t) => /credits/i.test(t))}`);
  await shot('timeline');

  // One copy, paid through the page's own Max button, at a price of 1 credit.
  await cheat({ kind: 'project_costs', project: 'orbital_drydock', costs: { credits: '1', titanium: '1', propellant: '1' } });
  for (const x of ['credits', 'titanium', 'propellant']) await cheat({ kind: 'grant', resource: x, amount: '50' });
  await panel('projects');
  for (let i = 0; i < 3; i++) {
    await evaluate(`[...document.querySelectorAll('.project[data-id="orbital_drydock"] button')].filter((x) => /max/i.test(x.innerText))[${i}]?.click()`);
    await sleep(150);
  }
  await jump(1);
  await clearModals();
  say(`     copies: ${(await project('orbital_drydock')).completions}`);
  await panel('space');
  await sleep(800);
  await evaluate(`document.querySelectorAll('details.space-card-more').forEach((d) => (d.open = true))`);
  await sleep(300);
  const parts = await evaluate(`[...document.querySelectorAll('.space-card')].map((e) => e.innerText.replace(/\\s+/g, ' ')).find((t) => /Shipments:/.test(t)) ?? null`);
  check(/Orbital Drydock/.test(parts ?? '') && /Shipments:/.test(parts ?? ''), `B: the breakdown: ${parts}`);
  await shot('space');
} catch (e) {
  check(false, String(e.stack ?? e).slice(0, 700));
  await shot('error').catch(() => {});
} finally {
  if (b.errors?.length) check(false, `page errors: ${JSON.stringify(b.errors).slice(0, 500)}`);
  b.close();
}
say(failures ? `${failures} failed` : 'all ok');
writeFileSync(resolve(out, 'log.txt'), `${log.join('\n')}\n`);
process.exit(failures ? 1 : 0);
