// 319's look check, against a `vite preview` (HH_URL), Cheats on. Two battles:
// 1. the mock (Options → Debug → Cheats → Space battle): the "Act 2 fleet" preset, to the
//    arrival, Join battle; shots through the three waves;
// 2. the game's own arrival: 1.6's checkpoint (Debug's Set current quest), its quest
//    completed (Act 2, timeline 1), HH_SHIPS warships (the warships cheat, default 30), the
//    calendar to the arrival: wave 1 on the Space screen (timeline 1's endless wave, 299).
// Shots go to HH_SHOTS (default out/319_battle_overhaul/shots/, never committed).
// Run from web/: HH_URL=http://localhost:51339/ node ../experiments/results/319_battle_overhaul/shots.mjs
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('shots');
const out = resolve(here, '../../../out/319_battle_overhaul');
const shots = process.env.HH_SHOTS ?? resolve(out, 'shots');
const ships = Number(process.env.HH_SHIPS ?? 30);
const only = process.env.HH_ONLY ?? 'both';
mkdirSync(shots, { recursive: true });
const b = await launch({ width: 1600, height: 900, profileRoot: resolve(out, 'profile') });
const { evaluate } = b;
const { waitFor, exists, click, setValue, load, debugMenu, cheats } = driver(b, { url, settle: 700 });
const failures = [];
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures.push(what);
};
const shot = (name) => capture(b, resolve(shots, `${name}.png`));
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

try {
  await load();
  await settle();
  await clearModals();
  if (only !== 'game') {
    await cheats();
    await click('#open-battle', 'the Space battle mock');
    await waitFor(`!!document.querySelector('[data-testid="battle"]')`, 'the mock', 10000);
    await click('[data-preset="act2"]', 'the Act 2 preset');
    await settle();
    await click('[data-testid="buildup-arrival"]', 'to the arrival');
    await sleep(300);
    // "To the arrival" joins the battle itself; Join only while the build-up still shows.
    if (await exists('[data-testid="battle-join"]')) await click('[data-testid="battle-join"]', 'Join battle');
    await shot('mock_fleet');
    let t = 0;
    for (const ms of [2500, 4500, 6500, 9000, 12000, 16000, 21000, 27000]) {
      await sleep(ms - t);
      t = ms;
      await shot(`mock_${(ms / 1000).toFixed(1)}s`);
      if (await exists('[data-testid="battle-ending"]')) break;
    }
    await waitFor(`!!document.querySelector('[data-testid="battle-ending"]')`, 'the mock ends', 120000);
    await sleep(1500);
    console.log(`mock: ${((await text('[data-testid="battle-ending"]')) ?? '').slice(0, 120)}`);
    await shot('mock_end');
    await key('Escape');
    await settle();
  }
  if (only !== 'mock') {
    await load();
    await settle();
    await clearModals();
    await cheats();
    await setValue('#set-quest', 'qdeep_space_telescope');
    await sleep(4000);
    await waitFor(`/^Year \\d/.test(document.getElementById('day')?.textContent ?? '')`, 'the checkpoint', 20000);
    await settle();
    await clearModals();
    await cheat({ kind: 'complete_quest' });
    await settle();
    await clearModals();
    await evaluate(`document.querySelector('#speeds button[data-speed="0"]')?.click()`);
    await evaluate(`window.hhDebug.jump(1)`);
    await settle();
    await clearModals();
    check(await cheat({ kind: 'warships', count: ships }), `the warships cheat (${ships})`);
    check(await cheat({ kind: 'to_arrival' }), 'the to-arrival cheat');
    await key('Escape');
    await cheat({ kind: 'set_boredom', amount: '0' });
    // A popup (a scene, the arrival's own) refuses the jump: close it and jump again.
    for (let i = 0; i < 6; i++) {
      await clearModals();
      if (await evaluate(`!!document.querySelector('[data-testid="arrival-battle"]')`)) break;
      await evaluate(`window.hhDebug.jump(3)`);
      await settle();
      // Still refused (a popup the page holds but doesn't show): play the day out at 1x.
      if (i >= 2) {
        await evaluate(`document.querySelector('#speeds button[data-speed="1"]')?.click()`);
        await sleep(3000);
      }
    }
    await waitFor(`!!document.querySelector('[data-testid="arrival-battle"]')`, 'the arrival battle', 15000);
    let t = 0;
    for (const ms of [2000, 4000, 6000, 9000, 13000]) {
      await sleep(ms - t);
      t = ms;
      await shot(`game_${(ms / 1000).toFixed(1)}s`);
    }
  }
} catch (e) {
  failures.push(String(e?.stack ?? e));
  console.log(`FAIL ${e?.stack ?? e}`);
  await shot('error').catch(() => {});
} finally {
  await b.close();
}
console.log(failures.length ? `${failures.length} failed` : 'all ok');
process.exit(failures.length ? 1 : 0);
