// 280's battle-summary round (273, 278) against a `vite preview` (HH_URL), at HH_WIDTH
// (default 1280) by HH_HEIGHT (default 900) in HH_THEME (default light). Cheats on, from 2.1's saved checkpoint (2120):
//   A. the calendar to First Contact (the alert level up from 0), four warships by the
//      cheat, the calendar to the arrival: wave 1 lost on the Space screen. The result
//      banner's summary read (odds, cause, what to build), audited, then a reload with the
//      banner up (the summary must come back), then Continue double-clicked;
//   B. through the fall into timeline 2: HH_EVEN warships (default 20, near even), wave 1
//      fought in the takeover (another panel open as it starts), its summary read and audited.
// Each step audited (web/scripts/audit.mjs) and shot to out/280_bug_hunt/battle-<width>-<theme>/.
// Run from web/:
//   HH_URL=http://localhost:60126/ node ../experiments/results/280_bug_hunt/battle.mjs
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { AUDIT } from '../../../web/scripts/audit.mjs';
import { READY, capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('battle280');
const WIDTH = Number(process.env.HH_WIDTH ?? 1280);
const THEME = process.env.HH_THEME ?? 'light';
const HEIGHT = Number(process.env.HH_HEIGHT ?? 900);
const EVEN = Number(process.env.HH_EVEN ?? 20);
const out = resolve(here, `../../../out/280_bug_hunt/battle-${WIDTH}${HEIGHT === 900 ? '' : `x${HEIGHT}`}-${THEME}`);
mkdirSync(out, { recursive: true });
const b = await launch({ width: WIDTH, height: HEIGHT, emulate: true, profileRoot: resolve(out, 'profile'), portBase: 9700 });
const { evaluate } = b;
const page = driver(b, { url, settle: 700, readyMs: 30000 });
const { waitFor, exists, click, load, panel, text, clearModals } = page;
const failures = [];
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures.push(what);
};
let n = 0;
const shot = async (name) => {
  await capture(b, resolve(out, `${String(++n).padStart(2, '0')}-${name}.png`));
  for (const f of await evaluate(AUDIT)) {
    console.log(`  audit ${name}: ${f.kind}: ${f.what}`);
    failures.push(`audit ${name}: ${f.kind}`);
  }
};
const key = (k) => evaluate(`window.dispatchEvent(new KeyboardEvent('keydown', { key: ${JSON.stringify(k)}, bubbles: true }))`);
const ODDS = /^(ahead|behind|even) \d+\.\d\d× — (about \d+%|under 5%|over 95%)$/;
const BAD = /undefined|NaN|\[object|Infinity|×0\.00\b/;

/** Reads and checks the summary under `root` (the result banner or the takeover's side). */
const readSummary = async (name, root, won) => {
  const t = (sel) => text(`${root} ${sel}`);
  const all = (await t('[data-testid="battle-summary"]')) ?? '';
  const odds = ((await t('[data-testid="battle-summary-odds"]')) ?? '').trim();
  const cause = await t('[data-testid="battle-summary-cause"]');
  const build = await t('[data-testid="battle-summary-build"]');
  console.log(`  ${name}: odds "${odds}"\n  cause "${cause}"\n  build "${build}"`);
  console.log(`  summary text: ${all.slice(0, 600)}`);
  check(!!all, `${name}: a summary shown`);
  check(ODDS.test(odds), `${name}: the odds read "${odds}"`);
  check(!BAD.test(all), `${name}: no broken figure in the summary`);
  if (won === true) check(!cause, `${name}: a win names no cause`);
  if (won === false) {
    check(!!cause, `${name}: a loss names a cause`);
    check(!!build, `${name}: a loss names what to build`);
  }
};

const openSpace = async () => {
  if (!(await exists('[data-takeover="space"]'))) await click('.nav-tile[data-nav="space"]', 'open Space');
  await waitFor(`!!document.querySelector('[data-takeover="space"]')`, 'Space', 5000);
};
const toBattle = async (ships) => {
  await page.cheat({ kind: 'warships', count: ships });
  await page.cheat({ kind: 'to_arrival' });
  for (let i = 0; i < 40 && !(await exists('[data-testid="arrival-battle"]')) && !(await exists('[data-testid="battle-canvas"]')); i++) {
    for (let k = 0; k < 20 && (await exists('[data-testid="scene"]')); k++) {
      await click('[data-testid="scene"]');
      await sleep(600);
    }
    if (await exists('[data-testid="story-next"]')) await click('[data-testid="story-next"]');
    if (await exists('[data-testid="arrival-battle"]') || (await exists('[data-testid="battle-canvas"]'))) break;
    await evaluate(`window.hhDebug.jump(1)`);
    await sleep(800);
  }
  await waitFor(`!!document.querySelector('[data-testid="battle-canvas"]')`, 'the battle', 15000);
};

try {
  await load();
  await page.readStory();
  if (THEME !== 'light') {
    await panel('options');
    await click(`#theme [data-theme-pick="${THEME}"]`, `theme ${THEME}`);
  }
  await page.toAct2();
  const met = await page.toFirstContact();
  check(met, 'First Contact reached');
  await clearModals({ until: () => exists('[data-testid="space-view"]') });
  await clearModals();
  await page.speed(0);
  await openSpace();
  await shot('space-after-contact');
  // A: a weak fleet, wave 1 on the Space screen.
  await toBattle(4);
  await evaluate(`document.querySelector('[data-battle-speed="8"]')?.click()`);
  await waitFor(`!!document.querySelector('[data-testid="battle-ending"]')`, 'the lost wave ends', 180000);
  await sleep(800);
  await shot('lost-banner');
  await readSummary('lost', '[data-testid="battle-ending"]', false);
  // The banner can be taller than the field: is Continue on screen or reachable?
  const cont = await evaluate(`(() => { const c = document.querySelector('[data-testid="battle-ending"] [data-testid="arrival-continue"]'); if (!c) return null; const r = c.getBoundingClientRect(); return { top: r.top, bottom: r.bottom, h: innerHeight }; })()`);
  console.log(`  Continue at ${JSON.stringify(cont)}`);
  check(!!cont && cont.bottom <= cont.h, 'the banner\'s Continue within the window');
  // Odd keys over the banner (280 round 4): Esc, space, 3 and a nav tile leave it up and the clock held.
  const dayBefore = await text('#day');
  for (const k of ['Escape', ' ', '3']) await key(k);
  await evaluate(`document.querySelector('.nav-tile[data-nav="buildings"]')?.click()`);
  await sleep(600);
  check(await exists('[data-testid="battle-ending"] [data-testid="battle-summary"]'), 'Esc, space, 3 and a nav tile leave the summary up');
  check((await text('#day')) === dayBefore, `the clock held over the summary (${dayBefore} -> ${await text('#day')})`);
  await shot('lost-after-keys');
  // A resize to 1920 and back with the banner up.
  await b.send('Emulation.setDeviceMetricsOverride', { width: 1920, height: 1080, deviceScaleFactor: 1, mobile: false });
  await sleep(500);
  await shot('lost-at-1920');
  await b.send('Emulation.setDeviceMetricsOverride', { width: WIDTH, height: HEIGHT, deviceScaleFactor: 1, mobile: false });
  await sleep(500);
  // A reload with the banner up.
  await evaluate('location.reload()');
  await sleep(1500);
  await waitFor(READY, 'the page after a reload', 30000);
  await sleep(1500);
  await shot('lost-after-reload');
  // A reload replays the fight from its start (252's odd.mjs), then the summary again.
  const back = (await exists('[data-testid="battle-summary"]')) || (await exists('[data-testid="battle-canvas"]'));
  check(back, 'after a reload the fight (or its summary) is back');
  check(!(await exists('#takeover-pause')), 'no Pause/Resume beside the fall\'s fight');
  if (!back && (await exists('[data-testid="battle-canvas"]'))) {
    await evaluate(`document.querySelector('[data-battle-speed="8"]')?.click()`);
    await waitFor(`!!document.querySelector('[data-testid="battle-ending"]')`, 'the replayed wave ends', 180000);
  }
  // Continue, double-clicked.
  await evaluate(`(() => { const c = document.querySelector('[data-testid="arrival-continue"]'); c?.click(); c?.click(); })()`);
  await sleep(1000);
  await shot('after-continue');
  await clearModals({ until: async () => Number((await text('[data-testid="calendar-strip"]'))?.match(/Timeline (\d+)/)?.[1] ?? 0) >= 2 });
  await clearModals();
  await page.speed(0);
  await shot('timeline-2');
  // B: a near-even fleet, the fight in the takeover (Buildings open as it starts).
  await panel('buildings');
  await toBattle(EVEN);
  await shot('even-start');
  await evaluate(`document.querySelector('[data-battle-speed="8"]')?.click()`);
  await waitFor(`!document.querySelector('[data-testid="arrival-continue"]')?.disabled && !!document.querySelector('[data-testid="battle-summary"]')`, 'the even wave ends', 180000);
  await sleep(800);
  const root = (await exists('[data-testid="battle-ending"] [data-testid="battle-summary"]')) ? '[data-testid="battle-ending"]' : '[data-testid="arrival-battle"]';
  const head = (await text(`${root} .space-result-head`)) ?? (await text('[data-testid="battle-ending"]')) ?? '';
  await shot('even-ended');
  await readSummary('even', root, null);
  console.log(`  even: ${head.slice(0, 80)}`);
} catch (e) {
  failures.push(String(e));
  console.log(`FAIL ${e.message}`);
  await shot('error').catch(() => {});
} finally {
  const errs = b.errors;
  for (const e of errs) console.log(`  console: ${e}`);
  await b.close();
}
console.log(failures.length ? `RESULT: ${failures.length} FAIL` : 'RESULT: ok');
process.exit(failures.length ? 1 : 0);
