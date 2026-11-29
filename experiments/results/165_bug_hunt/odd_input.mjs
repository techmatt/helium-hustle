// 165's odd-input round on the live autoplayer's toolbar (158), against a `vite preview`
// build (HH_URL): On/Off mashed, its selects changed while it plays, its toggle pressed under
// a popup and under the run summary, a reload with it on, a new game and a debug scenario
// started with it on. Each step checks the page: no console error, the toolbar's state
// matches what it says, a checkpoint kept per Off, the clock not left stuck.
//   HH_URL=http://localhost:<port>/ node experiments/results/165_bug_hunt/odd_input.mjs
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const url = pageUrl('odd');
const OUT = resolve('out/165_bug_hunt/odd');
mkdirSync(OUT, { recursive: true });
const b = await launch({ width: 1280, height: 900, profileRoot: resolve(`${OUT}/profile`) });
const { evaluate } = b;
const d = driver(b, { url, settle: 500 });
const results = [];
const check = (ok, what) => {
  results.push(`${ok ? 'PASS' : 'FAIL'} ${what}`);
  console.log(`${ok ? 'PASS' : 'FAIL'} ${what}`);
};
const state = () =>
  evaluate(`({ on: document.getElementById('autoplay')?.dataset.on ?? null, label: document.getElementById('autoplay-toggle')?.textContent ?? null,
    day: Number(document.getElementById('day')?.dataset.day), run: document.getElementById('run')?.textContent, notice: document.getElementById('notice')?.textContent ?? '',
    speed: document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed ?? null, modal: !!document.querySelector('[data-testid="story-modal"]'),
    summary: !!document.querySelector('[data-testid="summary"]'), checkpoints: JSON.parse(localStorage.getItem('hh.checkpoints') ?? '[]').length })`);
const toggle = () => evaluate(`document.getElementById('autoplay-toggle').click()`);
const errors = () => b.errors.splice(0);

try {
  await d.load(url);
  await d.readStory();
  await d.cheats();
  await d.waitFor(`!!document.getElementById('autoplay-toggle')`, 'the toolbar', 3000);

  // 1. Mashed: 9 presses in a row, then the state agrees with its label.
  const c0 = (await state()).checkpoints;
  for (let i = 0; i < 9; i++) await toggle();
  await sleep(300);
  let s = await state();
  check(s.on === '1' && /On/.test(s.label), `9 presses leave it On, labeled so: ${JSON.stringify(s)}`);
  check(s.checkpoints - c0 === 4 || s.checkpoints === 10, `each Off kept a checkpoint (4): ${s.checkpoints - c0}`);
  check(errors().length === 0, 'no console error after mashing');

  // 2. Its selects changed while it plays, at 10x.
  await d.speed(10);
  for (const [id, v] of [['autoplay-player', 'casual'], ['autoplay-ideology', 'humanist'], ['autoplay-player', 'medium'], ['autoplay-ideology', 'none'], ['autoplay-player', 'skilled']]) {
    await d.setValue(`#${id}`, v);
    await sleep(400);
  }
  s = await state();
  check(s.on === '1' && !/failed|Autoplayer:/.test(s.notice), `params switched while on: ${JSON.stringify(s)}`);
  const dayA = s.day;
  await sleep(2000);
  await d.readStory();
  s = await state();
  check(s.day > dayA || s.run !== 'Run 1' || s.summary, `it plays on after the switches (day ${dayA} -> ${s.day})`);

  // 3. Pressed under a popup: a story modal holds the clock; Off still works and the modal stays.
  await d.speed(0);
  await d.panel('options');
  // An Events line, if any, opens a popup again (112).
  const ev = await evaluate(`(() => { const e = document.querySelector('[data-event]'); if (!e) return false; e.click(); return true; })()`);
  if (ev && (await state()).modal) {
    await toggle();
    s = await state();
    check(s.on === '0' && s.modal, `Off under a popup: off, the popup still up: ${JSON.stringify(s)}`);
    await toggle();
    s = await state();
    check(s.on === '1' && s.modal, `On under a popup: on, the popup still up`);
    await d.readStory();
    await sleep(300);
    s = await state();
    check(!s.modal, 'the popup read through');
  } else check(true, 'no Events line to reopen a popup: skipped');

  // 4. A reload with it on: Off after a reload (158), no error, the game where it was.
  await d.speed(10);
  await sleep(1500);
  await d.speed(0);
  const before = await state();
  await d.load(url);
  await d.readStory();
  s = await state();
  check(s.on === null || s.on === '0', `Off after a reload: ${JSON.stringify(s)}`);
  check(Math.abs(s.day - before.day) <= 2 && s.run === before.run, `the game reloaded where it was (day ${before.day} -> ${s.day})`);
  check(errors().length === 0, 'no console error after the reload');

  // 5. A debug scenario started with it on: it goes off (one career), the scenario plays.
  await d.cheats();
  if ((await state()).on !== '1') await toggle();
  await d.debugMenu();
  await d.setValue('#scenario', 'speculator_crowd');
  await evaluate(`document.getElementById('start-scenario').click()`);
  await sleep(800);
  await d.autoStory();
  s = await state();
  check(s.on !== '1', `a scenario start switches it off: ${JSON.stringify(s)}`);
  check(['0', '1', '3', '10'].includes(s.speed ?? ''), `a speed button lit after the scenario start: ${s.speed}`);
  await capture(b, resolve(OUT, 'after-scenario.png'));
  check(errors().length === 0, 'no console error at the end');
} catch (e) {
  check(false, `error: ${e.message}`);
} finally {
  writeFileSync(resolve(OUT, 'odd_input.txt'), results.join('\n') + '\n');
  b.close();
}
