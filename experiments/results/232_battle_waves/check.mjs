// 232's browser check and screenshots, against a `vite preview` (HH_URL): the arrival's three
// waves on the debug timeline. Cheats on. From 1.6's saved checkpoint, its quest completed (the
// calendar starts in 2120):
//   1. 160 warships (the warships cheat), the calendar to the arrival's eve: wave 1 at one
//      point takes over, is beaten; retiring is refused; the Space screen shows the waves'
//      state and the ships mending.
//   2. A year on, wave 2 (a spread), beaten; a year on, wave 3 down three vectors with the
//      mothership: destroyed, the timeline summary says so, timeline 2 begins.
//   3. Timeline 2: 4 warships to the arrival: wiped out in wave 1, Earth falls.
// Shots (HH_SHOTS, default out/232_battle_waves/shots/), copied to the shared screenshots folder as
// 232_<name>.png. Run from web/: HH_URL=http://localhost:52493/ node ../experiments/results/232_battle_waves/check.mjs
import { copyFileSync, existsSync, mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check');
const out = resolve(here, '../../../out/232_battle_waves');
const shots = process.env.HH_SHOTS ?? resolve(here, '../../../out/232_battle_waves/shots');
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
  if (shared && existsSync(dirname(shared))) copyFileSync(file, `${shared}/232_${name}.png`);
};
const settle = () => sleep(400);
const key = (k) => evaluate(`window.dispatchEvent(new KeyboardEvent('keydown', { key: ${JSON.stringify(k)}, bubbles: true }))`);
const text = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.textContent ?? null`);
const timeline = () => evaluate(`Number((document.querySelector('[data-testid="calendar-strip"]')?.textContent ?? '').match(/Timeline (\\d+)/)?.[1] ?? -1)`);
const cheat = async (c) => {
  const ok = await evaluate(`window.hhDebug.cheat(${JSON.stringify(c)})`);
  if (!ok) console.log(`  ${c.kind} refused: ${JSON.stringify(ok)} notice ${JSON.stringify(await text('#notice'))}`);
  return ok;
};
// Clicks through scenes, story pages and summaries; never the arrival's battle (the steps do).
const clearModals = async () => {
  for (let i = 0; i < 40; i++) {
    if (await exists('[data-testid="arrival-battle"]')) return;
    if (await exists('[data-testid="timeline-summary"]')) await click('[data-testid="continue-timeline"]');
    else if (await exists('[data-testid="scene"]')) await key('Escape');
    else if (await exists('[data-testid="story-next"]')) await click('[data-testid="story-next"]');
    else if (await exists('[data-testid="continue"]')) await click('[data-testid="continue"]');
    else break;
    await settle();
  }
};
// A wave's takeover: a shot mid-battle, then one at its end, then Continue.
const wave = async (name, head, ending) => {
  await clearModals();
  await waitFor(`!!document.querySelector('[data-testid="arrival-battle"]')`, `${name}'s battle`, 15000);
  const h = (await text('[data-testid="arrival-battle"] h2')) ?? '';
  check(head.test(h), `${name}: header ${JSON.stringify(h)}`);
  await sleep(2500);
  await shot(`${name}_fight`);
  await waitFor(`!document.querySelector('[data-testid="arrival-continue"]').disabled`, `${name} ends`, 120000);
  await sleep(600);
  const e = (await text('[data-testid="battle-ending"]')) ?? '';
  check(ending.test(e), `${name}: ending ${JSON.stringify(e.slice(0, 80))}`);
  await shot(`${name}_end`);
  await click('[data-testid="arrival-continue"]');
  await settle();
};
// Boredom held at 0 so no run ends in a jump (a forced retirement would stop it).
const jump = async (days) => {
  await cheat({ kind: 'set_boredom', amount: '0' });
  await evaluate(`window.hhDebug.jump(${days})`);
  await settle();
};
const space = async () => {
  if (!(await exists('[data-testid="space-view"]'))) await click('.nav-tile[data-nav="space"]');
  await waitFor(`!!document.querySelector('[data-testid="space-view"]')`, 'Space', 5000);
  await sleep(600);
};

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

  // 1. The strong debug fleet to the arrival: wave 1, one point. (The timeline begins on the
  // tick after the reveal: a day first.)
  await evaluate(`window.hhDebug.jump(1)`);
  await settle();
  await clearModals();
  check(await cheat({ kind: 'warships', count: 160 }), 'the warships cheat');
  check(await cheat({ kind: 'to_arrival' }), 'the to-arrival cheat');
  await key('Escape');
  await jump(3);
  await wave('wave1', /the swarm arrives/, /Wave 1 beaten/);
  await clearModals();
  await click('.nav-tile[data-nav="retirement"]');
  await settle();
  check(await evaluate(`!!document.querySelector('[data-testid="retire"]')?.disabled`), 'retiring is refused after the arrival');
  await key('Escape');
  await space();
  const arr = (await text('[data-testid="space-arrival"]')) ?? '';
  check(/Wave 1 of 3 beaten/.test(arr) && /wave 2 in/.test(arr), `the Space screen's arrival: ${JSON.stringify(arr.slice(0, 90))}`);
  const fleet = (await text('[data-testid="space-fleet"]')) ?? '';
  check(/mending/.test(fleet), `ships mending: ${JSON.stringify(fleet.slice(0, 60))}`);
  await shot('space_after_wave1');
  await key('Escape');
  await settle();
  await clearModals();

  // 2. Waves 2 and 3, a year apart: the mothership destroyed ends the timeline won.
  await jump(400);
  await wave('wave2', /wave 2/, /Wave 2 beaten/);
  await clearModals();
  await space();
  await shot('space_after_wave2');
  await key('Escape');
  await settle();
  await clearModals();
  await jump(400);
  await wave('wave3', /wave 3/, /Mothership destroyed/);
  for (let i = 0; i < 20 && !(await exists('[data-testid="timeline-summary"]')); i++) {
    if (await exists('[data-testid="scene"]')) await key('Escape');
    else if (await exists('[data-testid="story-next"]')) await click('[data-testid="story-next"]');
    await settle();
  }
  const sum = (await text('[data-testid="timeline-summary"]')) ?? '';
  check(/destroyed the mothership/.test(sum), `the timeline summary: ${JSON.stringify(sum.slice(0, 120))}`);
  await shot('timeline_won');
  await clearModals();
  check((await timeline()) === 2, `timeline 2 began: ${await timeline()}`);

  // 3. Timeline 2: a weak fleet falls in wave 1.
  await clearModals();
  check(await cheat({ kind: 'warships', count: 4 }), 'the warships cheat, timeline 2');
  check(await cheat({ kind: 'to_arrival' }), 'the to-arrival cheat, timeline 2');
  await key('Escape');
  await jump(3);
  await wave('weak', /the swarm arrives/, /Earth falls/);
  await clearModals();
  check((await timeline()) === 3, `the fall: timeline 3 began: ${await timeline()}`);
} catch (e) {
  failures.push(String(e?.stack ?? e));
  console.log(`FAIL ${e?.stack ?? e}`);
  await shot('error').catch(() => {});
} finally {
  await b.close();
}
console.log(failures.length ? `${failures.length} failed` : 'all ok');
process.exit(failures.length ? 1 : 0);
