// 280's rerun of 252's drive.mjs (its route into Act 2 now the driver's toAct2: 252's Set current
// quest qcountdown has no saved checkpoint since).
// Output in out/280_bug_hunt/. 252's text:
// 252's round on the new Act 2 screens (246-250), against a `vite preview` (HH_URL): from
// 2.1's saved checkpoint (2120), the live autoplayer (skilled, Click through off) plays on at
// HH_DRIVE_SPEED (default 200) for HH_DRIVE_MIN minutes (default 12), at HH_WIDTH (default
// 1280). Every ~15 s: what holds the screen is read through as a player would (each kind's
// first shot), the arrival's battle met with odd input (space, digits, Esc, the takeover's
// Pause/Resume, a resize to 1920 and back, a click on a key-beat banner) and watched to its
// end; a waiting Earth Tech "Pick one" picked (its first part); then Space, Earth Tech and
// the Timeline view in turn, each opened, audited (qa's in-page checks, scripts/audit.mjs)
// and shot, its dropdowns and the income breakdown opened, a node hovered. Also checked each
// sample: a key-beat banner over a takeover's Pause button or a modal. Logged: year,
// timeline, run, heap, DOM nodes, save size, the worst frame gap; console errors at the end.
// Shots and drive.json in out/280_bug_hunt/drive/. Run from web/:
//   HH_URL=http://localhost:52898/ node ../experiments/results/280_bug_hunt/drive.mjs
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { AUDIT, FRAMES } from '../../../web/scripts/audit.mjs';
import { READY, capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('drive');
const out = resolve(here, '../../../out/280_bug_hunt', process.env.HH_DRIVE_OUT ?? 'drive');
mkdirSync(out, { recursive: true });
const MINUTES = Number(process.env.HH_DRIVE_MIN ?? 12);
const SPEED = process.env.HH_DRIVE_SPEED ?? '200';
const WIDTH = Number(process.env.HH_WIDTH ?? 1280);
const b = await launch({ width: WIDTH, height: 900, emulate: true, profileRoot: resolve(out, 'profile'), portBase: 9500 });
const { evaluate, send } = b;
const page = driver(b, { url, settle: 700, readyMs: 30000 });
const { waitFor, exists, click, setValue, load, cheats } = page;
let n = 0;
const shot = (name) => capture(b, resolve(out, `${String(++n).padStart(3, '0')}-${name}.png`));
const findings = [];
const seenFinding = new Set();
const note = (kind, what) => {
  const k = `${kind}|${what}`;
  if (seenFinding.has(k)) return;
  seenFinding.add(k);
  findings.push({ kind, what, at: n });
  console.log(`FINDING ${kind}: ${what}`);
};
const audit = async (when) => {
  for (const f of await evaluate(AUDIT)) note(f.kind, `${when}: ${f.what}`);
};
const where = () =>
  evaluate(`({ year: Number(document.querySelector('[data-testid="calendar-year"]')?.textContent ?? -1),
    timeline: Number((document.querySelector('[data-testid="calendar-strip"]')?.textContent ?? '').match(/Timeline (\\d+)/)?.[1] ?? -1),
    run: document.getElementById('run')?.textContent ?? '',
    dom: document.getElementsByTagName('*').length, save: (localStorage.getItem('hh.save') ?? '').length,
    worst: Math.round(window.__qaFrames?.worst ?? 0), autoplay: document.getElementById('autoplay')?.dataset.on,
    speed: document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed ?? null,
    beats: document.querySelectorAll('[data-testid="beat"]').length })`);
const screen = () =>
  evaluate(`(() => {
    const has = (s) => !!document.querySelector(s);
    if (has('[data-testid="arrival-battle"]')) return 'arrival';
    if (has('[data-testid="timeline-summary"]')) return 'timeline-summary';
    if (has('[data-testid="scene"]')) return 'scene';
    if (has('[data-testid="story-modal"]')) return 'story';
    if (has('[data-testid="summary"]')) return 'run-summary';
    return 'game';
  })()`);
const key = async (k, code = k, vk = 0) => {
  await send('Input.dispatchKeyEvent', { type: 'keyDown', key: k, code, windowsVirtualKeyCode: vk });
  await send('Input.dispatchKeyEvent', { type: 'keyUp', key: k, code, windowsVirtualKeyCode: vk });
  await sleep(150);
};
const esc = () => key('Escape', 'Escape', 27);
const resize = async (w) => {
  await send('Emulation.setDeviceMetricsOverride', { width: w, height: 900, deviceScaleFactor: 1, mobile: false });
  await sleep(400);
};
/** A key-beat banner over something a player would click: the takeover's Pause, a modal. */
const beatCovers = () =>
  evaluate(`(() => {
    const out = [];
    const beats = [...document.querySelectorAll('[data-testid="beat"]')].map((b) => b.getBoundingClientRect());
    if (!beats.length) return out;
    const under = ['#takeover-pause', '.takeover-close', '[data-testid="scene"]', '[data-testid="story-modal"]', '[data-testid="summary"]', '[data-testid="timeline-summary"]', '#speeds'];
    for (const sel of under) for (const el of document.querySelectorAll(sel)) {
      const r = el.getBoundingClientRect();
      if (r.width === 0) continue;
      for (const bb of beats) if (bb.left < r.right && bb.right > r.left && bb.top < r.bottom && bb.bottom > r.top) out.push(sel);
    }
    return [...new Set(out)];
  })()`);
const battleOdd = async () => {
  // Odd input on the battle: space, digits, Esc, the takeover's Pause, a resize.
  const before = await where();
  await key(' ', 'Space', 32);
  await key('3', 'Digit3', 51);
  await esc();
  const pause = await exists('#takeover-pause');
  if (pause) {
    const label = await evaluate(`document.getElementById('takeover-pause').textContent`);
    note('input', `the arrival battle shows the takeover's "${label}" button (the clock is held; it does nothing)`);
    await click('#takeover-pause').catch(() => {});
  }
  await resize(1920);
  await shot('battle-1920');
  await audit('battle at 1920');
  await resize(WIDTH);
  const after = await where();
  if (!(await exists('[data-testid="arrival-battle"]'))) note('input', 'odd input closed the arrival battle');
  if (after.year !== before.year) note('input', `the calendar moved under the battle (${before.year} -> ${after.year})`);
  if (after.speed !== '0') note('input', `the clock runs under the battle (speed ${after.speed})`);
};
const seenModal = new Set();
/** Reads through what holds the screen, a shot of each kind's first. */
const clear = async () => {
  for (let i = 0; i < 80; i++) {
    const s = await screen();
    if (s === 'game') return;
    const id = s === 'story' ? `story-${await evaluate(`document.querySelector('[data-testid="story-modal"]').dataset.quest`)}` : s;
    const first = !seenModal.has(id);
    if (first) {
      seenModal.add(id);
      await shot(id);
      await audit(id);
    }
    const covers = await beatCovers();
    if (covers.length) {
      note('hidden', `a key-beat banner over ${covers.join(', ')} (${id})`);
      await shot(`beat-over-${id}`);
    }
    if (s === 'arrival') {
      await battleOdd();
      const t0 = Date.now();
      await waitFor(`!!document.querySelector('[data-testid="battle-ending"] [data-testid="arrival-continue"]')`, 'the battle ends', 240000);
      const secs = Math.round((Date.now() - t0) / 1000);
      const res = await evaluate(`document.querySelector('[data-testid="battle-ending"]').textContent`);
      console.log(`battle: ${secs} s, ${res}`);
      await shot('battle-result');
      await audit('battle result');
      await click('[data-testid="battle-ending"] [data-testid="arrival-continue"]');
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
  await sleep(400);
  return exists(sel);
};
const hover = async (sel) => {
  const p = await evaluate(`(() => { const e = document.querySelector(${JSON.stringify(sel)}); if (!e) return null; const r = e.getBoundingClientRect(); return { x: r.x + r.width / 2, y: r.y + r.height / 2 }; })()`);
  if (!p) return false;
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: p.x, y: p.y });
  await sleep(350);
  return true;
};
const rows = [];
const views = [
  ['space', '[data-takeover="space"]', async (tag) => {
    await evaluate(`document.querySelectorAll('.space-card-more').forEach((d) => { d.open = true; })`);
    await sleep(300);
    await audit(`${tag} dropdowns open`);
    await shot(`${tag}-open`);
    await evaluate(`document.querySelectorAll('.space-card-more').forEach((d) => { d.open = false; })`);
  }],
  ['earth_lab', '[data-takeover="earth_lab"]', async (tag) => {
    const nodes = await evaluate(`document.querySelectorAll('[data-takeover="earth_lab"] .et-n').length`);
    // The last reached node's hover card, else the first node's.
    for (const sel of ['[data-takeover="earth_lab"] .et-n.et-reached:last-of-type .et-socket', '[data-takeover="earth_lab"] .et-n .et-socket']) {
      if (await hover(sel)) {
        await audit(`${tag} hover`);
        await shot(`${tag}-hover`);
        break;
      }
    }
    if (!nodes) note('text', `${tag}: no Earth Tech nodes found`);
  }],
  ['timeline', '[data-takeover="timeline"]', async (tag) => {
    if (await hover('[data-testid="tl-retire"]')) {
      await audit(`${tag} retire preview`);
      await shot(`${tag}-retire-hover`);
    }
  }],
];
try {
  await load();
  await clear();
  await page.toAct2();
  await clear();
  await evaluate(FRAMES);
  if (await open('earth_lab', '[data-takeover="earth_lab"]')) {
    await click('[data-testid="et-emblem-space"]').catch(() => note('input', 'no Space emblem to tick'));
    for (let i = 0; i < 2; i++) await click('[data-testid="et-funnel-up"]').catch(() => {});
    await sleep(300);
    await audit('earth tech, set');
    await shot('earth-tech-set');
    await esc();
  }
  await evaluate(`(() => { const c = document.getElementById('autoplay-click-through'); if (c && c.checked) c.click(); })()`);
  await click('#autoplay-toggle');
  await sleep(300);
  await click(`#speeds button[data-speed="${SPEED}"]`).catch(() => note('input', `no ${SPEED}x`));
  const t0 = Date.now();
  let k = 0;
  while (Date.now() - t0 < MINUTES * 60_000) {
    await sleep(15_000);
    // A banner over the game view, before modals are read.
    const covers = await beatCovers();
    if (covers.length) note('hidden', `a key-beat banner over ${covers.join(', ')} (game)`);
    await clear();
    if (await open('earth_lab', '[data-takeover="earth_lab"]')) {
      const picked = await evaluate(`(() => { const p = document.querySelector('.et-part[role="button"]'); if (!p) return null; const id = p.dataset.part; p.dispatchEvent(new MouseEvent('click', { bubbles: true })); return id; })()`);
      if (picked) {
        await sleep(300);
        await shot(`picked-${picked}`);
      }
      await esc();
    }
    const [tile, sel, more] = views[k++ % views.length];
    if (await open(tile, sel)) {
      const w = await where();
      const tag = `${tile}-${w.timeline}-${w.year}`;
      await audit(tag);
      await shot(tag);
      await more(tag);
      await esc();
    }
    const h = await send('Runtime.getHeapUsage');
    const w = await where();
    await evaluate('window.__qaFrames && (window.__qaFrames.worst = 0)');
    const row = { s: Math.round((Date.now() - t0) / 1000), ...w, heapMb: Math.round((h.result?.usedSize ?? 0) / 1e5) / 10 };
    rows.push(row);
    console.log(JSON.stringify(row));
    if (w.autoplay === '1' && w.speed !== '0' && w.speed !== SPEED) await click(`#speeds button[data-speed="${SPEED}"]`).catch(() => {});
    if (w.autoplay !== '1' || w.speed === '0') {
      console.log(`at ${row.s} s: autoplay ${w.autoplay}, speed ${w.speed}`);
      if (w.autoplay !== '1') await click('#autoplay-toggle');
      await click(`#speeds button[data-speed="${SPEED}"]`).catch(() => {});
    }
  }
} catch (e) {
  note('stopped', String(e?.stack ?? e).slice(0, 300));
  await shot('error').catch(() => {});
} finally {
  for (const e of b.errors) note('console', e);
  writeFileSync(resolve(out, 'drive.json'), JSON.stringify({ rows, findings }, null, 1));
  console.log(`${findings.length} findings`);
  b.close();
}
