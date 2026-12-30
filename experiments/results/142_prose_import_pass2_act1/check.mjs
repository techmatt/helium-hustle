// 142's browser check against a `vite preview` build (HH_URL): in story_acts, replaying
// 1.4 Supply Line's story opens on "Selene's board is pleased with the Helium-3", and once
// Daydreaming is bought the Dream command reads "Let your mind wander." Shots here and in
// the Drive folder.
//   HH_URL=http://localhost:<port>/ node experiments/results/142_prose_import_pass2_act1/check.mjs
import { copyFileSync, mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const url = pageUrl('check');
const here = dirname(fileURLToPath(import.meta.url));
const OUT = 'out/142_prose_import_pass2_act1/browser';
const DRIVE = process.env.HH_SHARED_SHOTS; // 253: opt-in; else shots stay in out/ (docs/rulings/ui.md)
mkdirSync(OUT, { recursive: true });
const b = await launch({ width: 1600, height: 900, profileRoot: resolve(`${OUT}/profile`) });
const { evaluate } = b;
const d = driver(b, { url, settle: 500 });
const { waitFor, click, setValue, load, debugMenu, readStory, speed, panel } = d;
let fails = 0;
const check = (ok, what) => {
  if (!ok) fails++;
  console.log(`${ok ? 'PASS' : 'FAIL'} ${what}`);
};
const shot = async (name) => {
  await sleep(300);
  const file = resolve(here, '../../../out/142_prose_import_pass2_act1', `142_${name}.png`);
  await capture(b, file);
  try {
    if (DRIVE) copyFileSync(file, `${DRIVE}/142_${name}.png`);
  } catch (e) {
    console.log(`no Drive copy: ${e.message}`);
  }
};
const modal = () =>
  evaluate(`(() => {
    const m = document.querySelector('[data-testid="story-modal"]');
    if (!m) return null;
    return { quest: m.dataset.quest, kind: m.dataset.kind, title: m.querySelector('h2')?.textContent,
      text: [...m.querySelectorAll('.story-text')].map((p) => p.textContent).join('\\n\\n') };
  })()`);
try {
  await load(url);
  await readStory();
  await debugMenu();
  await speed(0);
  await setValue('#scenario', 'story_acts');
  await click('#start-scenario');
  await sleep(800);
  await readStory();

  // 1.4 Supply Line: its replay's first page is the intro's first panel.
  await panel('story');
  await sleep(400);
  const beat = '[data-beat="qtrade"]';
  await click(`${beat} [data-testid="story-beat-toggle"]`, 'expand 1.4');
  await sleep(300);
  await click(`${beat} [data-testid="story-replay"]`, "replay 1.4's story");
  await waitFor(`!!document.querySelector('[data-testid="story-modal"]')`, "1.4's replay", 5000);
  const first = await modal();
  await shot('supply_line_intro');
  console.log(JSON.stringify(first, null, 1));
  check(first?.quest === 'qtrade' && first.text.startsWith("Selene's board is pleased with the Helium-3"),
    `1.4 Supply Line's intro opens "Selene's board is pleased with the Helium-3": ${first?.text.slice(0, 60)}`);
  await readStory();

  // Dream: buy Daydreaming, then read Dream's card in Commands.
  await panel('research');
  await click('[data-testid="research-dream_protocols"]', 'buy Daydreaming');
  await sleep(600);
  await readStory();
  await panel('commands');
  await sleep(400);
  const dream = await evaluate(`document.querySelector('[data-panel="commands"] .card.command[data-id="dream"] .desc')?.textContent ?? null`);
  await evaluate(`document.querySelector('[data-panel="commands"] .card.command[data-id="dream"]')?.scrollIntoView({ block: 'center' })`);
  await shot('dream_command');
  check(dream === 'Let your mind wander.', `the Dream command reads "Let your mind wander.": ${JSON.stringify(dream)}`);
  if (b.errors?.length) console.log('page errors:', b.errors);
} finally {
  await b.close();
}
process.exit(fails ? 1 : 0);
