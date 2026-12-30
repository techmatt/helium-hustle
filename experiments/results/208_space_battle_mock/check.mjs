// 208's browser check and screenshots, against a `vite preview` (HH_URL):
//   1. Cheats on: the cheats menu's Space battle button opens the battle; the game pauses.
//   2. Default forces (seed 1): a shot mid-battle, then the fall on an early wave.
//   3. Strong forces: the mothership's wave (a shot), then the win.
//   4. Close: the game resumes at its speed.
// Shots (HH_SHOTS, default out/208_space_battle_mock/shots/).
// Run from web/: HH_URL=http://localhost:60509/ node ../experiments/results/208_space_battle_mock/check.mjs
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check');
const out = resolve(here, '../../../out/208_space_battle_mock');
const shots = process.env.HH_SHOTS ?? resolve(here, '../../../out/208_space_battle_mock/shots');
mkdirSync(shots, { recursive: true });
const width = Number(process.env.HH_W ?? 1920);
const height = Number(process.env.HH_H ?? 1080);
const b = await launch({ width, height, profileRoot: resolve(out, 'profile') });
const { evaluate } = b;
const { waitFor, exists, click, load, cheats } = driver(b, { url, settle: 700 });
const failures = [];
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures.push(what);
};
const suffix = process.env.HH_SUFFIX ?? '';
const shot = (name) => capture(b, resolve(shots, `${name}${suffix}.png`));
const key = (k) => evaluate(`window.dispatchEvent(new KeyboardEvent('keydown', { key: ${JSON.stringify(k)}, bubbles: true }))`);
const text = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.textContent ?? null`);
const gameSpeed = () => evaluate(`document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed ?? null`);
const clearModals = async () => {
  for (let i = 0; i < 20; i++) {
    if (await exists('[data-testid="scene"]')) await key('Escape');
    else if (await exists('[data-testid="story-next"]')) await click('[data-testid="story-next"]');
    else break;
    await sleep(400);
  }
};
const waveIs = (n) => `(document.querySelector('[data-testid="battle-wave"]')?.textContent ?? '').startsWith('Wave ${n} ')`;
const ending = `!!document.querySelector('[data-testid="battle-ending"]')`;
const speedUp = (n) => click(`[data-battle-speed="${n}"]`);

try {
  await load();
  await sleep(500);
  await clearModals();
  const before = await gameSpeed();
  await cheats();
  check(await exists('#open-battle'), 'the cheats menu has the Space battle button');
  await click('#open-battle');
  await waitFor(`!!document.querySelector('[data-testid="battle"]')`, 'the battle view', 3000);
  check(/MOCK/.test(await text('.takeover-head h2')), 'the title is tagged MOCK');
  check((await gameSpeed()) === '0', `the game pauses while the battle is open (was ${before})`);
  await click('#speeds button[data-speed="1"]');
  await sleep(300);
  await key(' ');
  await sleep(300);
  check((await gameSpeed()) === '0', 'neither a speed button nor Space resumes the game while the battle is open');

  // 2. Default forces, seed 1.
  await click('[data-preset="default"]');
  await waitFor(waveIs(2), 'wave 2', 40000);
  await sleep(3500);
  const units = await evaluate(`document.querySelectorAll('.bt-unit').length`);
  check(units > 30, `units on the field mid-wave 2: ${units}`);
  await shot('default_wave2');
  // Paused, the Moon's reach outlined under the pointer.
  await click('[data-testid="battle-pause"]');
  // The Moon's own enter event: a real pointer would land on a drone over it.
  await evaluate(`document.querySelector('.bt-unit[data-kind="moon"]')?.dispatchEvent(new MouseEvent('mouseenter'))`);
  await sleep(400);
  check(await exists('[data-testid="battle-reach"]'), 'pointing at the Moon outlines its reach');
  check(/Moon base/.test(await text('[data-testid="battle-hover"]')), `the hover line: ${await text('[data-testid="battle-hover"]')}`);
  await shot('default_moon_reach');
  await evaluate(`document.querySelector('.bt-unit[data-kind="moon"]')?.dispatchEvent(new MouseEvent('mouseleave'))`);
  await click('[data-testid="battle-pause"]');
  await speedUp(4);
  await waitFor(ending, 'the default fall', 90000);
  await sleep(1000);
  const fall = await text('[data-testid="battle-ending"]');
  check(/Earth falls/.test(fall) && /Reached wave [1-3] of 5/.test(fall), `the default forces fall on an early wave: ${fall}`);
  await shot('default_fall');
  // The same battle with split fire, for comparison.
  await click('[data-fire="split"]');
  await speedUp(4);
  await waitFor(ending, 'the split-fire fall', 90000);
  await sleep(1000);
  check(/Earth falls/.test(await text('[data-testid="battle-ending"]')), `split fire: ${await text('[data-testid="battle-ending"]')}`);
  await shot('split_fall');
  await click('[data-fire="focus"]');

  // 3. Strong forces: the mothership's wave, then the win.
  await click('[data-preset="strong"]');
  await speedUp(4);
  await waitFor(waveIs(4), 'wave 4', 120000);
  await speedUp(1);
  await sleep(1200);
  check(await exists('[data-testid="battle-arrival"]'), 'a wave arrives under its banner');
  await shot('strong_wave4_arrival');
  await speedUp(4);
  await waitFor(waveIs(5), 'wave 5', 120000);
  await speedUp(1);
  await sleep(6000);
  check(await exists('.bt-unit[data-kind="mothership"]'), 'the mothership is on the field in wave 5');
  check(await exists('[data-testid="battle-crowd"]'), 'a crowded cell shows its count');
  await shot('strong_mothership');
  await speedUp(4);
  await waitFor(ending, 'the strong ending', 120000);
  await sleep(1000);
  const won = await text('[data-testid="battle-ending"]');
  check(/Mothership destroyed/.test(won), `strong forces beat the mothership: ${won}`);
  await shot('strong_win');

  // 4. Close: the game resumes.
  await key('Escape');
  await sleep(500);
  check(!(await exists('[data-testid="battle"]')), 'Esc closes the battle');
  check((await gameSpeed()) === before, `the game resumes at its speed (${await gameSpeed()})`);
} catch (e) {
  failures.push(String(e));
  console.log('FAIL', e);
} finally {
  if (b.errors?.length) console.log('page errors:', b.errors);
  await b.close();
}
console.log(failures.length ? `${failures.length} failed` : 'all ok');
process.exit(failures.length ? 1 : 0);
