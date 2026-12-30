// 297's browser check (run from web/: node ../experiments/results/297_paged_fixes/browser.mjs):
// finishing the Telescope keeps the ended run's last day behind Act 1's end pages; Act 2's
// lists (Recent Activity, Stats, Retirement) read calendar dates; the Retirement tile on
// Act 2's day 0. HH_URL: a vite preview.
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { capture, driver, launch, sleep } from '../../../web/scripts/cdp.mjs';

const out = resolve(import.meta.dirname, '../../../out/297_paged_fixes/shots');
mkdirSync(out, { recursive: true });
const u = new URL(process.env.HH_URL);
u.searchParams.set('seed', '1');
const b = await launch({ width: 1280, height: 800, profileRoot: resolve(import.meta.dirname, 'profile') });
const d = driver(b, { url: u.href, settle: 700 });
const { evaluate } = b;
const results = [];
const check = (ok, what) => {
  results.push(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
};
const text = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.textContent ?? null`);
const shot = (name) => capture(b, resolve(out, `${name}.png`));

try {
  await d.load();
  await evaluate('window.__autoStory?.disconnect(); window.__autoStory = null');
  await d.checkpoint('qdeep_space_telescope');
  await d.clearModals();
  await d.speed(0);
  const before = { day: await text('#day'), run: await d.run() };
  check(/^Year \d/.test(before.day ?? '') && before.run === 1, `the Telescope's checkpoint: ${before.day}, run ${before.run}`);
  // The Telescope completes by cheat: the run retires into Act 2 and its pages come up.
  const storyUp = `!!document.querySelector('[data-testid="story-modal"], [data-testid="scene"]')`;
  await d.cheat({ kind: 'complete_quest' });
  await sleep(1500);
  check(await evaluate(storyUp), 'a page up after the Telescope');
  let pages = 0;
  const behind = [];
  for (let i = 0; i < 30; i++) {
    const up = await evaluate(`!!document.querySelector('[data-testid="story-modal"], .story-modal, [data-testid="scene"], .scene-back')`);
    if (!up) break;
    const s = { day: await text('#day'), run: await d.run(), calendar: await evaluate(`!!document.querySelector('[data-testid="calendar-year"]')`) };
    behind.push(`${s.day} (run ${s.run})`);
    if (pages < 6) await shot(`act1-end-page-${pages}`);
    pages++;
    // The next page: the modal's button or the slide's.
    const clicked = await evaluate(`(() => {
      const b = document.querySelector('[data-testid="story-next"], [data-testid="scene-next"], .story-modal button.primary, .modal button.primary, [data-testid="scene"] button');
      if (b) { b.click(); return true; }
      return false;
    })()`);
    if (!clicked) {
      await evaluate(`document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }))`);
    }
    await sleep(500);
  }
  check(pages > 0, `Act 1's end told pages: ${pages}`);
  check(behind.length > 0 && behind.every((x) => /^Year \d/.test(x) && /run 1\)$/.test(x)), `behind every page, the ended run's last day: ${[...new Set(behind)].join(' | ')}`);
  await d.clearModals();
  await d.speed(0);
  const after = { day: await text('#day'), run: await d.run() };
  check(/^2120, day/.test(after.day ?? '') && after.run === 2, `then Act 2: ${after.day}, run ${after.run}`);
  check(await evaluate(`!!document.querySelector('.nav-tile[data-nav="retirement"]')`), 'the Retirement tile on Act 2\'s day 0');
  await shot('act2-day0');
  // A few days on: Recent Activity, Stats and Retirement in calendar dates.
  await d.jump(30);
  await d.clearModals();
  await d.speed(0);
  const lines = await evaluate(`[...document.querySelectorAll('.activity li')].map((l) => l.textContent.trim()).slice(0, 8)`);
  check(lines.length > 0 && lines.every((l) => /^\d{4}, day \d+/.test(l)), `Recent Activity in calendar dates: ${lines.slice(0, 3).join(' | ')}`);
  await d.panel('stats');
  await sleep(300);
  const statsTitle = await evaluate(`(document.querySelector('[data-panel="stats"]').textContent.match(/This run \\(run \\d+, [^)]*\\)/) ?? [null])[0]`);
  check(/\d{4}, day \d+/.test(statsTitle ?? '') && !/Year \d/.test(statsTitle ?? ''), `Stats: ${statsTitle}`);
  const bests = await evaluate(`document.querySelector('[data-panel="stats"]').textContent.includes('(Act 2 runs)')`);
  check(bests, 'Stats\' Career bests read "(Act 2 runs)"');
  await shot('act2-stats');
  await d.panel('retirement');
  await sleep(300);
  const retTitle = await evaluate(`(document.querySelector('[data-panel="retirement"]').textContent.match(/This run \\([^)]*\\)/) ?? [null])[0]`);
  check(/\d{4}, day \d+/.test(retTitle ?? ''), `Retirement: ${retTitle}`);
  await shot('act2-retirement');
  const anyYear = await evaluate(`/Year \\d+, day/.test(document.body.textContent)`);
  check(!anyYear, 'no "Year N, day D" anywhere on the page in Act 2');
} catch (e) {
  check(false, `threw: ${e.stack ?? e}`);
} finally {
  writeFileSync(resolve(import.meta.dirname, 'browser-results.txt'), results.join('\n') + '\n');
  await b.close?.();
  process.exit(results.some((r) => r.startsWith('FAIL')) ? 1 : 0);
}
