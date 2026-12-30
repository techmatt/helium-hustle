// 141's browser check against a `vite preview` build (HH_URL): Burnout's popup is both its
// story panels (its `body` is gone), the Effect on the last; 1.a Big Launch's payoff shows on
// its Story card once done (story_acts), after its story. Shots in out/141_prose_dedupe_one_text_per_purpose/.
//   HH_URL=http://localhost:<port>/ node experiments/results/141_prose_dedupe_one_text_per_purpose/check.mjs
import { copyFileSync, mkdirSync, readFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const url = pageUrl('check');
const here = dirname(fileURLToPath(import.meta.url));
const OUT = 'out/141_prose_dedupe_one_text_per_purpose/browser';
const DRIVE = process.env.HH_SHARED_SHOTS; // 253: opt-in; else shots stay in out/ (docs/rulings/ui.md)
mkdirSync(OUT, { recursive: true });
const events = JSON.parse(readFileSync(resolve(here, '../../../content/events.json'), 'utf8'));
const bites = events.find((e) => e.id === 'boredom_bites');
const big = events.find((e) => e.id === 'qbig_launch');
const b = await launch({ width: 1600, height: 900, profileRoot: resolve(`${OUT}/profile`) });
const { evaluate } = b;
const d = driver(b, { url, settle: 500 });
const { waitFor, click, setValue, load, debugMenu, readStory, speed, panel } = d;
let fails = 0;
const check = (ok, what) => {
  if (!ok) fails++;
  console.log(`${ok ? 'PASS' : 'FAIL'} ${what}`);
};
const modal = () =>
  evaluate(`(() => {
    const m = document.querySelector('[data-testid="story-modal"]');
    if (!m) return null;
    return { quest: m.dataset.quest, title: m.querySelector('h2').textContent,
      text: [...m.querySelectorAll('.story-text')].map((p) => p.textContent).join('\\n\\n'),
      mech: [...m.querySelectorAll('.mech-line')].map((l) => l.textContent.trim()) };
  })()`);
const shot = async (name) => {
  await sleep(300);
  const file = resolve(here, '../../../out/141_prose_dedupe_one_text_per_purpose', `141_${name}.png`);
  await capture(b, file);
  try {
    if (DRIVE) copyFileSync(file, `${DRIVE}/141_${name}.png`);
  } catch (e) {
    console.log(`no Drive copy: ${e.message}`);
  }
};
const scenario = async (name) => {
  await debugMenu();
  await speed(0);
  await setValue('#scenario', name);
  await click('#start-scenario');
  await sleep(800);
  await readStory();
  await debugMenu().catch(() => {});
};
try {
  await load(url);
  await readStory();
  // pad_loading: day 190; boredom's phase 2 (Burnout) begins at day 200.
  await scenario('pad_loading');
  await speed(10);
  await waitFor(`document.querySelector('[data-testid="story-modal"]')?.dataset.quest === 'boredom_bites'`, "Burnout's popup", 20000);
  const pages = [];
  for (let i = 0; i < 6; i++) {
    const p = await modal();
    if (!p || p.quest !== 'boredom_bites') break;
    pages.push(p);
    await shot(`burnout_page${pages.length}`);
    await click('[data-testid="story-next"]', 'story next');
    await sleep(250);
  }
  console.log(JSON.stringify(pages, null, 1));
  const panels = bites.story.split(/\n\s*--\s*\n/).map((t) => t.trim());
  check(pages.length === 2 && pages.every((p, i) => p.text === panels[i]), `Burnout's popup is its ${panels.length} story panels (${pages.length} pages)`);
  check(pages.length === 2 && pages[0].mech.length === 0 && /^Effect:.*Boredom starts growing/.test(pages[1].mech.join('|')), `its Effect on the last page only: ${pages.map((p) => p.mech.join('/')).join(' | ')}`);
  check(!('body' in bites), 'boredom_bites has no body');

  // story_acts: the side quests done; 1.a's Story card shows its story, then its payoff.
  await scenario('story_acts');
  await panel('story');
  await sleep(400);
  const card = '[data-testid="story-side"][data-side="qbig_launch"]';
  await click(`${card} [data-testid="story-side-toggle"]`, 'expand 1.a');
  await sleep(300);
  const read = () => evaluate(`(() => {
    const c = document.querySelector('${card}');
    return { text: [...c.querySelectorAll('[data-testid="story-card-panel"]')].map((p) => p.textContent).join('\\n\\n'),
      pager: c.querySelector('[data-testid="story-card-pager"] .muted')?.textContent ?? null,
      mech: [...c.querySelectorAll('.mech-line')].map((l) => l.textContent.trim()) };
  })()`);
  const first = await read();
  await click(`${card} [aria-label="Next panel"]`, '1.a next panel');
  await sleep(250);
  const second = await read();
  await evaluate(`document.querySelector('${card}').scrollIntoView({ block: 'center' })`);
  await shot('side_1a_card_payoff');
  console.log(JSON.stringify([first, second], null, 1));
  check(first.text === big.story && first.pager === '1 / 2', `1.a's card opens on its story (${first.pager})`);
  check(second.text === big.payoff && second.pager === '2 / 2', "then its payoff");
  check(second.mech.some((m) => /^Reward:/.test(m)), `its Reward under it: ${second.mech.join(' / ')}`);
} finally {
  await b.close();
}
process.exit(fails ? 1 : 0);
