// 234's debug-run check of its Act 2 fixes, against a `vite preview` (HH_URL). Cheats on,
// from 2.1's saved checkpoint (the skilled player's own Act 1, the calendar from 2120):
//   1. the status bar shows the calendar date ("2120, day N");
//   2. Earth Tech's funnel stepped while paused shows its rate at once;
//   3. jumps a year at a time: First Contact's slides show in 2160, the jump stopped there;
//   4. the arrival's eve (the to-arrival cheat): the per-day rates are not all "—";
//   5. a forced retirement on the eve: its run summary first, then the arrival and the fall.
// Shots in out/234_act2_fixes/check/. Run from web/:
//   HH_URL=http://localhost:<port>/ node ../experiments/results/234_act2_fixes/check.mjs
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { READY, capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check');
const out = resolve(here, '../../../out/234_act2_fixes/check');
mkdirSync(out, { recursive: true });
const b = await launch({ width: 1920, height: 1000, profileRoot: resolve(out, 'profile') });
const { evaluate } = b;
const { waitFor, click, setValue, load, cheats } = driver(b, { url, settle: 700, readyMs: 30000 });
const failures = [];
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures.push(what);
};
let n = 0;
const shot = (name) => capture(b, resolve(out, `${String(++n).padStart(2, '0')}-${name}.png`));
const text = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.textContent ?? null`);
const year = () => evaluate(`Number(document.querySelector('[data-testid="calendar-year"]')?.textContent ?? -1)`);
const pause = () => evaluate(`document.querySelector('#speeds button[data-speed="0"]')?.click()`);
/** What holds the screen now. */
const screen = () =>
  evaluate(`(() => {
    const has = (s) => !!document.querySelector(s);
    if (has('[data-testid="summary"]')) return 'run-summary';
    if (has('[data-testid="arrival-continue"]')) return 'arrival';
    if (has('[data-testid="timeline-summary"]')) return 'timeline-summary';
    if (has('[data-testid="scene"]')) return 'scene:' + (document.querySelector('[data-testid="scene"]').textContent ?? '').slice(0, 40);
    if (has('[data-testid="story-modal"]')) return 'story:' + document.querySelector('[data-testid="story-modal"]').dataset.quest;
    return 'game';
  })()`);
/** Clicks through scenes and story pages (not summaries, the arrival or First Contact). */
const clear = async (stop = () => false) => {
  for (let i = 0; i < 60; i++) {
    const s = await screen();
    if (await stop(s)) return s;
    if (s.startsWith('scene')) await click('[data-testid="scene"]');
    else if (s.startsWith('story:')) await click('[data-testid="story-next"]');
    else return s;
    await sleep(250);
  }
  return screen();
};
const contact = (s) => s.startsWith('scene') && s.includes('nobody built');
const rates = () => evaluate(`[...document.querySelectorAll('tr.res-row')].filter((tr) => !['land', 'processors'].includes(tr.dataset.res)).map((tr) => tr.lastElementChild?.textContent ?? '')`);

try {
  await load();
  await clear();
  await cheats();
  await setValue('#set-quest', 'qcountdown');
  await sleep(3000);
  await waitFor(READY, 'the 2.1 checkpoint', 30000);
  await clear();
  await pause();

  // 1. The calendar date in the status bar.
  const day = await text('#day');
  console.log(`status bar: "${day}", calendar strip ${await year()}`);
  check(/^2120, day \d+$/.test(day ?? ''), `the status bar shows the calendar year: "${day}"`);
  await shot('status-bar-2120');

  // 2. Earth Tech's funnel stepped while paused.
  if (await evaluate(`!!document.querySelector('.nav-tile[data-nav="earth_lab"]')`)) {
    await click('.nav-tile[data-nav="earth_lab"]');
    await sleep(400);
    const r0 = await text('[data-testid="et-funnel-rate"]');
    await click('[data-testid="et-funnel-up"]');
    await sleep(300);
    const r1 = await text('[data-testid="et-funnel-rate"]');
    await shot('funnel-up-paused');
    console.log(`funnel paused: "${r0}" -> up "${r1}"`);
    check(r1 !== r0, `a funnel step while paused shows a new rate ("${r0}" -> "${r1}")`);
    await click('[data-testid="et-funnel-down"]');
    await sleep(300);
    await evaluate(`document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape' }))`);
  } else check(false, 'no Earth Tech tile at 2.1');

  // 3. Jumps of 100 days, boredom held at 0 so no retirement's gap carries the calendar
  // past the date (a scout wave in a gap shows when the next run starts): First Contact on
  // its day, in 2160, the jump stopped there.
  let seen = null;
  const stops = [];
  for (let i = 0; i < 300 && !seen; i++) {
    await evaluate(`window.hhDebug.cheat({ kind: 'set_boredom', amount: '0' })`);
    const tick0 = await evaluate('Number(document.getElementById("day").dataset.day)');
    await evaluate('window.hhDebug.jump(100)');
    await sleep(300);
    const ran = (await evaluate('Number(document.getElementById("day").dataset.day)')) - tick0;
    const s = await screen();
    if (s !== 'game') stops.push(`${await year()} ${s.slice(0, 30)} (after ${ran} days)`);
    if (contact(s)) seen = { year: await year(), day: await text('#day'), ran };
    else await clear(contact).then(async (s2) => { if (contact(s2)) seen = { year: await year(), day: await text('#day') }; });
    if (s === 'run-summary') await click('[data-testid="continue"]');
  }
  console.log(`jump stops: ${stops.join('; ')}`);
  console.log(`First Contact: ${JSON.stringify(seen)}`);
  check(seen?.year === 2160 && seen.ran < 100, `First Contact shows in 2160, the 100-day jump stopped on its day (${seen?.year}, "${seen?.day}", after ${seen?.ran} days)`);
  await shot('first-contact');
  await clear();

  // 4. The arrival's eve: the day's rates.
  await pause();
  await evaluate(`window.hhDebug.cheat({ kind: 'to_arrival' })`);
  await sleep(500);
  await clear();
  const eve = await rates();
  const dashes = eve.filter((t) => t.trim() === '—').length;
  console.log(`eve ${await text('#day')}: rates ${JSON.stringify(eve)}`);
  check(eve.length > 0 && dashes === 0, `the arrival's eve shows the day's rates (${dashes} of ${eve.length} "—")`);
  await shot('arrival-eve-rates');

  // 5. A forced retirement on the eve: its summary first, then the arrival and the fall.
  await evaluate(`window.hhDebug.cheat({ kind: 'set_boredom', amount: '1000000' })`);
  await evaluate('window.hhDebug.jump(1)');
  await sleep(800);
  const seq = [await screen()];
  await shot('forced-retirement-summary');
  for (let i = 0; i < 30; i++) {
    const s = await screen();
    if (s === 'game') break;
    if (s === 'run-summary') await click('[data-testid="continue"]');
    else if (s === 'arrival') {
      await waitFor(`!document.querySelector('[data-testid="arrival-continue"]')?.disabled`, 'the battle ends', 120000);
      await shot('after-summary-arrival');
      await click('[data-testid="arrival-continue"]');
    } else if (s === 'timeline-summary') {
      await shot('timeline-summary');
      await click('[data-testid="continue-timeline"]');
    } else if (s.startsWith('scene')) await click('[data-testid="scene"]');
    else await click('[data-testid="story-next"]');
    await sleep(400);
    seq.push(await screen());
  }
  const order = seq.map((s) => s.split(':')[0]);
  console.log(`screens in order: ${order.join(' -> ')}`);
  check(order[0] === 'run-summary' && order.includes('timeline-summary'), `the run summary shows first, the fall after (${order.join(' -> ')})`);
} catch (e) {
  failures.push(String(e?.stack ?? e));
  console.log(`FAIL ${e?.stack ?? e}`);
  await shot('error').catch(() => {});
} finally {
  for (const e of b.errors) console.log(`console: ${e}`);
  b.close();
}
console.log(failures.length ? `${failures.length} failed` : 'all ok');
process.exit(failures.length ? 1 : 0);
