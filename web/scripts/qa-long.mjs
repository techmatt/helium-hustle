// qa.mjs's two long looks at one page, no pass over the game: a first visit left at 1x (HH_PACE) and
// a career played for minutes (HH_LONG). Each takes `{ launch, outDir, url }` (`launch()`: a browser at
// the first width) and returns `{ report, failures }`. Also the limits both files hold a page to.
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { READY, q, sleep } from './cdp.mjs';
import { FRAMES } from './audit.mjs';

/** Act 1's fastest speed: 50x and 200x wait for their researches (docs/rulings/game.md,
 * *Speed*), which only scenario everything's career holds. */
export const FAST = 10;
/** The longest frame gap, in ms, while the page shows. */
export const FRAME_MS = 250;
/** The most a pass's heap may grow. */
export const HEAP_GROWTH_MB = 40;
/** HH_LONG's player: '' (Sell Cloud Compute in a program) or the live autoplayer's Player
 * (HH_AUTOPLAY=strong|skilled|medium|casual: cheats on, Off and On again every 3 minutes). */
const AUTOPLAY = process.env.HH_AUTOPLAY ?? '';

/** HH_PACE=<seconds>: a first visit left at 1x for that long, untouched but for a story
 * page turned every 10 s, a screenshot every 15 s and the day each time: what a new
 * player sees while reading, at real speed. */
export async function pace(seconds, { launch, outDir, url }) {
  const dir = resolve(outDir, 'pace');
  mkdirSync(dir, { recursive: true });
  const b = await launch();
  await b.send('Page.navigate', { url });
  const t0 = Date.now();
  const days = [];
  // The opening's scene and story modal hold the clock (074): a slide or page turned every 10 s, as a reader
  // would, so the clock gets to run (before 090 it sat at Day 0 throughout).
  let lastTurn = Date.now();
  for (let i = 0; Date.now() - t0 < seconds * 1000; i++) {
    while (Date.now() - t0 < i * 15_000) {
      await sleep(1000);
      if (Date.now() - lastTurn >= 10_000) {
        lastTurn = Date.now();
        await b.evaluate(`document.querySelector('[data-testid="story-next"], [data-testid="scene"]')?.click()`).catch(() => {});
      }
    }
    const d = await b.evaluate(`document.getElementById('day')?.textContent ?? ''`).catch(() => '');
    days.push(`${Math.round((Date.now() - t0) / 1000)} s: ${d}`);
    const r = await b.send('Page.captureScreenshot', { format: 'png' });
    writeFileSync(resolve(dir, `${String(i).padStart(2, '0')}.png`), Buffer.from(r.result.data, 'base64'));
  }
  const errs = b.errors.splice(0);
  b.close();
  console.log(`pace: ${days.join(', ')}${errs.length ? `; errors: ${errs.join(' | ')}` : ''}`);
  return { report: { days, errors: errs }, failures: errs.length };
}

/** HH_LONG=<minutes>: one career played that long at 10x (Sell Cloud Compute in Program
 * 1, every summary continued, a reload every 2 minutes, the theme flipped every 3): each
 * minute the JS heap, the DOM size, the save's size and the worst frame gap; a finding
 * on heap or DOM growth past the first minute's, a frame gap, a save over 2 MB or an error. */
export async function longRun(minutes, { launch, outDir, url }) {
  const dir = resolve(outDir, 'long');
  mkdirSync(dir, { recursive: true });
  const b = await launch();
  const { evaluate, send } = b;
  const findings = [];
  const rows = [];
  const until = async (expr, ms = 30000) => {
    for (const end = Date.now() + ms; Date.now() < end; await sleep(100)) if (await evaluate(expr)) return true;
    return false;
  };
  const js = (s) => evaluate(`(() => { ${s} })()`);
  const open = async () => {
    await evaluate('window.__stale = true');
    await send('Page.navigate', { url });
    await until('!window.__stale');
    await until(READY);
    await evaluate(FRAMES);
  };
  await open();
  await js(`for (let i = 0; i < 40; i++) document.querySelector('[data-testid="story-next"]')?.click()`);
  if (AUTOPLAY) {
    // Cheats on (the toolbar's gate), the player picked; the loop below keeps it On.
    await js(`document.querySelector('.nav-tile[data-nav="menu"]').click()`);
    await sleep(200);
    await js(`document.querySelector('[data-testid="menu-tab-settings"]')?.click()`);
    await sleep(200);
    await js(`document.querySelector('[data-testid="debug"] .fold-head')?.click()`);
    await sleep(200);
    await js(`const c = document.getElementById('cheats-toggle'); if (c && !c.checked) c.click();`);
    await sleep(200);
    await js(`const s = document.getElementById('autoplay-player'); if (s) { s.value = ${q(AUTOPLAY)}; s.dispatchEvent(new Event('change', { bubbles: true })); }`);
  } else {
    await js(`document.querySelector('.nav-tile[data-nav="commands"]').click()`);
    await sleep(200);
    await js(`document.querySelector('[data-testid="add-cloud_compute"]')?.click()`);
  }
  await js(`document.querySelector('#speeds button[data-speed="${FAST}"]').click()`);
  const t0 = Date.now();
  let lastReload = t0;
  let lastTheme = t0;
  let minute = 0;
  while (Date.now() - t0 < minutes * 60_000) {
    await sleep(2000);
    // Story texts, summaries and an empty program: as a player would.
    await js(`if (document.querySelector('[data-testid="scene"]')) document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
      for (let i = 0; i < 40; i++) document.querySelector('[data-testid="story-next"]')?.click();
      document.querySelector('[data-testid="continue"]')?.click();
      document.querySelector('[data-testid="arrival-continue"]')?.click();
      document.querySelector('[data-testid="continue-timeline"]')?.click();
      if (${!AUTOPLAY}) {
        if (!document.querySelector('.lines li') && document.querySelector('[data-panel="commands"]')) document.querySelector('[data-testid="add-cloud_compute"]')?.click();
        if (!document.querySelector('[data-panel="commands"]')) document.querySelector('.nav-tile[data-nav="commands"]')?.click();
      } else if (document.getElementById('autoplay')?.dataset.on === '0') document.getElementById('autoplay-toggle')?.click();
      if (document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed !== '${FAST}') document.querySelector('#speeds button[data-speed="${FAST}"]')?.click();`);
    if (Date.now() - lastTheme > 180_000) {
      lastTheme = Date.now();
      await js(`localStorage.setItem('hh.theme', document.documentElement.dataset.theme === 'dark' ? 'light' : 'dark'); document.documentElement.dataset.theme = localStorage.getItem('hh.theme')`);
      // The autoplayer Off (a checkpoint saved) and the loop's next pass On again.
      if (AUTOPLAY) await js(`document.getElementById('autoplay-toggle')?.click()`);
    }
    if (Date.now() - lastReload > 120_000) {
      lastReload = Date.now();
      await open();
    }
    if (Date.now() - t0 < (minute + 1) * 60_000) continue;
    minute++;
    await send('HeapProfiler.collectGarbage').catch(() => {});
    const heap = (await send('Runtime.getHeapUsage')).result?.usedSize ?? 0;
    const row = await evaluate(`(() => { const g = window.__qaFrames; const w = g ? g.worst : 0; if (g) g.worst = 0;
      return { day: document.getElementById('day').textContent, run: document.getElementById('run').textContent,
        nodes: document.getElementsByTagName('*').length, saveKb: Math.round((localStorage.getItem('hh.save') ?? '').length / 1024),
        checkpointsKb: Math.round((localStorage.getItem('hh.checkpoints') ?? '').length / 1024), autoplay: document.getElementById('autoplay')?.dataset.on ?? '-',
        notice: (document.getElementById('notice')?.textContent ?? '').slice(0, 80), worstFrame: Math.round(w) }; })()`);
    rows.push({ minute, heapMb: Math.round(heap / 1e5) / 10, ...row });
    const r = await send('Page.captureScreenshot', { format: 'png' });
    writeFileSync(resolve(dir, `${String(minute).padStart(2, '0')}.png`), Buffer.from(r.result.data, 'base64'));
    console.log(`long: ${JSON.stringify(rows.at(-1))}`);
  }
  const errs = b.errors.splice(0);
  b.close();
  const first = rows[0];
  const last = rows.at(-1);
  if (first && last) {
    if (last.heapMb - first.heapMb > HEAP_GROWTH_MB / 2) findings.push(`heap grew ${first.heapMb} -> ${last.heapMb} MB`);
    if (last.nodes > first.nodes * 2 + 200) findings.push(`DOM grew ${first.nodes} -> ${last.nodes} elements`);
    if (last.saveKb > 2048) findings.push(`the save is ${last.saveKb} KB`);
    // localStorage holds about 5 MB (UTF-16: ~2.5 M characters on some browsers).
    for (const r of rows) if (r.saveKb + r.checkpointsKb > 4096) findings.push(`minute ${r.minute}: the save and checkpoints hold ${r.saveKb + r.checkpointsKb} KB`);
    for (const r of rows) if (/could not|failed/i.test(r.notice)) findings.push(`minute ${r.minute}: notice "${r.notice}"`);
    if (AUTOPLAY && rows.every((r) => r.day === first.day && r.run === first.run)) findings.push('the autoplayer never moved the day');
    for (const r of rows) if (r.worstFrame > FRAME_MS) findings.push(`minute ${r.minute}: a ${r.worstFrame} ms frame gap`);
  }
  for (const e of errs) findings.push(`console: ${e}`);
  for (const f of findings) console.log(`  long: ${f}`);
  return { report: { rows, findings }, failures: findings.length };
}
