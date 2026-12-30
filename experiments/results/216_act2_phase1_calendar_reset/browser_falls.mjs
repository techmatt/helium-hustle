// 216's done-when, in the browser: the lower-right autoplayer plays from 1.6's checkpoint
// through three timelines, each ending at the arrival's battle and a fall, the timeline
// summary shown after each, and the forum scene at 2140 on its own. The script only clicks
// through what a player clicks (the battle's Continue, story pages, scenes, summaries) and
// puts the speed back to 200x after each; the autoplayer plays.
//
//   cd web && npm run build && npx vite preview --port 57374 --strictPort
//   HH_URL=http://localhost:57374/ node experiments/results/216_act2_phase1_calendar_reset/browser_falls.mjs
//
// Writes falls.json and 216_*.png beside itself.
import { writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { READY, capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('browser_falls', 'node experiments/results/216_act2_phase1_calendar_reset/browser_falls.mjs');
const FALLS = 3;
const LIMIT_MS = 45 * 60_000;

const b = await launch({ width: 1440, height: 900, emulate: true, profileRoot: resolve(here, '../../../out/216_act2_phase1_calendar_reset/profile') });
const page = driver(b, { url });
const { evaluate } = b;
const shot = (name) => capture(b, resolve(here, '../../../out/216_act2_phase1_calendar_reset', `216_${name}.png`));
const log = [];
const say = (s) => {
  const line = `${new Date().toLocaleTimeString()} ${s}`;
  log.push(line);
  console.log(line);
};
const year = () => evaluate(`document.querySelector('[data-testid="calendar-year"]')?.textContent ?? null`);
const status = () => evaluate(`document.getElementById('day')?.textContent ?? ''`);

try {
  await page.load();
  await page.cheats();
  // 1.6's checkpoint: the skilled player's saved game at the Telescope's quest.
  await page.setValue('#set-quest', 'qdeep_space_telescope');
  await sleep(2000);
  await page.waitFor(READY, 'the checkpoint', 30000);
  await sleep(1000);
  await page.cheats();
  await page.waitFor(`!!document.getElementById('autoplay-toggle')`, 'the autoplayer toolbar', 5000);
  await page.click('#autoplay-toggle', 'autoplay on');
  say(`autoplay ${await evaluate(`document.getElementById('autoplay')?.dataset.on`)} at ${await status()}`);

  const start = Date.now();
  const falls = [];
  const scenes = [];
  let battleShot = 0;
  let forum = null;
  while (falls.length < FALLS && Date.now() - start < LIMIT_MS) {
    const st = await evaluate(`(() => {
      const q = (s) => document.querySelector(s);
      return {
        battle: !!q('[data-testid="arrival-battle"]'),
        battleDone: q('[data-testid="arrival-continue"]') ? !q('[data-testid="arrival-continue"]').disabled : false,
        summary: !!q('[data-testid="timeline-summary"]'),
        scene: q('[data-testid="scene"]')?.dataset.scene ?? null,
        story: q('[data-testid="story-modal"]')?.dataset.quest ?? null,
        runSummary: !!q('[data-testid="continue"]'),
        speed200: q('#speeds button[data-speed="200"]')?.getAttribute('aria-pressed') === 'true',
        has200: !!q('#speeds button[data-speed="200"]'),
      };
    })()`);
    if (st.battle) {
      if (battleShot === falls.length) {
        await sleep(1500);
        await shot(`battle_${falls.length + 1}`);
        battleShot++;
        say(`fall ${falls.length + 1}: the arrival's battle took over at ${await year()}`);
      }
      if (st.battleDone) {
        await shot(`battle_${falls.length + 1}_lost`);
        await page.click('[data-testid="arrival-continue"]', 'battle continue');
      }
    } else if (st.scene) {
      if (!scenes.includes(st.scene)) {
        scenes.push(st.scene);
        const y = await year();
        say(`scene ${st.scene} at ${y ?? 'Act 1'}`);
        if (/forum/.test(st.scene) && !forum) {
          forum = y;
          await shot('forum');
        }
      }
      await page.click('[data-testid="scene"]', 'scene');
    } else if (st.summary) {
      await shot(`timeline_summary_${falls.length + 1}`);
      const text = await evaluate(`document.querySelector('[data-testid="timeline-summary"]').innerText`);
      falls.push({ at: await status(), text });
      say(`fall ${falls.length}: timeline summary shown`);
      await page.click('[data-testid="continue-timeline"]', 'continue timeline');
      if (falls.length === 1) {
        await sleep(500);
        await page.panel('timeline').catch(() => {});
        await sleep(500);
        await shot('timeline_view');
      }
    } else if (st.story) {
      await page.click('[data-testid="story-next"]', 'story next');
    } else if (st.runSummary) {
      await page.click('[data-testid="continue"]', 'run summary continue');
    } else if (st.has200 && !st.speed200) {
      await page.click('#speeds button[data-speed="200"]', '200x');
    }
    await sleep(400);
  }
  const out = { falls, scenes, forum, errors: b.errors, minutes: (Date.now() - start) / 60000, log };
  writeFileSync(resolve(here, 'falls.json'), JSON.stringify(out, null, 2) + '\n');
  say(`done: ${falls.length} falls, forum at ${forum}, ${b.errors.length} page errors`);
} catch (e) {
  say(`failed: ${e}`);
  await shot('failed').catch(() => {});
  writeFileSync(resolve(here, 'falls.json'), JSON.stringify({ failed: String(e), errors: b.errors, log }, null, 2) + '\n');
} finally {
  b.close();
}
