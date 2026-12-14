// 355's browser check, against a `vite preview` (HH_URL), cheats on:
//   the Space view's overlay (the countdown top left, the alert bar along the bottom), each
//   opening its breakdown (Esc, a click outside or a second click closes it); the left
//   column starting at Shipyard output; the matchup's wave 1 about 100 at intel rank 0; and
//   (parked P1) the speed dropping to 1x as the arrival's first wave comes.
// Shots to HH_SHOTS (default out/355_space_view_overlay_and_strength_scale/shots).
// Run from web/:  HH_URL=http://localhost:55130/ node ../experiments/results/355_space_view_overlay_and_strength_scale/check.mjs
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check355');
const out = resolve(here, '../../../out/355_space_view_overlay_and_strength_scale');
const shots = process.env.HH_SHOTS ?? resolve(out, 'shots');
mkdirSync(shots, { recursive: true });
const b = await launch({ width: 1440, height: 900, emulate: true, profileRoot: resolve(out, 'profile'), portBase: 9870 });
const { evaluate, send } = b;
const page = driver(b, { url, settle: 700, readyMs: 30000 });
const { waitFor, exists, click, load, panel, text, clearModals, toAct2 } = page;
let failed = false;
const check = (ok, what) => {
  if (!ok) failed = true;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
};
const flat = (s, n = 400) => (s ?? '').replace(/\s+/g, ' ').trim().slice(0, n);
let n = 0;
const shot = async (name) => capture(b, resolve(shots, `${String(++n).padStart(2, '0')}-${name}.png`));
const cheat = (c) => evaluate(`window.hhDebug.cheat(${JSON.stringify(c)})`);
const speedTo = (sp) => evaluate(`document.querySelector('#speeds button[data-speed="${sp}"]')?.click()`);
const screens = () => evaluate('window.hhDebug.screens()');
const readAway = async () => {
  for (let i = 0; i < 40; i++) {
    if (await exists('[data-testid="scene"]')) await click('[data-testid="scene"]');
    else if (await exists('[data-testid="story-next"]')) await click('[data-testid="story-next"]');
    else break;
    await sleep(600);
  }
};
const clickAt = async (x, y) => {
  await send('Input.dispatchMouseEvent', { type: 'mousePressed', x, y, button: 'left', clickCount: 1 });
  await send('Input.dispatchMouseEvent', { type: 'mouseReleased', x, y, button: 'left', clickCount: 1 });
  await sleep(300);
};
const key = async (k) => {
  await send('Input.dispatchKeyEvent', { type: 'keyDown', key: k, code: k, windowsVirtualKeyCode: k === 'Escape' ? 27 : 0 });
  await send('Input.dispatchKeyEvent', { type: 'keyUp', key: k, code: k, windowsVirtualKeyCode: k === 'Escape' ? 27 : 0 });
  await sleep(300);
};

try {
  await load();
  await toAct2();
  await clearModals();
  await speedTo(0);
  // A few warships: opens Space (the career's first scout seen), no wave fought.
  await cheat({ kind: 'warships', count: 6 });
  await sleep(500);
  await readAway();
  await panel('space').catch(() => {});
  await waitFor(`!!document.querySelector('[data-testid="space-view"]')`, 'the Space view', 15000);
  await sleep(800);

  const first = await evaluate(`document.querySelector('.space-cards > section')?.dataset.testid ?? null`);
  check(first === 'space-card-production', `the left column starts at Shipyard output: ${first}`);
  check(!(await exists('[data-testid="space-card-countdown"]')) && !(await exists('[data-testid="space-card-concern"]')), 'no Countdown or Alert card');
  const clock = await text('[data-testid="space-arrival-clock"]');
  check(/until arrival · 2200/.test(clock ?? ''), `the countdown over space: ${flat(clock)}`);
  const alert = await text('[data-testid="space-alert"]');
  check(/^Alert [\d.]+% · shipyards at [\d.]+% output$|^Alert not started/.test(flat(alert)), `the alert bar: ${flat(alert)}`);
  const big = await text('[data-testid="space-next-wave-strength"]');
  const rank = await text('[data-testid="space-intel-rank"]');
  const m = /Wave 1 ≈ ([\d,]+)/.exec(big ?? '');
  const w1 = m ? Number(m[1].replace(/,/g, '')) : NaN;
  check(rank === '0' ? w1 >= 99 && w1 <= 101 : w1 > 100, `the matchup at intel rank ${rank}: ${flat(big)}`);
  await shot('space-overlay');

  // The countdown's breakdown: open, Esc closes; again, a second click closes.
  await click('[data-testid="space-arrival-clock"]');
  await sleep(300);
  check(await exists('[data-testid="space-more-countdown"]'), 'clicking the countdown opens its breakdown');
  const more = await text('[data-testid="space-more-countdown"]');
  check(/The swarm arrives in 2200/.test(more ?? ''), `its breakdown: ${flat(more, 200)}`);
  await shot('countdown-panel');
  await key('Escape');
  check(!(await exists('[data-testid="space-more-countdown"]')), 'Esc closes it');
  await click('[data-testid="space-arrival-clock"]');
  await sleep(200);
  await click('[data-testid="space-arrival-clock"]');
  await sleep(200);
  check(!(await exists('[data-testid="space-more-countdown"]')), 'a second click closes it');

  // The alert's breakdown: open, a click outside closes.
  await click('[data-testid="space-alert"]');
  await sleep(300);
  check(await exists('[data-testid="space-more-concern"]'), 'clicking the alert bar opens its breakdown');
  const am = await text('[data-testid="space-more-concern"]');
  check(/A day|isn't worried yet/.test(am ?? ''), `its breakdown: ${flat(am, 200)}`);
  await shot('alert-panel');
  const r = await evaluate(`(() => { const e = document.querySelector('.space-cards'); const q = e.getBoundingClientRect(); return { x: q.left + q.width / 2, y: q.top + 10 }; })()`);
  await clickAt(r.x, r.y);
  check(!(await exists('[data-testid="space-more-concern"]')), 'a click outside closes it');

  // Parked P1: the arrival's first wave drops the speed to 1x.
  // Timeline 1's arrival is a fall (it holds the clock, and Continue plays on at 1x); a
  // beaten wave 1 needs timeline 2.
  const toWave1 = async () => {
    await speedTo(0);
    await cheat({ kind: 'warships', count: 250 });
    await cheat({ kind: 'to_arrival' });
    await sleep(500);
    await readAway();
    // Reading pages away can resume play and bring the wave already: a 10x pressed after
    // it would be the player speeding up again (allowed), not the rule failing.
    if (!(await screens()).wave) await speedTo(10);
    let last = '';
    for (let i = 0; i < 60 && !(await exists('[data-testid="arrival-battle"]')); i++) {
      const x = JSON.stringify(await screens());
      if (x !== last) console.log(`note ${x}`);
      last = x;
      await readAway();
      await sleep(700);
    }
    return screens();
  };
  let s = await toWave1();
  console.log(`note timeline 1's arrival: ${JSON.stringify(s)}`);
  if (s.fall) {
    await evaluate(`document.querySelector('[data-testid="battle-skip"]')?.click()`);
    await sleep(1200);
    for (let i = 0; i < 6; i++) {
      await clearModals({ max: 120 });
      await readAway();
    }
    await panel('space').catch(() => {});
    s = await toWave1();
  }
  // Pages that came with it hold the clock; read away, play resumes at 1x, not 10x.
  if (s.pages > 0) {
    console.log(`note wave 1 came with ${s.pages} pages: ${JSON.stringify(s)}`);
    await readAway();
    s = await screens();
  }
  check(s.wave === 1 && !s.fall && s.speed === 1, `a beaten first wave drops the speed to 1x: ${JSON.stringify(s)}`);
  await shot('wave-1');
} catch (e) {
  failed = true;
  console.log(`FAIL ${e.stack ?? e}`);
  await shot('error').catch(() => {});
} finally {
  await b.close();
}
for (const x of b.errors ?? []) console.log(`page error: ${String(x).slice(0, 300)}`);
console.log(failed ? 'RESULT: FAIL' : 'RESULT: ok');
process.exit(failed ? 1 : 0);
