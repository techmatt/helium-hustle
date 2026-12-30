// 225's browser check and screenshots, against a `vite preview` (HH_URL): the swarm's scouts
// on the calendar. Cheats on. From 1.6's saved checkpoint, its quest completed (the calendar
// starts in 2120), the calendar jumped in steps (boredom held at 0) to 2160:
//   1. Timeline 1's first wave: the First Contact slides (draft text), which end on the Space
//      screen (the takeover opens itself).
//   2. Three years on: the Space screen with Earth's first warships hunting the scouts.
//   3. The next wave: its modal (one per wave), then the Space screen again.
//   4. The Adversaries panel's Swarm card.
// Shots (HH_SHOTS, default out/225_scouts_and_intel/shots/), copied to the shared screenshots folder as
// 225_<name>.png. Run from web/: HH_URL=http://localhost:55805/ node ../experiments/results/225_scouts_and_intel/check.mjs
import { copyFileSync, existsSync, mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check');
const out = resolve(here, '../../../out/225_scouts_and_intel');
const shots = process.env.HH_SHOTS ?? resolve(here, '../../../out/225_scouts_and_intel/shots');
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
  if (shared && existsSync(dirname(shared))) copyFileSync(file, `${shared}/225_${name}.png`);
};
const settle = () => sleep(400);
const key = (k) => evaluate(`window.dispatchEvent(new KeyboardEvent('keydown', { key: ${JSON.stringify(k)}, bubbles: true }))`);
const text = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.textContent ?? null`);
const year = () => evaluate(`Number((document.getElementById('day')?.textContent ?? '').match(/Year (\\d+)/)?.[1] ?? -1)`);
const clearModals = async (until = () => false) => {
  for (let i = 0; i < 30; i++) {
    if (await until()) return;
    if (await exists('[data-testid="scene"]')) await key('Escape');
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
const scouts = () => evaluate(`document.querySelectorAll('[data-testid^="space-scout-"]').length`);

try {
  await load();
  await settle();
  await clearModals();
  await debugMenu();
  await cheats();
  const label = await evaluate(`[...document.querySelectorAll('#set-quest option')].find((o) => o.value === 'qdeep_space_telescope')?.textContent ?? ''`);
  check(/checkpoint/.test(label) && !/stale/.test(label), `1.6's checkpoint loads: ${label}`);
  await setValue('#set-quest', 'qdeep_space_telescope');
  await sleep(4000);
  await waitFor(`/^Year \\d/.test(document.getElementById('day')?.textContent ?? '')`, 'the checkpoint', 20000);
  await settle();
  await clearModals();
  await evaluate(`window.hhDebug.cheat({ kind: 'complete_quest' })`);
  await settle();
  await clearModals();
  await evaluate(`document.querySelector('#speeds button[data-speed="0"]')?.click()`);
  check(!(await exists('.nav-tile[data-nav="space"]')), 'no Space tile before the first scout');

  // 1. To 2160: a jump stops short of each year so the wave's day plays as a day of its own.
  // Other beats on the way (the countdown, the forum's year) are cleared.
  const firstContact = async () => /nobody built/.test((await text('[data-testid="scene"]')) ?? '');
  let slides = false;
  for (let i = 0; i < 120 && !slides; i++) {
    await jump(200);
    await clearModals(firstContact);
    slides = await firstContact();
  }
  console.log(`year ${await year()}`);
  check(slides, 'First Contact plays its slides at the first wave');
  check(/Contact|nobody built/i.test((await text('[data-testid="scene"]')) ?? ''), `the slide: ${(await text('[data-testid="scene"]'))?.slice(0, 80)}`);
  await shot('first_contact_slide');
  for (let i = 0; i < 10 && (await exists('[data-testid="scene"]')); i++) {
    await click('[data-testid="scene"]');
    await sleep(900);
  }
  await clearModals(() => exists('[data-testid="space-view"]'));
  await waitFor(`!!document.querySelector('[data-testid="space-view"]')`, 'the Space screen opens after the slides', 5000);
  check(await exists('.nav-tile[data-nav="space"]'), 'the Space tile shows');
  check((await scouts()) >= 1, `scouts on the screen: ${await scouts()}`);
  await shot('space_first_wave');

  // 2. Three years on.
  await key('Escape');
  await jump(3 * 365);
  await clearModals();
  await click('.nav-tile[data-nav="space"]');
  await waitFor(`!!document.querySelector('[data-testid="space-view"]')`, 'Space', 5000);
  const ships = Number(await text('[data-testid="space-fleet-count"]'));
  check(ships > 0, `Earth's warships three years on: ${ships}`);
  await shot('space_hunting');

  // 3. The next wave: its modal.
  await key('Escape');
  let modal = false;
  for (let i = 0; i < 40 && !modal; i++) {
    await jump(60);
    modal = /scout/i.test((await text('[data-testid="story-modal"]')) ?? '');
    if (!modal) await clearModals();
  }
  console.log(`year ${await year()}`);
  check(modal, 'a later wave opens a modal');
  await shot('wave_modal');
  await clearModals();
  await click('.nav-tile[data-nav="space"]');
  await waitFor(`!!document.querySelector('[data-testid="space-view"]')`, 'Space', 5000);
  check(/Rank/.test((await text('[data-testid="space-intel"]')) ?? ''), `intel shown: ${await text('[data-testid="space-intel"]')}`);
  await shot('space_second_wave');

  // 4. The Swarm card.
  await key('Escape');
  await click('.nav-tile[data-nav="adversaries"]');
  await settle();
  check(await exists('[data-testid="adversary-swarm"]'), 'the Swarm card');
  await evaluate(`document.querySelector('[data-testid="adversary-swarm"]')?.scrollIntoView()`);
  await shot('swarm_card');
} catch (e) {
  failures.push(String(e?.stack ?? e));
  console.log(`FAIL ${e?.stack ?? e}`);
  await shot('error').catch(() => {});
} finally {
  await b.close();
}
console.log(failures.length ? `${failures.length} failed` : 'all ok');
process.exit(failures.length ? 1 : 0);
