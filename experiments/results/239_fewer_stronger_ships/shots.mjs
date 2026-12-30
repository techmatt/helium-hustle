// 239's screenshots, against a `vite preview` (HH_URL): the arrival's three waves on the debug
// timeline with fewer, stronger units (232's check.mjs, trimmed). Cheats on. From 1.6's saved
// checkpoint, its quest completed: HH_SHIPS warships (the warships cheat, every type; default
// 40), the calendar to the arrival; each wave shot mid-fight at a few moments, wave 3's the
// done-when shot. Shots (HH_SHOTS, default out/239_fewer_stronger_ships/shots/), copied to the shared
// screenshots folder as 239_<name>.png.
// Run from web/: HH_URL=http://localhost:49467/ node ../experiments/results/239_fewer_stronger_ships/shots.mjs
import { copyFileSync, existsSync, mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('shots');
const out = resolve(here, '../../../out/239_fewer_stronger_ships');
const shots = process.env.HH_SHOTS ?? resolve(here, '../../../out/239_fewer_stronger_ships/shots');
const shared = process.env.HH_SHARED_SHOTS; // 253: opt-in; else shots stay in out/ (docs/rulings/ui.md)
const ships = Number(process.env.HH_SHIPS ?? 40);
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
  if (shared && existsSync(dirname(shared))) copyFileSync(file, `${shared}/239_${name}.png`);
};
const settle = () => sleep(400);
const key = (k) => evaluate(`window.dispatchEvent(new KeyboardEvent('keydown', { key: ${JSON.stringify(k)}, bubbles: true }))`);
const text = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.textContent ?? null`);
const cheat = (c) => evaluate(`window.hhDebug.cheat(${JSON.stringify(c)})`);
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
// A wave's takeover: shots mid-fight at `at` ms after it opens, then its end, then Continue.
const wave = async (name, at) => {
  await clearModals();
  await waitFor(`!!document.querySelector('[data-testid="arrival-battle"]')`, `${name}'s battle`, 15000);
  let t = 0;
  for (const ms of at) {
    await sleep(ms - t);
    t = ms;
    await shot(`${name}_fight_${(ms / 1000).toFixed(1)}s`);
  }
  await waitFor(`!document.querySelector('[data-testid="arrival-continue"]').disabled`, `${name} ends`, 120000);
  await sleep(600);
  const e = (await text('[data-testid="battle-ending"]')) ?? '';
  console.log(`${name}: ${e.slice(0, 100)}`);
  await shot(`${name}_end`);
  await click('[data-testid="arrival-continue"]');
  await settle();
  return e;
};
const jump = async (days) => {
  await cheat({ kind: 'set_boredom', amount: '0' });
  await evaluate(`window.hhDebug.jump(${days})`);
  await settle();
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
  await evaluate(`window.hhDebug.jump(1)`);
  await settle();
  await clearModals();
  check(await cheat({ kind: 'warships', count: ships }), `the warships cheat (${ships})`);
  check(await cheat({ kind: 'to_arrival' }), 'the to-arrival cheat');
  await key('Escape');
  await jump(3);
  check(/beaten/.test(await wave('wave1', [3000])), 'wave 1 beaten');
  await clearModals();
  await jump(400);
  check(/beaten/.test(await wave('wave2', [3000])), 'wave 2 beaten');
  await clearModals();
  await jump(400);
  await wave('wave3', [2500, 4500, 6500, 9000]);
} catch (e) {
  failures.push(String(e?.stack ?? e));
  console.log(`FAIL ${e?.stack ?? e}`);
  await shot('error').catch(() => {});
} finally {
  await b.close();
}
console.log(failures.length ? `${failures.length} failed` : 'all ok');
process.exit(failures.length ? 1 : 0);
