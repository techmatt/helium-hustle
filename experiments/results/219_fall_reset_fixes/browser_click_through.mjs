// 219's done-when, in the browser: with the autoplayer's Click through on, the lower-right
// autoplayer plays from 1.6's checkpoint through two falls into timeline 3 without a click.
// The script clicks only to set things up (Cheats, the checkpoint, the checkbox, Autoplay On,
// 200x once); after that it only watches: the saved game's timeline, research and speed, and
// how long any screen holding the clock stays up. A screen up past STUCK_MS (the battle:
// BATTLE_MS, as it plays out first) is a stall.
//
//   cd web && npm run build && npx vite preview --port <port> --strictPort
//   HH_URL=http://localhost:<port>/ node experiments/results/219_fall_reset_fixes/browser_click_through.mjs
//
// Writes click_through.json and 219_*.png beside itself.
import { writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { READY, capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('browser_click_through', 'node experiments/results/219_fall_reset_fixes/browser_click_through.mjs');
const TIMELINE = 3;
const LIMIT_MS = 45 * 60_000;
const STUCK_MS = 15_000;
/** The battle plays out before its Continue presses itself (at 4x, under a minute). */
const BATTLE_MS = 180_000;

const b = await launch({ width: 1440, height: 900, emulate: true, profileRoot: resolve(here, '../../../out/219_fall_reset_fixes/profile') });
const page = driver(b, { url });
const { evaluate } = b;
const shot = (name) => capture(b, resolve(here, '../../../out/219_fall_reset_fixes', `219_${name}.png`));
const log = [];
const say = (s) => {
  const line = `${new Date().toLocaleTimeString()} ${s}`;
  log.push(line);
  console.log(line);
};

/** The saved game (the autosave lands at each retirement and fall, and every few seconds). */
const saved = () =>
  evaluate(`(() => {
    const s = JSON.parse(localStorage.getItem('hh.save') ?? 'null');
    if (!s) return null;
    const g = JSON.parse(s.state);
    return {
      timeline: g.saga?.timeline?.number ?? 0,
      year: document.querySelector('[data-testid="calendar-year"]')?.textContent ?? null,
      run: g.career.run_number,
      researched: [...(g.career.researched ?? [])],
      runResearch: [...(g.run.research ?? [])],
      flags: [...(g.career.flags ?? [])].filter((f) => ['programming', 'fast_speeds', 'fastest_speed', 'electrochemistry'].includes(f)),
      techs: Object.keys(g.saga?.techs ?? {}),
    };
  })()`);
const screen = () =>
  evaluate(`(() => {
    const q = (s) => document.querySelector(s);
    return q('[data-testid="arrival-battle"]') ? 'battle'
      : q('[data-testid="timeline-summary"]') ? 'timeline summary'
      : q('[data-testid="scene"]') ? 'scene ' + q('[data-testid="scene"]').dataset.scene
      : q('[data-testid="story-modal"]') ? 'popup ' + q('[data-testid="story-modal"]').dataset.quest
      : q('[data-testid="summary"]') ? 'run summary'
      : null;
  })()`);

try {
  await page.load();
  await page.cheats();
  await page.setValue('#set-quest', 'qdeep_space_telescope');
  await sleep(2000);
  await page.waitFor(READY, 'the checkpoint', 30000);
  await sleep(1000);
  await page.cheats();
  await page.waitFor(`!!document.getElementById('autoplay-click-through')`, 'the Click through checkbox', 5000);
  const off = await evaluate(`document.getElementById('autoplay-click-through').checked`);
  say(`Click through checked before any click: ${off}`);
  await page.click('#autoplay-click-through', 'click through');
  await page.click('#autoplay-toggle', 'autoplay on');
  await sleep(500);
  if (await evaluate(`!!document.querySelector('#speeds button[data-speed="200"]')`)) await page.click('#speeds button[data-speed="200"]', '200x');
  await sleep(1000);
  await shot('toolbar');
  const first = await saved();
  say(`autoplay ${await evaluate(`document.getElementById('autoplay')?.dataset.on`)}, timeline ${first.timeline}, run ${first.run}`);

  const start = Date.now();
  const screens = {};
  const falls = [];
  let last = first;
  let up = null;
  let since = 0;
  let stuck = null;
  let shotFall = false;
  while (last.timeline < TIMELINE && Date.now() - start < LIMIT_MS) {
    await sleep(250);
    const sc = await screen();
    if (sc !== up) {
      up = sc;
      since = Date.now();
      if (sc) screens[sc.replace(/ .*/, '')] = (screens[sc.replace(/ .*/, '')] ?? 0) + 1;
      if (sc === 'battle' && !shotFall) {
        await sleep(1500);
        await shot('battle_auto');
      }
      if (sc === 'timeline summary' && !shotFall) {
        shotFall = true;
        await shot('timeline_summary_auto');
      }
    } else if (sc && Date.now() - since > (sc === 'battle' ? BATTLE_MS : STUCK_MS)) {
      stuck = sc;
      say(`stalled: ${sc} up for ${(Date.now() - since) / 1000} s`);
      await shot('stalled');
      break;
    }
    const now = await saved();
    if (now && now.timeline > last.timeline) {
      falls.push({ timeline: now.timeline, before: last, after: now });
      say(`fall into timeline ${now.timeline}: researched ${last.researched.length} -> ${now.researched.length} (${now.researched.join(', ') || 'none'}); flags ${now.flags.join(', ')}`);
    }
    if (now) last = now;
  }
  const speed = await evaluate(`document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed ?? null`);
  const out = { reached: last.timeline >= TIMELINE, stuck, screens, falls, speedAtEnd: speed, errors: b.errors, minutes: (Date.now() - start) / 60000, log };
  writeFileSync(resolve(here, 'click_through.json'), JSON.stringify(out, null, 2) + '\n');
  say(`done: timeline ${last.timeline}, screens ${JSON.stringify(screens)}, speed ${speed}x, ${b.errors.length} page errors`);
} catch (e) {
  say(`failed: ${e}`);
  await shot('failed').catch(() => {});
  writeFileSync(resolve(here, 'click_through.json'), JSON.stringify({ failed: String(e), errors: b.errors, log }, null, 2) + '\n');
} finally {
  b.close();
}
