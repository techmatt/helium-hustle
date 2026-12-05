// 249's browser check against a `vite preview` (HH_URL): the bottom bar's calendar line
// before the reveal and in Act 2 (2.1's checkpoint), no calendar strip in the left column,
// the autoplayer's Player and Ideology in Options' Autoplayer section (not the bar), and the
// Projects intro. Shots to out/ (the executor's own check).
// Run from web/: HH_URL=http://localhost:PORT/ node ../experiments/results/249_ui_text_pass_and_stalled_player/check.mjs
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check');
const out = resolve(here, '../../../out/249_ui_text_pass_and_stalled_player');
mkdirSync(out, { recursive: true });
const b = await launch({ width: 1280, height: 800, profileRoot: resolve(out, 'profile') });
const { evaluate } = b;
const { waitFor, exists, click, setValue, load, debugMenu, cheats, panel } = driver(b, { url, settle: 700 });
const failures = [];
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures.push(what);
};
const text = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.textContent ?? null`);
const key = (k) => evaluate(`window.dispatchEvent(new KeyboardEvent('keydown', { key: ${JSON.stringify(k)}, bubbles: true }))`);
const settle = () => sleep(400);
const clearModals = async () => {
  for (let i = 0; i < 40; i++) {
    if (await exists('[data-testid="scene"]')) await key('Escape');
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
  const before = await text('.status-when');
  console.log(`before the reveal: ${before}`);
  check(/^Year \d+, day \d+ · Run \d+$/.test(before ?? ''), 'before the reveal: date and run only');
  check(!(await exists('.calendar-strip')) && !(await exists('.col-left [data-testid="calendar-strip"]')), 'no calendar strip in the left column');
  await debugMenu();
  await cheats();
  check(!(await exists('.status #autoplay-player')) && !(await exists('.status #autoplay-ideology')), 'the bottom bar has no Player or Ideology select');
  check(await exists('.status #autoplay-toggle') && (await exists('.status #autoplay-click-through')), 'the bottom bar keeps On/Off and Click through');
  check(await exists('[data-testid="autoplayer"] #autoplay-player') && (await exists('[data-testid="autoplayer"] #autoplay-ideology')), "Options' Autoplayer section has Player and Ideology");
  await capture(b, resolve(out, 'options_autoplayer.png'));
  await setValue('#set-quest', 'qcountdown');
  await sleep(4000);
  await waitFor(`!!document.querySelector('[data-testid="calendar-strip"]')`, 'the calendar', 30000);
  await settle();
  await clearModals();
  await evaluate(`document.querySelector('#speeds button[data-speed="0"]')?.click()`);
  const after = await text('.status-when');
  console.log(`Act 2: ${after}`);
  check(/^Timeline 1 · \d{4}, day \d+ · Run \d+ · \d+(\.\d)? years until arrival$/.test(after ?? ''), 'Act 2: one line, timeline, date, run and years until arrival');
  const year = await evaluate(`Number(document.querySelector('[data-testid="calendar-year"]')?.textContent ?? -1)`);
  check(year >= 2120 && year < 2200, `calendar-year reads the year alone (${year})`);
  await capture(b, resolve(out, 'bottom_bar_act2.png'));
  await panel('projects');
  const intro = await text('[data-panel="projects"] p.muted');
  console.log(`Projects intro: ${intro}`);
  check(/carry across retirements/.test(intro ?? ''), 'the Projects intro is the new text');
} finally {
  await b.close();
}
if (failures.length) {
  console.log(`${failures.length} failed`);
  process.exit(1);
}
console.log('all ok');
