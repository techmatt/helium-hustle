// 226's browser check and screenshots, against a `vite preview` (HH_URL): Earth concern on
// the Space screen. Cheats on. From 1.6's saved checkpoint, its quest completed (the calendar
// starts in 2120), the calendar jumped in steps (boredom held at 0):
//   1. Timeline 1's first wave (one scout): the bar appears at 10%, the output a tenth of
//      Earth industry, shown beside it.
//   2. A year and a half on: the bar part full, the output risen with it.
//   3. Three years on: the bar full, the output the whole industry.
//   4. On to the arrival: its battle, the fall, the timeline summary clicked through.
//   5. Timeline 2 in 2100: the bar there at 10% before any scout; fifteen years on, warships.
// Shots (HH_SHOTS, default out/226_earth_concern/shots/), copied to the shared screenshots folder as
// 226_<name>.png. Run from web/: HH_URL=http://localhost:57121/ node ../experiments/results/226_earth_concern/check.mjs
import { copyFileSync, existsSync, mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check');
const out = resolve(here, '../../../out/226_earth_concern');
const shots = process.env.HH_SHOTS ?? resolve(here, '../../../out/226_earth_concern/shots');
const shared = process.env.HH_SHARED_SHOTS; // 253: opt-in; else shots stay in out/ (docs/rulings/ui.md)
mkdirSync(shots, { recursive: true });
const b = await launch({ width: 1920, height: 1080, profileRoot: resolve(out, 'profile') });
const { evaluate } = b;
const { waitFor, exists, click, setValue, load, debugMenu, cheats } = driver(b, { url, settle: 700 });
const failures = [];
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures.push(what);
};
const shot = async (name) => {
  const file = resolve(shots, `${name}.png`);
  await capture(b, file);
  if (shared && existsSync(dirname(shared))) copyFileSync(file, `${shared}/226_${name}.png`);
};
const settle = () => sleep(400);
const key = (k) => evaluate(`window.dispatchEvent(new KeyboardEvent('keydown', { key: ${JSON.stringify(k)}, bubbles: true }))`);
const text = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.textContent ?? null`);
// The calendar year and the timeline's number, from the calendar strip.
const year = () => evaluate(`Number(document.querySelector('[data-testid="calendar-year"]')?.textContent ?? -1)`);
const timeline = () => evaluate(`Number((document.querySelector('[data-testid="calendar-strip"]')?.textContent ?? '').match(/Timeline (\\d+)/)?.[1] ?? -1)`);
// Clicks through whatever a player would: scenes, story pages, summaries, the arrival's battle.
const clearModals = async (until = () => false) => {
  for (let i = 0; i < 60; i++) {
    if (await until()) return;
    if (await exists('[data-testid="arrival-continue"]')) {
      await waitFor(`!document.querySelector('[data-testid="arrival-continue"]').disabled`, 'the battle ends', 60000);
      await click('[data-testid="arrival-continue"]');
    } else if (await exists('[data-testid="timeline-summary"]')) await click('[data-testid="continue-timeline"]');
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
  if (!(await exists('[data-testid="space-view"]'))) await click('.nav-tile[data-nav="space"]');
  await waitFor(`!!document.querySelector('[data-testid="space-view"]')`, 'Space', 5000);
};
const concern = async () => {
  const t = (await text('[data-testid="space-concern"]')) ?? '';
  const m = t.match(/\((\d+)%\)/);
  return { pct: m ? Number(m[1]) : -1, text: t };
};
const output = async () => ({
  industry: Number(((await text('[data-testid="space-industry"]')) ?? '').replace(/,/g, '')),
  output: Number(((await text('[data-testid="space-output"]')) ?? '').replace(/,/g, '')),
});

try {
  await load();
  await settle();
  await clearModals();
  await debugMenu();
  await cheats();
  await setValue('#set-quest', 'qdeep_space_telescope');
  await sleep(4000);
  await waitFor(`/^Year \\d/.test(document.getElementById('day')?.textContent ?? '')`, 'the checkpoint', 20000);
  await settle();
  await clearModals();
  await evaluate(`window.hhDebug.cheat({ kind: 'complete_quest' })`);
  await settle();
  await clearModals();
  await evaluate(`document.querySelector('#speeds button[data-speed="0"]')?.click()`);

  // 1. To 2160's first wave: the First Contact slides end on the Space screen.
  const firstContact = async () => /nobody built/.test((await text('[data-testid="scene"]')) ?? '');
  // Big steps to 2159, then a few days at a time, so the slides show on the wave's day.
  // A run ending on its own near 2160 would put the wave in a retirement's gap (shown only
  // after it), so the script retires once from 2153: the next run starts about 2158.
  let slides = false;
  let retired = false;
  for (let i = 0; i < 400 && !slides; i++) {
    const y = await year();
    if (!retired && y >= 2153) {
      retired = true;
      await click('.nav-tile[data-nav="retirement"]');
      await settle();
      const can = await evaluate(`!document.querySelector('[data-testid="retire"]')?.disabled`);
      if (can) {
        await click('[data-testid="retire"]');
        await settle();
        await click('[data-testid="retire-confirm"]');
        await settle();
        await clearModals();
      }
      console.log(`retired at ${y}: ${can}; now ${await year()}`);
      continue;
    }
    await jump(y < 2159 ? 200 : 5);
    await clearModals(firstContact);
    slides = await firstContact();
    if (i % 10 === 0 || slides) console.log(`step ${i}: ${await year()}`);
  }
  check(slides, `First Contact in ${await year()}`);
  for (let i = 0; i < 10 && (await exists('[data-testid="scene"]')); i++) {
    await click('[data-testid="scene"]');
    await sleep(900);
  }
  await clearModals(() => exists('[data-testid="space-view"]'));
  await space();
  const scouts = await evaluate(`document.querySelectorAll('[data-testid^="space-scout-"]').length`);
  check(scouts === 1, `timeline 1's first wave is one scout: ${scouts}`);
  let c = await concern();
  let o = await output();
  // The steps are 5 days, so the bar has had up to 5 days of a scout's growth.
  check(c.pct >= 10 && c.pct <= 11, `the bar appears at 10%: ${c.text}`);
  check(o.output > 0 && o.output <= o.industry * 0.11 + 1, `output about a tenth of industry: ${o.output} of ${o.industry}`);
  await shot('t1_first_scout');

  // 2. A year and a half on.
  await key('Escape');
  await jump(540);
  await clearModals();
  await space();
  c = await concern();
  o = await output();
  check(c.pct > 40 && c.pct < 80, `part full: ${c.text}`);
  check(Math.abs(o.output - (o.industry * c.pct) / 100) <= o.industry / 100 + 1, `output tracks the fill: ${o.output} of ${o.industry} at ${c.pct}%`);
  await shot('t1_filling');

  // 3. Three years after the first scout: full.
  await key('Escape');
  await jump(560);
  await clearModals();
  await space();
  c = await concern();
  o = await output();
  check(c.pct === 100 && o.output === o.industry, `full, the whole industry: ${c.text}; ${o.output} of ${o.industry}`);
  await shot('t1_full');

  // 4. On to the arrival and the fall.
  await key('Escape');
  const t2 = async () => (await timeline()) === 2;
  for (let i = 0; i < 80 && !(await t2()); i++) {
    await jump(365);
    await clearModals(t2);
  }
  await clearModals();
  check(await t2(), `timeline 2 began: ${await year()}`);

  // 5. Timeline 2, 2100: the bar is there at 10% before any scout.
  await space();
  c = await concern();
  o = await output();
  check(c.pct === 10 && o.output > 0, `timeline 2's bar at 10% from the start: ${c.text}; output ${o.output} of ${o.industry}`);
  await shot('t2_start');
  await key('Escape');
  for (let i = 0; i < 40 && (await year()) < 2115; i++) {
    await jump(365);
    await clearModals();
  }
  await space();
  const ships = Number(await text('[data-testid="space-fleet-count"]'));
  check(ships > 0, `Earth builds before any scout: ${ships} ships in ${await year()}`);
  await shot('t2_building');
} catch (e) {
  failures.push(String(e?.stack ?? e));
  console.log(`FAIL ${e?.stack ?? e}`);
  await shot('error').catch(() => {});
} finally {
  await b.close();
}
console.log(failures.length ? `${failures.length} failed` : 'all ok');
process.exit(failures.length ? 1 : 0);
