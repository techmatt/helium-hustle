// 306's debug-game check: Act 2 from its checkpoint, jumps until ATLAS's story card shows,
// then his countdown, Threat Forecasting's forecast and his three actions in Recent Activity.
// Run from web/ against a `vite preview` of a fresh build (checkpoints current):
//   HH_URL=http://localhost:<port>/ node ../experiments/results/306_atlas/atlas_check.mjs
// Its log and screenshots go to out/306_atlas/shots/ (git-ignored).
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { writeFileSync } from 'node:fs';

const web = resolve(process.cwd());
const { launch, driver, capture, pageUrl, sleep } = await import(pathToFileURL(resolve(web, 'scripts/cdp.mjs')).href);
const out = resolve(web, '../out/306_atlas/shots');
const url = (() => {
  const u = new URL(pageUrl('atlas_check'));
  u.searchParams.set('seed', '0');
  return u.href;
})();
const b = await launch({ width: 1600, height: 900, profileRoot: resolve(web, '../out/306_atlas/profile') });
const d = driver(b, { url, settle: 700 });
const { evaluate } = b;
const log = [];
const note = (s) => {
  console.log(s);
  log.push(s);
};
const shot = async (name) => capture(b, resolve(out, `${name}.png`));
const sceneText = () => d.text('[data-testid="scene"]');
try {
  (await import('node:fs')).mkdirSync(out, { recursive: true });
  await d.load();
  await d.toAct2();
  note(`in Act 2: ${await d.text('#day')}`);
  // Jump until his story card shows (his countdown runs out the first time).
  let card = null;
  for (let i = 0; i < 80 && !card; i++) {
    await d.setBoredom(0);
    await d.jump(10);
    for (let k = 0; k < 20; k++) {
      const t = (await sceneText()) ?? '';
      if (/PRIORITY NOTICE|ATLAS/.test(t)) {
        card = t;
        break;
      }
      if (!(await d.exists('[data-testid="scene"], [data-testid="story-modal"], [data-testid="summary"], [data-testid="timeline-summary"]'))) break;
      await d.clearModals({ max: 1 });
    }
  }
  if (!card) throw new Error('no ATLAS story card');
  note(`story card at ${await d.text('#day')}: ${card.slice(0, 160)}`);
  await shot('1_story_card');
  // Click through his slides.
  await d.clearModals();
  await d.jump(1);
  await d.clearModals();
  const row = await d.text('[data-adversary="atlas"]');
  note(`left panel row: ${row}`);
  await d.panel('adversaries');
  note(`card countdown: ${await d.text('[data-testid="atlas-countdown"]')}`);
  note(`forecast before research: ${await d.exists('[data-testid="atlas-forecast"]')}`);
  note(`rate control: ${await d.text('[data-testid="atlas-rate"]')}`);
  await shot('2_atlas_card');
  await d.completeResearch();
  await sleep(500);
  note(`forecast after Threat Forecasting: ${await d.text('[data-testid="atlas-forecast"]')}`);
  await shot('3_forecast');
  // Buy some land, as a player would, so his Attention (and his actions' sizes) rise.
  await d.grant('credits', 1000000);
  await d.panel('buildings');
  for (let i = 0; i < 4; i++) {
    await evaluate(`document.querySelector('.land-bar')?.click()`);
    await sleep(300);
  }
  await d.panel('adversaries');
  note(`after 4 land buys: ${await d.text('[data-testid="adversary-atlas"]')}`);
  // Jump until three actions have landed (or the run ends).
  const acted = () => evaluate(`Number(document.querySelector('[data-testid="adversary-atlas"]')?.dataset.acted ?? -1)`);
  const kinds = () =>
    evaluate(`new Set([...document.querySelectorAll('[data-testid="activity-list"] li')].map((l) => (l.textContent.match(/ATLAS: (Land rush|Grid disruption|Lunar fracking)/) || [])[1]).filter(Boolean)).size`);
  for (let i = 0; i < 300 && ((await acted()) < 3 || (await kinds()) < 3); i++) {
    await d.setBoredom(0);
    await d.jump(10);
    await d.clearModals();
    if (!(await d.exists('[data-panel="adversaries"]'))) await d.panel('adversaries');
  }
  note(`actions landed: ${await acted()} by ${await d.text('#day')}`);
  note(`effects: ${await d.text('[data-testid="atlas-effects"]')}`);
  await shot('4_after_actions');
  const lines = await evaluate(`[...document.querySelectorAll('[data-testid="activity-list"] li')].map((l) => l.textContent).filter((t) => /ATLAS|Land rush|Grid|fracking/i.test(t))`);
  note(`Recent Activity ATLAS lines (${lines.length}):`);
  for (const l of lines) note(`  ${l}`);
  await shot('5_activity');
  note(`page errors: ${JSON.stringify(b.errors)}`);
} catch (e) {
  note(`FAILED: ${e.stack ?? e}`);
  await shot('fail').catch(() => {});
  process.exitCode = 1;
} finally {
  writeFileSync(resolve(out, 'atlas_check.txt'), log.join('\n') + '\n');
  await b.close();
}
