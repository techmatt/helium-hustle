// 363's browser check of its rules gaps, against a `vite preview` (HH_URL). Cheats on.
//   A. (fix 2) scenario fumes_jump: pause, sell the four Recreation Domes, play a day: the
//      cap retires the run that day, and its run summary shows Running on Fumes above the
//      forced retirement's line.
//   B. (fix 3, fix 5) from 2.1's saved checkpoint, the arrival's eve (the to_arrival cheat),
//      boredom set to the cap, a day: the forced retirement's run summary shows first, then
//      the arrival and the fall; the First Fall scene's slides are read for the new wording.
// Shots in out/363_rules_gaps_fixes/check/. Run from web/:
//   HH_URL=http://localhost:<port>/ node ../experiments/results/363_rules_gaps_fixes/check.mjs
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { READY, capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check');
const out = resolve(here, '../../../out/363_rules_gaps_fixes/check');
mkdirSync(out, { recursive: true });
const b = await launch({ width: 1920, height: 1000, profileRoot: resolve(out, 'profile') });
const { evaluate } = b;
const { waitFor, click, setValue, load, cheats, debugMenu, panel } = driver(b, { url, settle: 700, readyMs: 30000 });
const failures = [];
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures.push(what);
};
let n = 0;
const shot = (name) => capture(b, resolve(out, `${String(++n).padStart(2, '0')}-${name}.png`));
const text = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.textContent ?? null`);
const pause = () => evaluate(`document.querySelector('#speeds button[data-speed="0"]')?.click()`);
const screen = () =>
  evaluate(`(() => {
    const has = (s) => !!document.querySelector(s);
    if (has('[data-testid="summary"]')) return 'run-summary';
    if (has('[data-testid="arrival-continue"]')) return 'arrival';
    if (has('[data-testid="timeline-summary"]')) return 'timeline-summary';
    if (has('[data-testid="scene"]')) return 'scene:' + (document.querySelector('[data-testid="scene"]').textContent ?? '');
    if (has('[data-testid="story-modal"]')) return 'story:' + document.querySelector('[data-testid="story-modal"]').dataset.quest;
    return 'game';
  })()`);
const clear = async () => {
  for (let i = 0; i < 60; i++) {
    const s = await screen();
    if (s.startsWith('scene')) await click('[data-testid="scene"]');
    else if (s.startsWith('story:')) await click('[data-testid="story-next"]');
    else return s;
    await sleep(250);
  }
  return screen();
};

try {
  await load();
  await clear();
  await cheats();

  // A. Running on Fumes and the cap on one day.
  await debugMenu();
  await pause();
  await setValue('#scenario', 'fumes_jump');
  await click('#start-scenario');
  await sleep(1500);
  await clear();
  await pause();
  const run0 = await text('#run');
  await panel('buildings');
  for (let i = 0; i < 4; i++) {
    await click('[data-id="recreation_dome"] button.sell');
    await sleep(300);
  }
  await evaluate('window.hhDebug.jump(1)');
  await sleep(1000);
  const sA = await screen();
  const warn = await text('[data-testid="summary-warning"]');
  const why = await text('[data-testid="summary-why"]');
  await shot('fumes-run-summary');
  console.log(`A: ${sA}; warning "${warn}"; why "${why}" (run before: ${run0})`);
  check(sA === 'run-summary', 'the cap retired the run that day: its run summary is up');
  check((warn ?? '').startsWith('Running on Fumes.'), `the summary shows Running on Fumes ("${(warn ?? '').slice(0, 60)}")`);
  check(/boredom/i.test(why ?? ''), `the summary names the cause ("${why}")`);
  await click('[data-testid="continue"]');
  await sleep(500);
  await clear();

  // B. A forced retirement on the arrival's eve, then the fall.
  await cheats();
  await setValue('#set-quest', 'qcountdown');
  await sleep(3000);
  await waitFor(READY, 'the 2.1 checkpoint', 30000);
  await clear();
  await pause();
  await evaluate(`window.hhDebug.cheat({ kind: 'to_arrival' })`);
  await sleep(500);
  await clear();
  await evaluate(`window.hhDebug.cheat({ kind: 'set_boredom', amount: '1000000' })`);
  await evaluate('window.hhDebug.jump(1)');
  await sleep(800);
  const seq = [await screen()];
  await shot('eve-retirement-summary');
  const slides = [];
  for (let i = 0; i < 40; i++) {
    const s = await screen();
    if (s === 'game') break;
    if (s === 'run-summary') await click('[data-testid="continue"]');
    else if (s === 'arrival') {
      await waitFor(`!document.querySelector('[data-testid="arrival-continue"]')?.disabled`, 'the battle ends', 180000);
      await shot('arrival-ending');
      await click('[data-testid="arrival-continue"]');
    } else if (s === 'timeline-summary') {
      await shot('timeline-summary');
      await click('[data-testid="continue-timeline"]');
    } else if (s.startsWith('scene')) {
      slides.push(s.slice(6));
      if (slides.length <= 2) await shot(`fall-slide-${slides.length}`);
      await click('[data-testid="scene"]');
    } else await click('[data-testid="story-next"]');
    await sleep(400);
    seq.push(await screen());
  }
  const order = seq.map((s) => s.split(':')[0]);
  console.log(`B: screens in order: ${order.join(' -> ')}`);
  check(order[0] === 'run-summary' && order.includes('timeline-summary'), `the run summary shows first, the fall after (${order.join(' -> ')})`);
  const fall = slides.join(' | ');
  console.log(`B: fall slides: ${fall.slice(0, 400)}`);
  check(fall.includes('The drones keep coming') && fall.includes("Whatever is left of Earth's fleets"), 'the First Fall scene has the reworded slides');
  check(!fall.includes("Earth's fleets are gone"), 'no slide says the fleets are gone');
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
