// 665's browser check against a `vite preview` (HH_URL):
//   A. from "Act 3 start": Chorus Tech's list of sources; Core Reconstruction completes once and is done;
//   B. Fringe's row 11 reached by its cheat gives a core; its look before and after, light and dark;
//   C. the Projects page's ship prices;
//   D. from "Mid-Act 2": the slot is blank and its cheat is refused;
//   E. a Blocks row that names research or a project not met has no card.
// Run from web/: HH_URL=http://localhost:<port>/ node ../experiments/results/665_core_sources_and_ship_prices/check.mjs
// Output: out/665_core_sources_and_ship_prices/check/. About a minute.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const out = resolve(here, '../../../out/665_core_sources_and_ship_prices/check');
mkdirSync(out, { recursive: true });
const log = [];
let failures = 0;
const say = (s) => {
  console.log(s);
  log.push(s);
};
const check = (ok, what) => {
  say(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures++;
};

const b = await launch({ width: 1600, height: 950, emulate: true, profileRoot: resolve(out, 'profile'), portBase: 9300 });
const page = driver(b, { url: pageUrl('check'), settle: 700, readyMs: 30000 });
const { evaluate } = b;
const { clearModals, speed, panel, exists, view } = page;
const shot = (name) => capture(b, resolve(out, `${name}.png`));
const act = (a) => evaluate(`window.hhDebug.act(${JSON.stringify(a)})`);
const cheat = (c) => act({ type: 'cheat', cheat: c });
const free = () => view('v.chorus.free');
const words = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.innerText ?? ''`);
const NODE = '[data-node="fringe_core"]';
const theme = async (t) => {
  await evaluate(`document.documentElement.dataset.theme = ${JSON.stringify(t)}`);
  await sleep(200);
};

try {
  await page.load();
  await page.namedCheckpoint('act3_start');
  await sleep(500);
  await clearModals();
  // A
  await panel('chorus');
  await sleep(300);
  say(await words('[data-testid="chorus-sources"]'));
  await shot('sources-before');
  const n = await free();
  for (const [res, rate] of [['credits', '100000'], ['science', '3000']]) {
    await cheat({ kind: 'grant', resource: res, amount: '200000' });
    const max = await view(`v.projects.find((p) => p.id === 'core_reconstruction').max_rates.${res}`);
    await act({ type: 'set_project_rate', project: 'core_reconstruction', resource: res, rate: Number(max) < Number(rate) ? max : `${rate}.000000` });
  }
  await panel('projects');
  await sleep(300);
  await shot('projects');
  for (let i = 0; i < 40 && (await free()) === n; i++) {
    await cheat({ kind: 'grant', resource: 'credits', amount: '20000' });
    await page.heldJump(100);
    await clearModals();
  }
  await speed(0);
  check((await free()) === n + 1, `Core Reconstruction gave a core: ${n} to ${await free()}`);
  const again = await act({ type: 'set_project_rate', project: 'core_reconstruction', resource: 'credits', rate: '1.000000' });
  check(!again, `it can't be funded again: ${again}`);
  const src = (id) => view(`v.chorus.sources.find((x) => x.id === ${JSON.stringify(id)})`);
  check((await src('core_reconstruction')).done === true, 'listed as done');
  await shot('projects-done');
  // B
  await panel('earth_lab');
  await sleep(400);
  check(await exists(`${NODE}.et-act3`), 'the Fringe node shows, in the Act 3 look');
  await evaluate(`document.querySelector('${NODE}').scrollIntoView({ block: 'center', inline: 'center' })`);
  for (const t of ['light', 'dark']) {
    await theme(t);
    await shot(`node-before-${t}`);
  }
  const m = await free();
  check(await cheat({ kind: 'earth_tech_row', upgrade: 'fringe_core' }), 'the cheat reaches it');
  await sleep(300);
  check((await free()) === m + 1, `row 11 gave a core: ${m} to ${await free()}`);
  await page.hover(`${NODE} .et-nname`).catch(() => {});
  await sleep(300);
  for (const t of ['light', 'dark']) {
    await theme(t);
    await shot(`node-after-${t}`);
  }
  await panel('chorus');
  await sleep(300);
  say(await words('[data-testid="chorus-sources"]'));
  check((await src('fringe_core')).done === true, 'listed as done on Chorus Tech');
  await shot('sources-after');
  // C
  const ships = ['ship_tender', 'ship_hornet', 'ship_cutter', 'ship_dreadnought', 'ship_ranger', 'ship_carrier', 'aegis'];
  const rows = await view(`v.earth_tech.tracks.flatMap((t) => t.upgrades.flatMap((u) => [u.id, ...u.parts.map((p) => p.id)]))`);
  for (const u of rows) await cheat({ kind: 'earth_tech_row', upgrade: u });
  const prices = await view(`v.projects.filter((p) => ${JSON.stringify(ships)}.includes(p.id)).map((p) => [p.id, p.costs])`);
  say(JSON.stringify(prices));
  check(prices.length === ships.length, `every ship is on the page: ${prices.length}`);
  await panel('projects');
  await sleep(300);
  const shown = await evaluate('document.body.innerText');
  for (const x of ['53K', '159K', '298K', '6,000', '2,400', '8,800', '18K', '7,200', '26.4K']) check(shown.includes(`/ ${x}`), `the page says ${x}`);
  await evaluate(`[...document.querySelectorAll('h3, h4, b, strong')].find((e) => e.innerText.includes('AEGIS'))?.scrollIntoView({ block: 'center' })`);
  await sleep(200);
  await shot('ships');
  // D
  await page.namedCheckpoint('mid_act2');
  await sleep(500);
  await clearModals();
  await panel('earth_lab');
  await sleep(400);
  check(!(await exists(NODE)), 'Mid-Act 2: the slot is blank');
  // `names` is every content row's name, met or not.
  check(!(await evaluate('JSON.stringify({ ...window.hhDebug.view(), names: null })')).includes('fringe_core'), 'nor is it in the view');
  check(!(await cheat({ kind: 'earth_tech_row', upgrade: 'fringe_core' })), 'its cheat is refused');
  await shot('mid-act2');
  // E
  const at = await view(`({ r: [v.research.find((x) => x.met), v.research.find((x) => !x.met)], p: [v.projects.find((x) => x.met), v.projects.find((x) => !x.met)] })`);
  const named = [...at.r.map((x) => x && ['research', x]), ...at.p.map((x) => x && ['fund', x])].filter(Boolean);
  await page.writeProgram(0, named.map(([verb, x]) => `${verb} ${x.name.toLowerCase()}`).join('\n'));
  await page.click('[data-testid="mode-blocks"]', 'Blocks');
  await sleep(400);
  const helps = await evaluate(`[...document.querySelectorAll('[data-takeover="programs"] .block-lines li[data-line]')].map((e) => e.getAttribute('data-help'))`);
  for (const [i, [, x]] of named.entries()) check(!!helps[i] === x.met, `Blocks: ${x.name}, ${x.met ? 'met' : 'not met'}: ${helps[i]}`);
  check(named.some(([, x]) => x.met) && named.some(([, x]) => !x.met), 'both kinds seen');
  await shot('blocks');
} catch (e) {
  check(false, String(e?.stack ?? e));
  await shot('failed').catch(() => {});
}
say(`page errors: ${JSON.stringify(b.errors).slice(0, 600)}`);
writeFileSync(resolve(out, 'log.txt'), log.join('\n') + '\n');
await b.close();
process.exit(failures ? 1 : 0);
