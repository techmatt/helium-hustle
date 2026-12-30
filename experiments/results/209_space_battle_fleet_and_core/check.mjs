// 209's browser check and screenshots, against a `vite preview` (HH_URL):
//   1. Cheats on: the cheats menu's Space battle button opens the build-up; the game runs on.
//   2. The early fleet builds up (a shot mid-build-up), joins (the game pauses), falls on an
//      early wave (shots: the swarm arriving, the fall with the swarm on Earth).
//   3. The Act 2 fleet: built to the arrival, joins, the mothership's wave, the win.
//   4. The view's result equals hh-sim's for the same inputs (HH_PARITY: a JSON file of
//      `hh-sim battle play --json` results this script compares against, if given).
//   5. Close: the game resumes at its speed.
// Shots (HH_SHOTS, default out/209_space_battle_fleet_and_core/shots/). Run from web/:
//   HH_URL=http://localhost:54932/ node ../experiments/results/209_space_battle_fleet_and_core/check.mjs
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check');
const out = resolve(here, '../../../out/209_space_battle_fleet_and_core');
const shots = process.env.HH_SHOTS ?? resolve(here, '../../../out/209_space_battle_fleet_and_core/shots');
const only = process.env.HH_ONLY ?? '';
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
const shot = (name) => capture(b, resolve(shots, `${name}.png`));
const key = (k) => evaluate(`window.dispatchEvent(new KeyboardEvent('keydown', { key: ${JSON.stringify(k)}, bubbles: true }))`);
const text = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.textContent ?? null`);
const gameSpeed = () => evaluate(`document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed ?? null`);
const setNum = (ctl, v) =>
  evaluate(`(() => { const el = document.querySelector('[data-ctl="${ctl}"]'); el.value = ${JSON.stringify(String(v))}; el.dispatchEvent(new Event('change', { bubbles: true })); })()`);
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
const fleetCount = async () => Number(await text('[data-testid="battle-fleet-count"]'));
const results = {};

try {
  await load();
  await sleep(500);
  await clearModals();
  await click('#speeds button[data-speed="1"]');
  const before = await gameSpeed();
  await cheats();
  check(await exists('#open-battle'), 'the cheats menu has the Space battle button');
  await click('#open-battle');
  await waitFor(`!!document.querySelector('[data-testid="battle"]')`, 'the battle view', 3000);
  check((await evaluate(`document.querySelector('[data-testid="battle"]').dataset.phase`)) === 'buildup', 'it opens on the build-up');
  check((await gameSpeed()) !== '0', `the game runs on during the build-up (${await gameSpeed()})`);
  check(await exists('#takeover-pause'), 'the game can be paused during the build-up');

  // 2. The early fleet.
  if (!only || only.includes('early')) {
    await click('[data-preset="early"]');
    await setNum('seed', 1);
    await click('[data-testid="buildup-restart"]');
    await sleep(800);
    const n0 = await fleetCount();
    await sleep(9000);
    const n1 = await fleetCount();
    check(n1 > n0, `the fleet grows as the build-up runs (${n0} → ${n1})`);
    await shot('early_buildup');
    await click('[data-testid="buildup-arrival"]');
    await waitFor(`document.querySelector('[data-testid="battle"]').dataset.phase === 'battle'`, 'the arrival joins the battle', 6000);
    await sleep(300);
    check((await gameSpeed()) === '0', 'the game pauses once battle is joined');
    check(!(await exists('#takeover-pause')), "no game Pause or Resume while the battle freezes the game");
    await waitFor(waveIs(1), 'wave 1', 20000);
    await sleep(2600);
    await shot('early_wave1');
    await speedUp(2);
    await waitFor(waveIs(2), 'wave 2', 60000);
    await speedUp(1);
    await sleep(2500);
    await shot('early_wave2');
    await speedUp(4);
    await waitFor(ending, 'the early fall', 120000);
    await speedUp(1);
    await sleep(5500);
    const fall = await text('[data-testid="battle-ending"]');
    check(/Earth falls/.test(fall) && /Wave [1-3] of 5/.test(fall), `the early fleet falls on an early wave: ${fall}`);
    results.early = (await text('[data-testid="battle-fingerprint"]'))?.replace('result ', '');
    await shot('early_fall');
  }

  // 3. The Act 2 fleet.
  if (!only || only.includes('act2')) {
    await click('[data-testid="battle-back"]').catch(() => {});
    await sleep(500);
    await click('[data-preset="act2"]');
    await setNum('seed', 1);
    await click('[data-testid="buildup-arrival"]');
    await sleep(600);
    const n = await fleetCount();
    check(n >= 25 && n <= 40, `the Act 2 fleet: about 30 ships (${n})`);
    await click('[data-testid="buildup-pause"]');
    await sleep(300);
    await shot('act2_buildup_full');
    await click('[data-testid="battle-join"]');
    await sleep(1500);
    await shot('act2_joined');
    await speedUp(4);
    await waitFor(waveIs(3), 'wave 3', 120000);
    await speedUp(1);
    await sleep(3500);
    await shot('act2_wave3');
    await speedUp(4);
    await waitFor(waveIs(5), 'wave 5', 120000);
    await speedUp(1);
    await sleep(9000);
    await shot('act2_mothership');
    // A ship pointed at: its reach.
    await speedUp(4);
    await waitFor(ending, 'the Act 2 ending', 180000);
    await speedUp(1);
    await sleep(1500);
    const won = await text('[data-testid="battle-ending"]');
    check(/Mothership destroyed/.test(won), `the Act 2 fleet beats the mothership: ${won}`);
    results.act2 = (await text('[data-testid="battle-fingerprint"]'))?.replace('result ', '');
    await shot('act2_win');
  }

  // 4. The same result as hh-sim.
  writeFileSync(resolve(out, 'view_results.json'), JSON.stringify(results, null, 2));
  if (process.env.HH_PARITY) {
    const native = JSON.parse(readFileSync(process.env.HH_PARITY, 'utf8'));
    for (const [k, fp] of Object.entries(results)) check(native[k] === fp, `${k}: the view's result ${fp} = hh-sim's ${native[k]}`);
  }

  // 5. Close: the game resumes.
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
