// 139's browser check against a `vite preview` build (HH_URL): completing 1.1 First Light
// opens its completion modal (title marked complete, its conclusion, its Reward line),
// then 1.2 First Shipment's intro as its own modal, ending on its Goal with no Reward line;
// 1.6's completion (Story's Replay in the story_acts scenario: the same pages a live
// completion shows) has no Reward line. Shots in out/139_quest_completion_and_intro_modals/.
//   HH_URL=http://localhost:<port>/ node experiments/results/139_quest_completion_and_intro_modals/shots.mjs
import { copyFileSync, mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const url = pageUrl('check');
const here = dirname(fileURLToPath(import.meta.url));
const OUT = 'out/139_quest_completion_and_intro_modals/helper';
const DRIVE = process.env.HH_SHARED_SHOTS; // 253: opt-in; else shots stay in out/ (docs/rulings/ui.md)
mkdirSync(OUT, { recursive: true });
const b = await launch({ width: 1600, height: 900, profileRoot: resolve(`${OUT}/profile`) });
const { evaluate } = b;
const d = driver(b, { url, settle: 500 });
const { waitFor, exists, click, setValue, load, cheats, debugMenu, grant, readStory, speed, panel } = d;
let fails = 0;
const check = (ok, what) => {
  if (!ok) fails++;
  console.log(`${ok ? 'PASS' : 'FAIL'} ${what}`);
};
const modal = () =>
  evaluate(`(() => {
    const m = document.querySelector('[data-testid="story-modal"]');
    if (!m) return null;
    return { quest: m.dataset.quest, kind: m.dataset.kind, title: m.querySelector('h2').textContent,
      text: [...m.querySelectorAll('.story-text')].map((p) => p.textContent).join('|'),
      mech: [...m.querySelectorAll('.mech-line')].map((l) => l.textContent.trim()),
      button: m.querySelector('[data-testid="story-next"]').textContent };
  })()`);
const shot = async (name) => {
  await sleep(300);
  const file = resolve(here, '../../../out/139_quest_completion_and_intro_modals', `139_${name}.png`);
  await capture(b, file);
  try {
    if (DRIVE) copyFileSync(file, `${DRIVE}/139_${name}.png`);
  } catch (e) {
    console.log(`no Drive copy: ${e.message}`);
  }
};
try {
  await load(url);
  const intro = await readStory();
  check(intro.length >= 1 && intro.every((p) => p.quest === 'qpower_boot_sequence'), `a new game opens 1.1's intro (${intro.length} pages)`);
  await cheats();
  await grant('credits', 500);
  await grant('titanium', 50);
  await panel('buildings');
  await sleep(300);
  await click('[data-testid="buy-solar_panel"]', 'buy a solar panel');
  await speed(1);
  await waitFor(`!!document.querySelector('[data-testid="story-modal"]')`, "1.1's completion", 8000);
  // Read page by page, shooting each modal's last page before turning it.
  const pages = [];
  for (let i = 0; i < 12; i++) {
    const p = await modal();
    if (!p) break;
    pages.push(p);
    // Each modal's last page carries its mechanics: the completion's Reward, the intro's Goal.
    if (p.kind === 'payoff' && p.mech.length > 0) await shot('quest_1_1_completion');
    if (p.kind === 'story' && p.mech.length > 0) await shot('quest_1_2_intro');
    await click('[data-testid="story-next"]', 'story next');
    await sleep(250);
  }
  console.log(JSON.stringify(pages, null, 1));
  const done = pages.filter((p) => p.kind === 'payoff');
  const next = pages.filter((p) => p.kind === 'story');
  check(done.length >= 1 && done.every((p) => p.quest === 'qpower_boot_sequence' && /complete/.test(p.title)), "1.1's completion modal comes first, its title marked complete");
  check(/second array comes online/.test(done[0]?.text ?? ''), "1.1's completion carries its conclusion (the panel moved from 1.2)");
  check((done.at(-1)?.mech ?? []).length === 1 && /^Reward:.*Buy Science.*20 propellant/.test(done.at(-1).mech[0]), `1.1's completion ends on its Reward: ${done.at(-1)?.mech.join(' / ')}`);
  check(next.length >= 1 && next.every((p) => p.quest === 'qfirst_shipment') && pages.indexOf(next[0]) === done.length, "1.2's intro follows as its own modal");
  const end = next.at(-1)?.mech ?? [];
  check(end.length === 1 && /^Goal:.*titanium/.test(end[0]), `1.2's intro ends on its Goal only: ${end.join(' / ')}`);
  check(!next.some((p) => p.mech.some((m) => /^Reward:/.test(m))), "no Reward line anywhere in 1.2's intro");
  check(!/second array/.test(next.map((p) => p.text).join('|')), "1.2's intro no longer opens on 1.1's conclusion");
  check(!(await exists('[data-testid="story-modal"]')), 'Begin closes it');

  // 1.6's completion: Replay its finished beat in Story (story_acts: Acts 1-3 done).
  await debugMenu();
  await speed(0);
  await setValue('#scenario', 'story_acts');
  await click('#start-scenario');
  await sleep(800);
  await readStory();
  await debugMenu().catch(() => {});
  await panel('story');
  await sleep(400);
  const beat = '[data-testid="story-beat-done"][data-beat="qdeep_space_telescope"]';
  await click(`${beat} [data-testid="story-beat-toggle"]`, 'expand 1.6');
  await sleep(300);
  await click(`${beat} [data-testid="story-replay"]`, 'replay 1.6');
  await sleep(300);
  const replay = [];
  for (let i = 0; i < 12; i++) {
    const p = await modal();
    if (!p) break;
    replay.push(p);
    if (p.kind === 'payoff' && p.button !== 'Continue') await shot('quest_1_6_completion');
    await click('[data-testid="story-next"]', 'story next');
    await sleep(250);
  }
  console.log(JSON.stringify(replay.map((p) => [p.kind, p.title, p.mech]), null, 1));
  const c16 = replay.filter((p) => p.kind === 'payoff');
  check(replay[0]?.kind === 'story' && /^Goal:/.test((replay.filter((p) => p.kind === 'story').at(-1)?.mech ?? []).join('|'))
    && (replay.filter((p) => p.kind === 'story').at(-1)?.mech ?? []).length === 1, "1.6's Replay: its intro first, ending on its Goal only");
  check(c16.length >= 1 && c16.every((p) => p.quest === 'qdeep_space_telescope' && /complete/.test(p.title)), "then its completion, title marked complete");
  check(c16.every((p) => !p.mech.some((m) => /^Reward:/.test(m))), "1.6's completion shows no Reward line");
} finally {
  await b.close();
}
process.exit(fails ? 1 : 0);
