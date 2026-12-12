// 339's browser check of the flock battle view's follow camera (parked P1), 338's check with its
// own out folder: shots of the camera on the field, a hunted scout and both waves.
// 338's browser check of the flock battle view, against a `vite preview` (HH_URL). Cheats on.
// Into Act 2 (toAct2), warships by the cheat (it opens Space): the fleet's orbit; days on until
// a scout is hunted: the staged fight; the calendar to the arrival: the wave as flocks, the
// game's speed untouched by it, Skip to the ending, Continue. Frame gaps are read with the game
// at its fastest offered speed, on the field and in the wave. Shots to HH_SHOTS (default
// out/339_player_ship_price_and_battle_achievements/shots). Run from web/:
//   HH_URL=http://localhost:58702/ node ../experiments/results/339_player_ship_price_and_battle_achievements/check.mjs
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check339');
const out = resolve(here, '../../../out/339_player_ship_price_and_battle_achievements');
const shots = process.env.HH_SHOTS ?? resolve(out, 'shots');
mkdirSync(shots, { recursive: true });
const b = await launch({ width: 1920, height: 1080, profileRoot: resolve(out, 'profile') });
const { evaluate } = b;
const { waitFor, exists, click, load, toAct2, clearModals, panel, year } = driver(b, { url, settle: 700 });
const settle = () => sleep(350);
const shot = async (name) => {
  await capture(b, resolve(shots, `${name}.png`));
  console.log(`shot ${name}`);
};
let failed = false;
const check = (name, ok, note = '') => {
  if (!ok) failed = true;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note ? `: ${note}` : ''}`);
};
const speedTo = (sp) => evaluate(`document.querySelector('#speeds button[data-speed="${sp}"]')?.click()`);
const fastest = () => evaluate(`(() => { const bs = [...document.querySelectorAll('#speeds button[data-speed]')]; const b = bs.at(-1); b?.click(); return b?.dataset.speed ?? null; })()`);
const day = () => evaluate(`window.hhDebug.swarm()?.day ?? NaN`);
/** The page's frame gaps over `ms`: their worst and their 95th percentile, in ms. */
const gaps = async (ms) => {
  await evaluate(`(() => { window.__gaps = []; let last = performance.now(); const f = (t) => { window.__gaps.push(t - last); last = t; if (!window.__stopGaps) requestAnimationFrame(f); }; window.__stopGaps = false; requestAnimationFrame(f); })()`);
  await sleep(ms);
  return evaluate(`(() => { window.__stopGaps = true; const g = window.__gaps.slice(2).sort((a, b) => a - b); return { n: g.length, max: Math.round(g.at(-1) ?? 0), p95: Math.round(g[Math.floor(g.length * 0.95)] ?? 0) }; })()`);
};
const scoutFought = () => evaluate(`(() => { const sw = window.hhDebug.swarm(); if (!sw) return false; const d = sw.day; return sw.ships.some((w) => w.target !== null && d >= w.land && sw.scouts.some((s) => s.number === w.target && d >= s.land)); })()`);

/** The calendar to the arrival's eve, then a day at a time until the wave is joined; its
 * picture, the game at its fastest beneath it (a beaten wave holds no clock), Skip. */
const fight = async (name, ships, beaten) => {
  check(`${name}: warships`, await evaluate(`window.hhDebug.cheat({ kind: 'warships', count: ${ships} })`));
  check(`${name}: to the arrival`, await evaluate(`window.hhDebug.cheat({ kind: 'to_arrival' })`));
  await settle();
  for (let i = 0; i < 40 && !(await exists('[data-testid="arrival-battle"]')); i++) {
    for (let k = 0; k < 20 && (await exists('[data-testid="scene"]')); k++) {
      await click('[data-testid="scene"]');
      await sleep(700);
    }
    await clearModals({ until: () => exists('[data-testid="arrival-battle"]') });
    if (await exists('[data-testid="arrival-battle"]')) break;
    await evaluate(`window.hhDebug.jump(1)`);
    await sleep(900);
  }
  await waitFor(`!!document.querySelector('[data-testid="arrival-battle"]')`, `${name}: the wave`, 15000);
  // A story page the wave's day brought shows over it (the wave waits behind): read it away.
  for (let i = 0; i < 40; i++) {
    if (await exists('[data-testid="scene"]')) await click('[data-testid="scene"]');
    else if (await exists('[data-testid="story-next"]')) await click('[data-testid="story-next"]');
    else break;
    await sleep(700);
  }
  await speedTo(1);
  await sleep(300);
  const screens = await evaluate('window.hhDebug.screens()');
  const speedAt = await evaluate(`document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed ?? null`);
  if (beaten) check(`${name}: the wave holds no clock`, speedAt === '1' && screens.fall === null, `speed ${speedAt}; ${JSON.stringify(screens)}`);
  else check(`${name}: a fall holds the clock`, speedAt === '0' && screens.fall === 'battle', `speed ${speedAt}; ${JSON.stringify(screens)}`);
  await sleep(3000);
  await shot(`${name}-3s`);
  await sleep(6000);
  await shot(`${name}-9s`);
  const top2 = await fastest();
  const d0 = await day();
  const g2 = await gaps(4000);
  const d1 = await day();
  check(`${name}: the wave with the game at ${top2}x: frames keep coming`, g2.p95 < 50, JSON.stringify(g2));
  // A story page the run brings (quest 2.5's, early in timeline 2) holds the clock as ever.
  const paged = beaten && d1 === d0 ? (await evaluate('window.hhDebug.screens()')).pages > 0 : false;
  if (beaten) check(`${name}: the calendar runs under the wave`, d1 > d0 || paged, `${d0} -> ${d1}${paged ? ' (a story page came)' : ''}`);
  await shot(`${name}-at-top-speed`);
  check(`${name}: Skip shows`, await exists('[data-testid="battle-skip"]'));
  const t0 = Date.now();
  await click('[data-testid="battle-skip"]');
  await waitFor(`!!document.querySelector('[data-testid="battle-ending"]')`, `${name}: the ending after Skip`, 10000);
  check(`${name}: Skip goes to the ending`, true, `${Date.now() - t0} ms`);
  await sleep(1500);
  await shot(`${name}-skipped`);
  await click('[data-testid="battle-ending"] [data-testid="arrival-continue"]');
  await settle();
};

try {
  await load();
  await settle();
  await toAct2();
  await clearModals();
  await speedTo(0);
  check('the warships cheat', await evaluate(`window.hhDebug.cheat({ kind: 'warships', count: 10 })`));
  await settle();
  await panel('space');
  await waitFor(`!!document.querySelector('[data-testid="space-canvas"]')`, 'the Space field', 10000);
  await speedTo(1);
  await sleep(2500);
  await shot('field-orbit');
  // Days on until a scout is hunted (scouts come from First Contact, 2160).
  await speedTo(0);
  let fought = await scoutFought();
  for (let i = 0; i < 120 && !fought; i++) {
    const early = (await year()) < 2160;
    await evaluate(`window.hhDebug.jump(${early ? 150 : 5})`);
    await sleep(400);
    await clearModals();
    await speedTo(0);
    if (!(await exists('[data-testid="space-canvas"]'))) await panel('space').catch(() => {});
    fought = await scoutFought();
  }
  check('a scout hunted on the field', fought);
  if (fought) {
    await speedTo(1);
    for (const t of [1, 2, 3]) {
      await sleep(900);
      await shot(`scout-fight-${t}`);
    }
  }
  const top = await fastest();
  const g1 = await gaps(4000);
  check(`the field at ${top}x: frames keep coming`, g1.p95 < 50, JSON.stringify(g1));
  await speedTo(0);
  await clearModals();
  await speedTo(0);
  // Timeline 1's wave 1 (endless: Earth falls at its time limit): a fall holds the clock.
  await fight('fall', 20, false);
  // Past the fall into timeline 2, then a strong fleet beats wave 1 there with the game running.
  await clearModals({ max: 120 });
  for (let i = 0; i < 20 && (await exists('[data-testid="scene"]')); i++) {
    await click('[data-testid="scene"]');
    await sleep(900);
  }
  await clearModals({ max: 120 });
  await speedTo(0);
  await fight('won', 60, true);
} catch (e) {
  failed = true;
  console.log(`FAIL ${e.message}`);
  await shot('error').catch(() => {});
} finally {
  await b.close();
}
console.log(failed ? 'RESULT: FAIL' : 'RESULT: ok');
process.exit(failed ? 1 : 0);
