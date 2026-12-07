// 280's rerun of 252's odd.mjs (its route into Act 2 now the driver's toAct2: 252's Set current
// quest qcountdown has no saved checkpoint since).
// Output in out/280_bug_hunt/. 252's text:
// 252's odd-input round on the new Act 2 screens (246-250), against a `vite preview` (HH_URL),
// at HH_WIDTH (default 1280). Cheats on, from 2.1's saved checkpoint (2120):
//   A. the Timeline view's Retire hovered, then Esc: the bottom bar's "retire now" goes too;
//   B. Earth Tech's funnel + mashed past 100% and − past 0: it stops at each end, the rate
//      reads as the engine's;
//   C. (after D, in timeline 2) 40 warships by the cheat, the calendar to the arrival: wave 1 on the Space screen;
//      Space, 3, Esc and a nav tile mid-fight change nothing; no Pause/Resume button; a
//      reload mid-fight brings the fight back with the clock held; Continue plays on;
//   D. (before C) timeline 1's own fleet at the arrival: the fall's fight shows the
//      fallen timeline's last day behind it (the bottom bar's year 2200 or later, not 2100);
//      a reload mid-fight keeps both; the fall's story keeps it; the timeline summary and
//      after it timeline 2 in 2100.
// Each step audited (scripts/audit.mjs) and shot to out/280_bug_hunt/odd/. Run from web/:
//   HH_URL=http://localhost:52898/ node ../experiments/results/280_bug_hunt/odd.mjs
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { AUDIT } from '../../../web/scripts/audit.mjs';
import { READY, capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('odd');
const out = resolve(here, '../../../out/280_bug_hunt/odd');
mkdirSync(out, { recursive: true });
const WIDTH = Number(process.env.HH_WIDTH ?? 1280);
const b = await launch({ width: WIDTH, height: 900, emulate: true, profileRoot: resolve(out, 'profile'), portBase: 9600 });
const { evaluate, send } = b;
const page = driver(b, { url, settle: 700, readyMs: 30000 });
const { waitFor, exists, click, setValue, load, cheats } = page;
const failures = [];
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures.push(what);
};
let n = 0;
const shot = async (name) => {
  await capture(b, resolve(out, `${String(++n).padStart(2, '0')}-${name}.png`));
  for (const f of await evaluate(AUDIT)) console.log(`  audit ${name}: ${f.kind}: ${f.what}`);
};
const text = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.textContent ?? null`);
const year = () => evaluate(`Number(document.querySelector('[data-testid="calendar-year"]')?.textContent ?? -1)`);
const timeline = () => evaluate(`Number((document.querySelector('[data-testid="calendar-strip"]')?.textContent ?? '').match(/Timeline (\\d+)/)?.[1] ?? -1)`);
const speedOn = () => evaluate(`document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed ?? null`);
const screen = () =>
  evaluate(`(() => {
    const has = (s) => !!document.querySelector(s);
    if (has('[data-testid="arrival-battle"]')) return 'arrival';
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
const esc = () => key('Escape', 'Escape', 27);
const hover = async (sel) => {
  const p = await evaluate(`(() => { const e = document.querySelector(${JSON.stringify(sel)}); if (!e) return null; const r = e.getBoundingClientRect(); return { x: r.x + r.width / 2, y: r.y + r.height / 2 }; })()`);
  if (!p) return false;
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: p.x, y: p.y });
  await sleep(300);
  return true;
};
/** Clicks through scenes, story pages and run summaries (not a battle or the timeline summary). */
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
const toBattle = async () => {
  for (let i = 0; i < 200; i++) {
    const s = await clear();
    if (s === 'arrival' || s === 'timeline-summary') return s;
    await jump(i < 3 ? 1 : 30);
  }
  return screen();
};
// Either frame: the Space screen's result banner, or the old panel before any scout (its
// Continue in the head, enabled at the end).
const ENDED = '[data-testid="arrival-continue"]:not([disabled])';
const battleEnds = () => waitFor(`!!document.querySelector('${ENDED}')`, 'the battle ends', 180000);
const battleContinue = () => click(ENDED);

try {
  await load();
  await clear();
  await page.toAct2();
  await clear();
  await jump(1);
  await clear();
  await evaluate(`document.querySelector('#speeds button[data-speed="0"]')?.click()`);

  // A. The retire preview after Esc.
  await click('.nav-tile[data-nav="timeline"]');
  await sleep(400);
  check(await hover('[data-testid="tl-retire"]'), 'the Timeline view has a Retire button');
  check(await exists('[data-testid="calendar-retire"]'), 'hovered, the bottom bar previews the retirement');
  await esc();
  await sleep(300);
  check(!(await exists('[data-testid="calendar-retire"]')), `after Esc the preview is gone (${await text('[data-testid="calendar-strip"]')})`);
  await shot('after-esc');

  // B. The funnel mashed.
  await click('.nav-tile[data-nav="earth_lab"]');
  await sleep(400);
  for (let i = 0; i < 15; i++) await evaluate(`document.querySelector('[data-testid="et-funnel-up"]')?.click()`);
  await sleep(300);
  const up = await text('[data-testid="et-funnel"]');
  const upDisabled = await evaluate(`document.querySelector('[data-testid="et-funnel-up"]')?.disabled ?? null`);
  check(/100%/.test(up ?? ''), `+ mashed stops at 100% (${up}; + disabled ${upDisabled})`);
  await shot('funnel-100');
  for (let i = 0; i < 15; i++) await evaluate(`document.querySelector('[data-testid="et-funnel-down"]')?.click()`);
  await sleep(300);
  const down = await text('[data-testid="et-funnel"]');
  check(/(^|\D)0%/.test(down ?? ''), `− mashed stops at 0% (${down})`);
  console.log(`notice after mashing: ${(await text('#notice')) ?? 'none'}`);
  await esc();

  // D. The fall: timeline 1's own small fleet against wave 1 (to_arrival).
  await evaluate(`window.hhDebug.cheat({ kind: 'to_arrival' })`);
  await sleep(300);
  const s2 = await toBattle();
  console.log(`next: ${s2} in ${await year()}, timeline ${await timeline()}`);
  if (s2 === 'arrival') {
    await sleep(1500);
    const behind = await text('[data-testid="calendar-strip"]');
    check((await timeline()) === 1 && (await year()) >= 2199, `behind the fall's fight, the fallen timeline: ${behind}`);
    await shot('fall-fight');
    await load();
    await sleep(1000);
    const behind2 = await text('[data-testid="calendar-strip"]');
    check((await screen()) === 'arrival' && (await timeline()) === 1, `a reload mid-fall: ${await screen()}, ${behind2}`);
    await shot('fall-reloaded');
    await battleEnds();
    await shot('fall-result');
    await battleContinue();
    await sleep(800);
    const st = await screen();
    console.log(`after the fall's Continue: ${st}, ${await text('[data-testid="calendar-strip"]')}`);
    if (st === 'scene' || st.startsWith('story:')) {
      check((await timeline()) === 1, `behind the fall's story: ${await text('[data-testid="calendar-strip"]')}`);
      await shot('fall-story');
      await load();
      await sleep(800);
      check((await timeline()) === 1, `a reload on the fall's story keeps it: ${await screen()}, ${await text('[data-testid="calendar-strip"]')}`);
    }
    for (let i = 0; i < 20 && (await screen()) !== 'timeline-summary'; i++) {
      const s = await screen();
      if (s === 'scene') await click('[data-testid="scene"]');
      else if (s.startsWith('story:')) await click('[data-testid="story-next"]');
      else break;
      await sleep(400);
    }
    check((await screen()) === 'timeline-summary', `the timeline summary (${await screen()})`);
    await shot('timeline-summary');
    await click('[data-testid="continue-timeline"]');
    await sleep(800);
    check((await timeline()) === 2 && (await year()) === 2100, `then timeline 2 in 2100 (${await text('[data-testid="calendar-strip"]')})`);
    await shot('timeline-2');
  } else check(false, `no fall's fight (${s2})`);

  // C. Wave 1 won on the Space screen, with odd input and a reload mid-fight.
  await clear();
  await evaluate(`window.hhDebug.cheat({ kind: 'warships', count: 40 })`);
  await evaluate(`window.hhDebug.cheat({ kind: 'to_arrival' })`);
  await sleep(300);
  check((await toBattle()) === 'arrival', `wave 1's fight holds the screen (${await screen()})`);
  await sleep(1200);
  check(await exists('[data-takeover="space"] [data-testid="arrival-battle"]'), 'fought on the Space screen');
  check(!(await exists('#takeover-pause')), 'no Pause/Resume button mid-fight');
  await shot('wave1');
  const y1 = await year();
  await key(' ', 'Space', 32);
  await key('3', 'Digit3', 51);
  await esc();
  await click('.nav-tile[data-nav="buildings"]');
  await sleep(300);
  check(await exists('[data-takeover="space"] [data-testid="arrival-battle"]'), 'Space, 3, Esc and a nav tile leave the fight up');
  check((await speedOn()) === '0', `the clock held mid-fight (${await speedOn()})`);
  await load();
  await sleep(1000);
  check((await screen()) === 'arrival', `a reload mid-fight brings it back (${await screen()})`);
  check((await speedOn()) === '0', `the clock held after the reload (${await speedOn()})`);
  check((await year()) === y1, `the calendar didn't move (${y1} -> ${await year()})`);
  await shot('wave1-reloaded');
  await battleEnds();
  const r1 = await text('[data-testid="battle-ending"], .battle-ending');
  check(/beaten/i.test(r1 ?? ''), `wave 1 beaten by 40 warships (${r1})`);
  await shot('wave1-result');
  await battleContinue();
  await sleep(600);
  check(!(await exists('[data-testid="arrival-battle"]')), 'Continue closes the fight');

} catch (e) {
  failures.push(String(e?.stack ?? e).slice(0, 300));
  console.log(`FAIL ${String(e).slice(0, 300)}`);
  await capture(b, resolve(out, 'failure.png')).catch(() => {});
} finally {
  for (const e of b.errors) {
    console.log(`console: ${e}`);
    failures.push(`console: ${e}`);
  }
  console.log(failures.length ? `ODD FAILED (${failures.length})` : 'ODD OK');
  b.close();
}
