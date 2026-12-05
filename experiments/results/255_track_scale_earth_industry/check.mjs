// 255's browser check of the Space screen's industry card and shipyards, against a `vite
// preview` (HH_URL). Cheats on. From 2.1's saved checkpoint (2120), one retirement near 2153
// and on to First Contact (250's check.mjs route), then in steps until a keel is building:
//   industry:  the industrial production dropdown shows the base (X), the years' growth since
//              2100, the total and the growth a year (the done-when);
//   shipyards: the sentence lists each open type's own build time; keels' ETAs; stepping on
//              until a small and a big ship build at once, their ETAs (the done-when).
// Shots go to HH_SHOTS (default out/255_track_scale_earth_industry/shots). Run from web/:
//   HH_URL=http://localhost:63617/ node ../experiments/results/255_track_scale_earth_industry/check.mjs
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check255');
const out = resolve(here, '../../../out/255_track_scale_earth_industry');
const shots = process.env.HH_SHOTS ?? resolve(out, 'shots');
mkdirSync(shots, { recursive: true });
const b = await launch({ width: 1920, height: 1080, profileRoot: resolve(out, 'profile') });
const { evaluate } = b;
const { waitFor, exists, click, setValue, load, debugMenu, cheats } = driver(b, { url, settle: 700 });
const settle = () => sleep(350);
const key = (k) => evaluate(`window.dispatchEvent(new KeyboardEvent('keydown', { key: ${JSON.stringify(k)}, bubbles: true }))`);
const text = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.textContent ?? null`);
const year = () => evaluate(`Number(document.querySelector('[data-testid="calendar-year"]')?.textContent ?? -1)`);
const swarm = () => evaluate(`JSON.stringify(window.hhDebug.swarm())`).then((s) => JSON.parse(s ?? 'null'));
const shot = async (name) => {
  await capture(b, resolve(shots, `${name}.png`));
  console.log(`shot ${name}`);
};
const results = [];
const check = (name, ok, note = '') => {
  results.push({ name, ok, note });
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note ? `: ${note}` : ''}`);
};
const clearModals = async (until = () => false) => {
  for (let i = 0; i < 60; i++) {
    if (await until()) return;
    if (await exists('[data-testid="timeline-summary"]')) await click('[data-testid="continue-timeline"]');
    else if (await exists('[data-testid="scene"]')) await key('Escape');
    else if (await exists('[data-testid="story-next"]')) await click('[data-testid="story-next"]');
    else if (await exists('[data-testid="continue"]')) await click('[data-testid="continue"]');
    else break;
    await settle();
  }
};
const jump = async (days) => {
  await evaluate(`window.hhDebug.cheat({ kind: 'set_boredom', amount: '0' })`);
  await evaluate(`window.hhDebug.jump(${days})`);
  await settle();
};
const space = async () => {
  await clearModals();
  if (!(await exists('[data-testid="space-view"]'))) await click('.nav-tile[data-nav="space"]');
  await waitFor(`!!document.querySelector('[data-testid="space-view"]')`, 'Space', 5000);
  await sleep(1200);
};
const closeSpace = async () => {
  if (await exists('[data-testid="space-view"]')) await key('Escape');
  await settle();
};
const BIG = ['carrier', 'dreadnought', 'ark', 'aegis'];

let failed = false;
try {
  await load();
  await settle();
  await clearModals();
  await debugMenu();
  await cheats();
  await setValue('#set-quest', 'qcountdown');
  await sleep(4000);
  await waitFor(`/^(Year \\d|\\d{4}, day \\d)/.test(document.getElementById('day')?.textContent ?? '')`, 'the checkpoint', 20000);
  await clearModals();
  await jump(1);
  await clearModals();
  await evaluate(`document.querySelector('#speeds button[data-speed="0"]')?.click()`);

  const contact = async () => /nobody built/.test((await text('[data-testid="scene"]')) ?? '');
  let retired = false;
  let met = false;
  for (let i = 0; i < 400 && !met; i++) {
    const y = await year();
    if (!retired && y >= 2153) {
      retired = true;
      await click('.nav-tile[data-nav="retirement"]');
      await settle();
      if (await evaluate(`!document.querySelector('[data-testid="retire"]')?.disabled`)) {
        await click('[data-testid="retire"]');
        await settle();
        await click('[data-testid="retire-confirm"]');
        await settle();
        await clearModals();
      }
      continue;
    }
    await jump(y < 2159 ? 200 : 5);
    met = await contact();
    if (!met) await clearModals(contact);
    met = await contact();
  }
  console.log(`First Contact: ${met} in ${await year()}`);
  for (let i = 0; i < 10 && (await exists('[data-testid="scene"]')); i++) {
    await click('[data-testid="scene"]');
    await sleep(900);
  }
  await clearModals();

  let sw = await swarm();
  for (let i = 0; i < 400 && !(sw && sw.building.length > 0); i++) {
    await jump(30);
    await clearModals();
    sw = await swarm();
  }
  check('a keel under construction', !!sw && sw.building.length > 0, sw ? `${sw.building.length} building, ${await year()}` : 'no swarm view');
  await space();
  await evaluate(`document.querySelectorAll('.space-card-more').forEach((d) => { d.open = true; })`);
  await sleep(400);
  const prod = (await text('[data-testid="space-card-production"]')) ?? '';
  check("the industry dropdown shows X (Earth's base)", /Earth's base/.test(prod), prod.slice(0, 300));
  check("the dropdown shows the years' growth since 2100", /years' growth since 2100/.test(prod));
  check('the dropdown shows the growth a year', /grows [0-9.,]+ a year/.test((await text('[data-testid="space-industry-growth"]')) ?? ''), (await text('[data-testid="space-industry-growth"]')) ?? '');
  const yards = (await text('[data-testid="space-card-shipyards"]')) ?? '';
  check('the shipyards sentence lists each type\'s build time', /Each type has its own build time \(.*years\)/.test(yards), yards.slice(0, 200));
  await shot('cards_open');
  await evaluate(`document.querySelectorAll('.space-card-more').forEach((d) => { d.open = false; })`);
  await closeSpace();

  // On until a small and a big ship build at once (a big type opens on Society's Carrier row
  // or later), or the arrival's eve.
  const both = (s) => s && s.building.some((k) => BIG.includes(k.kind)) && s.building.some((k) => !BIG.includes(k.kind));
  sw = await swarm();
  for (let i = 0; i < 300 && !both(sw) && (await year()) < 2199; i++) {
    await jump(30);
    await clearModals();
    sw = await swarm();
  }
  if (both(sw)) {
    const rows = sw.building.map((k) => `${k.kind} ${k.eta_days ?? 'waiting'}d`).join(', ');
    const small = sw.building.find((k) => !BIG.includes(k.kind));
    const big = sw.building.find((k) => BIG.includes(k.kind));
    check('a small and a big keel show different ETAs', small.eta_days !== big.eta_days, rows);
    await space();
    await shot('small_and_big_keels');
    await closeSpace();
  } else {
    // Timeline 1's yards rarely build two at once: the open types' build times instead (a big
    // type's longer than every small one's) and each keel's own ETA.
    console.log(`no small and big keel at once by ${await year()}: open ${JSON.stringify(sw?.open)}`);
    await space();
    const s = (await text('[data-testid="space-card-shipyards"]')) ?? '';
    const times = Object.fromEntries([...s.matchAll(/(Picket|Cutter|Hornet|Tender|Ranger|Carrier|Dreadnought|Ark) ([0-9.]+)/g)].map((m) => [m[1], Number(m[2])]));
    const bigs = ['Carrier', 'Dreadnought', 'Ark'].filter((t) => t in times);
    const smalls = Object.keys(times).filter((t) => !bigs.includes(t));
    check(
      'a big type takes longer than every small one (each keel its own ETA)',
      bigs.length > 0 && smalls.length > 0 && Math.min(...bigs.map((t) => times[t])) > Math.max(...smalls.map((t) => times[t])),
      JSON.stringify(times),
    );
    await shot('shipyards_types');
    await closeSpace();
  }
} catch (e) {
  failed = true;
  console.error(e);
} finally {
  await b.close();
}
const bad = results.filter((r) => !r.ok);
console.log(`\n${results.length - bad.length} of ${results.length} checks passed`);
process.exit(failed || bad.length ? 1 : 0);
