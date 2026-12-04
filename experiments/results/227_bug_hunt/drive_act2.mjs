// 227's long-run round on Act 2, against a `vite preview` (HH_URL): from 1.6's saved
// checkpoint, its quest completed (2120), the live autoplayer (skilled) plays on at
// HH_DRIVE_SPEED (default 10) for HH_DRIVE_MIN minutes (default 8), the way a player leaves
// it running: every ~20 s the screen's modals are read through as a player would (the
// arrival's battle watched to its end), an Earth Tech "Pick one" waiting is picked (its first
// part), and Earth Tech, Space, the Timeline panel and the Cortex (once shown) are shot in
// turn. Logged each sample: the year, timeline, run, quest, JS heap, DOM nodes, save size and
// the worst frame gap since the last sample; console errors at the end.
// Shots and drive.json in out/227_bug_hunt/drive/. Run from web/:
//   HH_URL=http://localhost:54004/ node ../experiments/results/227_bug_hunt/drive_act2.mjs
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { READY, capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check');
const out = resolve(here, '../../../out/227_bug_hunt/drive');
mkdirSync(out, { recursive: true });
const MINUTES = Number(process.env.HH_DRIVE_MIN ?? 8);
const SPEED = process.env.HH_DRIVE_SPEED ?? '10';
const b = await launch({ width: 1920, height: 1000, profileRoot: resolve(out, 'profile') });
const { evaluate, send } = b;
const { waitFor, exists, click, setValue, load, cheats } = driver(b, { url, settle: 700, readyMs: 30000 });
let n = 0;
const shot = (name) => capture(b, resolve(out, `${String(++n).padStart(3, '0')}-${name}.png`));
const FRAMES = `(() => { if (window.__f) return; window.__f = { last: performance.now(), worst: 0 };
  const loop = (t) => { if (!document.hidden) window.__f.worst = Math.max(window.__f.worst, t - window.__f.last); window.__f.last = t; requestAnimationFrame(loop); };
  requestAnimationFrame(loop); })()`;
const where = () =>
  evaluate(`({ year: Number(document.querySelector('[data-testid="calendar-year"]')?.textContent ?? -1),
    timeline: Number((document.querySelector('[data-testid="calendar-strip"]')?.textContent ?? '').match(/Timeline (\\d+)/)?.[1] ?? -1),
    run: document.getElementById('run')?.textContent ?? '', quest: document.querySelector('[data-testid="quest"]')?.dataset.quest ?? null,
    dom: document.getElementsByTagName('*').length, save: (localStorage.getItem('hh.save') ?? '').length,
    worst: Math.round(window.__f?.worst ?? 0), autoplay: document.getElementById('autoplay')?.dataset.on,
    speed: document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed ?? null })`);
const screen = () =>
  evaluate(`(() => {
    const has = (s) => !!document.querySelector(s);
    if (has('[data-testid="arrival-continue"]')) return 'arrival';
    if (has('[data-testid="timeline-summary"]')) return 'timeline-summary';
    if (has('[data-testid="scene"]')) return 'scene';
    if (has('[data-testid="story-modal"]')) return 'story';
    if (has('[data-testid="summary"]')) return 'run-summary';
    return 'game';
  })()`);
const seenModal = new Set();
/** Reads through what holds the screen, a shot of each kind's first. */
const clear = async () => {
  for (let i = 0; i < 80; i++) {
    const s = await screen();
    if (s === 'game') return;
    const id = s === 'story' ? `story-${await evaluate(`document.querySelector('[data-testid="story-modal"]').dataset.quest`)}` : s;
    if (!seenModal.has(id)) {
      seenModal.add(id);
      await shot(id);
    }
    if (s === 'arrival') {
      await waitFor(`!document.querySelector('[data-testid="arrival-continue"]')?.disabled`, 'the battle ends', 150000);
      await click('[data-testid="arrival-continue"]');
    } else if (s === 'timeline-summary') await click('[data-testid="continue-timeline"]');
    else if (s === 'scene') await click('[data-testid="scene"]');
    else if (s === 'story') await click('[data-testid="story-next"]');
    else await click('[data-testid="continue"]');
    await sleep(300);
  }
};
const open = async (tile, sel) => {
  if (!(await exists(`.nav-tile[data-nav="${tile}"]`))) return false;
  await click(`.nav-tile[data-nav="${tile}"]`);
  await sleep(300);
  return exists(sel);
};
const esc = async () => {
  await send('Input.dispatchKeyEvent', { type: 'keyDown', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27 });
  await send('Input.dispatchKeyEvent', { type: 'keyUp', key: 'Escape', code: 'Escape', windowsVirtualKeyCode: 27 });
  await sleep(200);
};
const rows = [];
const notes = [];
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
  await evaluate(FRAMES);
  // Earth Tech: Industry ticked, the funnel up three steps (a player's first look).
  if (await open('earth_lab', '[data-takeover="earth_lab"]')) {
    await click('[data-testid="et-emblem-industry"]').catch(() => notes.push('no Industry emblem'));
    for (let i = 0; i < 3; i++) await click('[data-testid="et-funnel-up"]').catch(() => {});
    await sleep(300);
    await shot('earth-tech-set');
    await esc();
  }
  await click('#autoplay-toggle');
  await sleep(300);
  await click(`#speeds button[data-speed="${SPEED}"]`).catch(() => notes.push(`no ${SPEED}x`));
  const t0 = Date.now();
  let k = 0;
  while (Date.now() - t0 < MINUTES * 60_000) {
    await sleep(20_000);
    await clear();
    // A waiting "Pick one": its first part, as a player would.
    if (await open('earth_lab', '[data-takeover="earth_lab"]')) {
      const picked = await evaluate(`(() => { const p = document.querySelector('.et-part[role="button"]'); if (!p) return null; const id = p.dataset.part; p.dispatchEvent(new MouseEvent('click', { bubbles: true })); return id; })()`);
      if (picked) {
        await sleep(300);
        await shot(`picked-${picked}`);
      }
      await esc();
    }
    const views = [['earth_lab', '[data-takeover="earth_lab"]'], ['space', '[data-takeover="space"]'], ['timeline', '[data-panel="timeline"]']];
    const [tile, sel] = views[k++ % views.length];
    if (await open(tile, sel)) {
      const w = await where();
      await shot(`${tile}-${w.timeline}-${w.year}`);
      if (tile !== 'timeline') await esc();
    }
    if (k % 4 === 0 && (await exists('[data-takeover-button="cortex"]'))) {
      await click('[data-takeover-button="cortex"]');
      await sleep(600);
      const w = await where();
      await shot(`cortex-${w.timeline}-${w.year}`);
      await esc();
    }
    const h = await send('Runtime.getHeapUsage');
    const w = await where();
    await evaluate('window.__f.worst = 0');
    const row = { s: Math.round((Date.now() - t0) / 1000), ...w, heapMb: Math.round((h.result?.usedSize ?? 0) / 1e5) / 10 };
    rows.push(row);
    console.log(JSON.stringify(row));
    // The autoplayer off (a stall, a refused option) or the clock stopped is worth a look.
    // A run summary's Continue plays the new run at 1x (Matt, 117): back to the drive's speed.
    if (w.autoplay === '1' && w.speed !== '0' && w.speed !== SPEED) await click(`#speeds button[data-speed="${SPEED}"]`).catch(() => {});
    if (w.autoplay !== '1' || w.speed === '0') {
      notes.push(`at ${row.s} s: autoplay ${w.autoplay}, speed ${w.speed}`);
      await shot('stopped');
      if (w.autoplay !== '1') await click('#autoplay-toggle');
      await click(`#speeds button[data-speed="${SPEED}"]`).catch(() => {});
    }
  }
} catch (e) {
  notes.push(`stopped: ${String(e?.stack ?? e).slice(0, 300)}`);
  await shot('error').catch(() => {});
} finally {
  notes.push(...b.errors.map((e) => `console: ${e}`));
  writeFileSync(resolve(out, 'drive.json'), JSON.stringify({ rows, notes }, null, 1));
  for (const x of notes) console.log(`note: ${x}`);
  b.close();
}
