// 307's debug-game check: Act 2 from its checkpoint, land bought (by the Buildings panel's land
// bar, with granted credits) until the land owned passes ATLAS's notice mark, then a day: his
// notice card (the story card `atlas_first`) shows, and his Adversaries card reads the mark.
// Run from web/ against a `vite preview` of a fresh build (checkpoints current):
//   HH_URL=http://localhost:<port>/ node ../experiments/results/307_atlas_notice/atlas_notice_check.mjs
// Its log and screenshots go to out/307_atlas_notice/shots/ (git-ignored).
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { writeFileSync, mkdirSync } from 'node:fs';

const web = resolve(process.cwd());
const { launch, driver, capture, pageUrl, sleep } = await import(pathToFileURL(resolve(web, 'scripts/cdp.mjs')).href);
const out = resolve(web, '../out/307_atlas_notice/shots');
const url = (() => {
  const u = new URL(pageUrl('atlas_notice_check'));
  u.searchParams.set('seed', '0');
  return u.href;
})();
const b = await launch({ width: 1600, height: 900, profileRoot: resolve(web, '../out/307_atlas_notice/profile') });
const d = driver(b, { url, settle: 700 });
const { evaluate } = b;
const log = [];
const note = (s) => {
  console.log(s);
  log.push(s);
};
const shot = async (name) => capture(b, resolve(out, `${name}.png`));
const sceneText = () => d.text('[data-testid="scene"]');
// The land owned and the mark, read from the engine's view (the page's own state).
const land = () => evaluate(`window.__hh?.view?.()?.atlas ?? null`);
try {
  mkdirSync(out, { recursive: true });
  await d.load();
  await d.toAct2();
  note(`in Act 2: ${await d.text('#day')}`);
  note(`land bar before: ${await d.text('[data-testid="land-bar"]')}`);
  await d.grant('credits', 5000000);
  await d.panel('buildings');
  // Buy land well past the mark; the notice lands on the next day's adversary step.
  for (let i = 0; i < 14; i++) {
    await evaluate(`document.querySelector('[data-testid="land-bar"]')?.click()`);
    await sleep(250);
  }
  note(`land bar after 14 buys: ${await d.text('[data-testid="land-bar"]')}`);
  let card = null;
  for (let i = 0; i < 5 && !card; i++) {
    await d.setBoredom(0);
    await d.jump(1);
    for (let k = 0; k < 10; k++) {
      const t = (await sceneText()) ?? '';
      if (/PRIORITY NOTICE|ATLAS/.test(t)) {
        card = t;
        break;
      }
      if (!(await d.exists('[data-testid="scene"], [data-testid="story-modal"], [data-testid="summary"], [data-testid="timeline-summary"]'))) break;
      await d.clearModals({ max: 1 });
    }
  }
  if (!card) throw new Error('no ATLAS notice card');
  note(`notice card at ${await d.text('#day')}: ${card.slice(0, 200)}`);
  await shot('1_notice_card');
  await d.clearModals();
  await d.jump(1);
  await d.clearModals();
  note(`left panel row: ${await d.text('[data-adversary="atlas"]')}`);
  await d.panel('adversaries');
  note(`notice line: ${await d.text('[data-testid="atlas-notice"]')}`);
  note(`card: ${await d.text('[data-testid="adversary-atlas"]')}`);
  await shot('2_atlas_card');
  const lines = await evaluate(`[...document.querySelectorAll('[data-testid="activity-list"] li')].map((l) => l.textContent).filter((t) => /ATLAS/.test(t))`);
  note(`Recent Activity ATLAS lines (${lines.length}):`);
  for (const l of lines) note(`  ${l}`);
  note(`page errors: ${JSON.stringify(b.errors)}`);
  void land;
} catch (e) {
  note(`FAILED: ${e.stack ?? e}`);
  await shot('fail').catch(() => {});
  process.exitCode = 1;
} finally {
  writeFileSync(resolve(out, 'atlas_notice_check.txt'), log.join('\n') + '\n');
  await b.close();
}
