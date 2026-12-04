// 227's odd-input round on Act 2's fall, against a `vite preview` (HH_URL). Cheats on, from
// 1.6's saved checkpoint, its quest completed, the calendar jumped to the arrival:
//   A. a reload while the arrival's battle plays: the battle is back, the clock held;
//   B. a real double-click on the arrival's Continue: what follows (the fall's story or the
//      timeline summary) is still there, unread;
//   C. on the timeline summary: Space, 3 and Esc change nothing; a reload keeps it;
//   D. its Continue: timeline 2 in 2100 at 1x;
//   E. timeline 2 jumped near the arrival, boredom set to its cap (a forced retirement
//      under five years before the arrival): what the player is shown, in order;
//   F. a hand retirement under five years before the arrival, the same.
// Shots in out/227_bug_hunt/odd/. Run from web/:
//   HH_URL=http://localhost:54004/ node ../experiments/results/227_bug_hunt/odd_act2.mjs
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { READY, capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check');
const out = resolve(here, '../../../out/227_bug_hunt/odd');
mkdirSync(out, { recursive: true });
const b = await launch({ width: 1920, height: 1000, profileRoot: resolve(out, 'profile') });
const { evaluate, send } = b;
const { waitFor, exists, click, setValue, load, cheats } = driver(b, { url, settle: 700, readyMs: 30000 });
const failures = [];
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures.push(what);
};
let n = 0;
const shot = (name) => capture(b, resolve(out, `${String(++n).padStart(2, '0')}-${name}.png`));
const text = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.textContent ?? null`);
const year = () => evaluate(`Number(document.querySelector('[data-testid="calendar-year"]')?.textContent ?? -1)`);
const timeline = () => evaluate(`Number((document.querySelector('[data-testid="calendar-strip"]')?.textContent ?? '').match(/Timeline (\\d+)/)?.[1] ?? -1)`);
const speedOn = () => evaluate(`document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed ?? null`);
/** What holds the screen now. */
const screen = () =>
  evaluate(`(() => {
    const has = (s) => !!document.querySelector(s);
    if (has('[data-testid="arrival-continue"]')) return 'arrival';
    if (has('[data-testid="timeline-summary"]')) return 'timeline-summary';
    if (has('[data-testid="scene"]')) return 'scene';
    if (has('[data-testid="story-modal"]')) return 'story:' + document.querySelector('[data-testid="story-modal"]').dataset.quest;
    if (has('[data-testid="summary"]')) return 'run-summary';
    return 'game';
  })()`);
const key = async (k, code, vk) => {
  await send('Input.dispatchKeyEvent', { type: 'keyDown', key: k, code, windowsVirtualKeyCode: vk });
  await send('Input.dispatchKeyEvent', { type: 'keyUp', key: k, code, windowsVirtualKeyCode: vk });
  await sleep(150);
};
/** A real double-click at an element's center. */
const dblclick = async (sel) => {
  const c = await evaluate(`(() => { const r = document.querySelector(${JSON.stringify(sel)}).getBoundingClientRect(); return { x: r.x + r.width / 2, y: r.y + r.height / 2 }; })()`);
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: c.x, y: c.y });
  for (const clickCount of [1, 2]) {
    await send('Input.dispatchMouseEvent', { type: 'mousePressed', x: c.x, y: c.y, button: 'left', clickCount });
    await send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: c.x, y: c.y, button: 'left', clickCount });
    await sleep(40);
  }
  await sleep(700);
};
/** Clicks through scenes, story pages and run summaries (not the arrival or the timeline summary). */
const clear = async () => {
  for (let i = 0; i < 60; i++) {
    const s = await screen();
    if (s === 'scene') await click('[data-testid="scene"]');
    else if (s.startsWith('story:')) await click('[data-testid="story-next"]');
    else if (s === 'run-summary') await click('[data-testid="continue"]');
    else return s;
    await sleep(250);
  }
  return screen();
};
const jump = async (days) => {
  await evaluate(`window.hhDebug.cheat({ kind: 'set_boredom', amount: '0' })`);
  await evaluate(`window.hhDebug.jump(${days})`);
  await sleep(300);
};
/** Jumps until the arrival holds the screen, or until the calendar reaches `until` (a year). */
const toward = async (until = 9999) => {
  for (let i = 0; i < 200; i++) {
    const s = await clear();
    if (s === 'arrival' || s === 'timeline-summary') return s;
    const y = await year();
    if (y >= until) return s;
    await jump(y >= until - 2 ? 30 : 365);
  }
  return screen();
};

try {
  await load();
  await clear();
  await cheats();
  await setValue('#set-quest', 'qdeep_space_telescope');
  await sleep(3000);
  await waitFor(READY, 'the checkpoint', 30000);
  await clear();
  await evaluate(`window.hhDebug.cheat({ kind: 'complete_quest' })`);
  await sleep(400);
  await clear();

  // A. A reload while the battle plays.
  check((await toward()) === 'arrival', `the arrival holds the screen (${await screen()})`);
  await sleep(1500);
  await shot('battle');
  await load();
  const s1 = await screen();
  await shot('battle-reloaded');
  check(s1 === 'arrival', `after a reload mid-battle: ${s1}`);
  check((await speedOn()) === '0', `the clock held after the reload: ${await speedOn()}`);
  await key(' ', 'Space', 32);
  await key('3', 'Digit3', 51);
  check((await speedOn()) === '0', `Space and 3 during the battle change nothing: ${await speedOn()}`);

  // B. A double-click on its Continue once the battle is over.
  await waitFor(`!document.querySelector('[data-testid="arrival-continue"]')?.disabled`, 'the battle ends', 120000);
  await dblclick('[data-testid="arrival-continue"]');
  const s2 = await screen();
  await shot('after-double-click');
  check(s2 !== 'game', `a double-click on the arrival's Continue leaves what follows on screen: ${s2}`);
  // The fall's story, read with double-clicks on each page's button.
  for (let i = 0; i < 20; i++) {
    const s = await screen();
    if (s === 'scene') await dblclick('[data-testid="scene"]');
    else if (s.startsWith('story:')) await dblclick('[data-testid="story-next"]');
    else break;
  }
  const s3 = await screen();
  await shot('after-story');
  check(s3 === 'timeline-summary', `the fall's last page double-clicked: the timeline summary stays (${s3})`);

  // C. Keys and a reload on the timeline summary.
  await key(' ', 'Space', 32);
  await key('3', 'Digit3', 51);
  await key('Escape', 'Escape', 27);
  check((await screen()) === 'timeline-summary' && (await speedOn()) === '0', `Space, 3, Esc on the summary: ${await screen()}, speed ${await speedOn()}`);
  await load();
  check((await screen()) === 'timeline-summary', `the summary after a reload: ${await screen()}`);
  await shot('summary-reloaded');

  // D. Continue: timeline 2 in 2100 at 1x.
  await click('[data-testid="continue-timeline"]');
  await sleep(500);
  await clear();
  check((await timeline()) === 2 && (await year()) === 2100, `timeline 2 in 2100: timeline ${await timeline()}, ${await year()}`);
  check((await speedOn()) === '1', `it plays at 1x: ${await speedOn()}`);
  await shot('timeline-2');

  // E. A forced retirement under five years before the arrival.
  const sE = await toward(2196);
  console.log(`E: at ${await year()} (${sE})`);
  await evaluate(`document.querySelector('#speeds button[data-speed="0"]')?.click()`);
  const cap = await evaluate(`Number(document.querySelector('tr[data-res="boredom"]')?.dataset.cap ?? 0)`);
  await evaluate(`window.hhDebug.cheat({ kind: 'set_boredom', amount: '1000000' })`);
  await evaluate(`window.hhDebug.jump(1)`);
  await sleep(600);
  const seq = [await screen()];
  await shot('forced-retirement-late');
  console.log(`E: boredom cap ${cap}; after a capped day at ${await year()}: ${seq[0]}`);
  for (let i = 0; i < 30; i++) {
    const s = await screen();
    if (s === 'game') break;
    if (s === 'run-summary') await click('[data-testid="continue"]');
    else if (s === 'arrival') {
      await waitFor(`!document.querySelector('[data-testid="arrival-continue"]')?.disabled`, 'the battle ends', 120000);
      await click('[data-testid="arrival-continue"]');
    } else if (s === 'timeline-summary') await click('[data-testid="continue-timeline"]');
    else if (s === 'scene') await click('[data-testid="scene"]');
    else await click('[data-testid="story-next"]');
    await sleep(300);
    seq.push(await screen());
  }
  console.log(`E: the screens in order: ${seq.join(' -> ')}`);
  check(seq.includes('run-summary'), `a forced retirement before the arrival shows its run summary (${seq.join(' -> ')})`);

  // F. A hand retirement under five years before the arrival.
  const sF = await toward(2197);
  console.log(`F: at ${await year()} timeline ${await timeline()} (${sF})`);
  await evaluate(`document.querySelector('#speeds button[data-speed="0"]')?.click()`);
  await click('.nav-tile[data-nav="retirement"]');
  await sleep(300);
  if (await evaluate(`!document.querySelector('[data-testid="retire"]')?.disabled`)) {
    await click('[data-testid="retire"]');
    await sleep(250);
    await click('[data-testid="retire-confirm"]');
    await sleep(600);
    const seqF = [await screen()];
    await shot('hand-retirement-late');
    if (seqF[0] === 'run-summary') {
      await click('[data-testid="continue"]');
      await sleep(1500);
      seqF.push(await screen());
    }
    console.log(`F: the screens in order: ${seqF.join(' -> ')}`);
  } else console.log('F: Retire refused');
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
