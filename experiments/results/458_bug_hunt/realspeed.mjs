// 458's look at the game at its own speeds: no jumps, no autopilot. From the repo root, against
// a `vite preview`:
//   HH_URL=http://localhost:<port>/ HH_PLAY=new|act2 node experiments/results/458_bug_hunt/realspeed.mjs
// `new`: a first game (`?dev`, so every speed and Programs show). Reads each story page for 1.5 s, writes a first program, buys
//   what it can afford every few seconds; 1x for about 1 minute, then 3x and 10x.
// `act2`: Act 2's timeline 4 at 1x, 10x and 200x, an `until done:` program running, the pages
//   opened over it one after another.
// Prints, per stretch: days played a second, the longest frame gap, page errors. Shots and
// `log.json` go to out/458_bug_hunt/real/<play>/.
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { launch, driver, capture, sleep, q } from '../../../web/scripts/cdp.mjs';
import { AUDIT } from '../../../web/scripts/audit.mjs';

const PLAY = process.env.HH_PLAY ?? 'new';
const here = resolve(`out/458_bug_hunt/real/${PLAY}`);
mkdirSync(here, { recursive: true });
const url = process.env.HH_URL;
if (!url) throw new Error('HH_URL: a vite preview of a static build');
const b = await launch({ width: 1280, height: 800, emulate: true, profileRoot: resolve(here, 'profile'), log: true });
const { evaluate } = b;
const d = driver(b, { url: `${url}?dev`, settle: 500, readyMs: 60000 });

const log = [];
let n = 0;
const shot = (name) => capture(b, resolve(here, `${String(++n).padStart(2, '0')}-${name}.png`));
/** Days played this career: a run's own days start over at a retirement. */
let before = 0;
let last = 0;
const day = async () => {
  const now = await evaluate('window.hhDebug.view().day');
  if (now < last) before += last;
  last = now;
  return before + now;
};
const popup = () => d.exists('[data-testid="story-modal"], [data-testid="scene"], [data-testid="summary"]');
const has = (list, id) => list.includes(id);
const nav = () => evaluate(`[...document.querySelectorAll('.nav-tile')].map((t) => t.dataset.nav)`);

/** Frame gaps from now on; `gaps()` reads the longest and starts over. */
const watchFrames = () =>
  evaluate(`(() => { window.__gap = 0; let last = performance.now(); const f = (t) => { window.__gap = Math.max(window.__gap, t - last); last = t; requestAnimationFrame(f); }; requestAnimationFrame(f); })()`);
const gap = () => evaluate(`(() => { const g = window.__gap; window.__gap = 0; return Math.round(g); })()`);

/** `secs` of play: every 3 s, reads what popped up and does `move()`; a shot every 15 s. */
const stretch = async (name, secs, move) => {
  const [d0, t0] = [await day(), Date.now()];
  const moves = [];
  let shown = 0;
  let paused = 0;
  await gap();
  for (let k = 0; Date.now() - t0 < secs * 1000; k++) {
    if (await popup()) {
      const p0 = Date.now();
      await shot(`${name}-popup`);
      await sleep(1500);
      await d.clearModals({ pause: 1500 });
      paused += Date.now() - p0;
    }
    const did = await move(k);
    if (did) moves.push(did);
    if ((Date.now() - t0) / 15000 >= shown) {
      shown++;
      await shot(name);
      const found = (await evaluate(AUDIT)) ?? [];
      if (found.length) log.push({ name, audit: found.slice(0, 6) });
    }
    await sleep(3000);
    await day();
  }
  const days = (await day()) - d0;
  const played = (Date.now() - t0 - paused) / 1000;
  const row = { name, days, secs: Math.round(played), perSec: +(days / played).toFixed(2), longestGapMs: await gap(), errors: b.errors.splice(0), moves };
  log.push(row);
  console.log(JSON.stringify(row));
};

/** Buys the first thing on sale and affordable, as a new player reads down the page. */
const buy = async (k) => {
  const tiles = await nav();
  const panel = k % 3 === 2 && has(tiles, 'research') ? 'research' : 'buildings';
  if (!has(tiles, panel)) return null;
  await d.panel(panel);
  return evaluate(`(() => {
    const prefix = ${q(panel === 'research' ? 'research-' : 'buy-')};
    const it = [...document.querySelectorAll('.panel [data-testid^="' + prefix + '"]')].filter((e) => e.getAttribute('aria-disabled') === 'false' && e.dataset.testid !== 'buy-land');
    const pick = it[${k} % Math.max(1, it.length)];
    if (!pick) return null;
    pick.click();
    return pick.dataset.testid;
  })()`);
};

const plays = {
  async new() {
    await d.load();
    await sleep(1500);
    await shot('first');
    await d.clearModals({ pause: 1500 });
    await watchFrames();
    await shot('after-story');
    await d.panel('commands');
    const adds = await evaluate(`[...document.querySelectorAll('.panel [data-testid^="add-"]')].filter((e) => !e.disabled).map((e) => e.dataset.testid)`);
    console.log('commands on offer:', adds.join(' '));
    // Work for credits, buy the titanium the first quest's Solar Panel takes.
    for (const a of ['cloud_compute', 'cloud_compute', 'cloud_compute', 'buy_titanium']) {
      await d.pickCommand(a);
      await sleep(200);
      await d.click(`[data-testid="add-${a}"]`);
    }
    await d.speed(1);
    await stretch('1x', 60, buy);
    await d.speed(3);
    await stretch('3x', 45, buy);
    await d.speed(10);
    await stretch('10x', 60, buy);
  },
  async act2() {
    await d.load();
    await d.autoStory();
    await d.clearModals();
    await d.setCheats(true);
    await d.namedCheckpoint('act2_timeline4');
    await d.clearModals();
    await d.speed(0);
    await d.cheat({ kind: 'programming_unlocks' });
    await d.panel('programs');
    await d.click('[data-testid="mode-text"]');
    await sleep(400);
    await evaluate(`(() => { const a = document.querySelector('[data-testid="text-editor-area"]'); a.focus(); a.value = 'until done:\\n  build solar panel up to 40\\n  if credits > 100\\n    research cheapest\\nidle'; a.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertText' })); })()`);
    await sleep(800);
    console.log('text problems:', await evaluate(`[...document.querySelectorAll('[data-testid^="text-editor-err"], .text-errors li')].map((e) => e.textContent).join(' | ')`));
    await watchFrames();
    const ids = await nav();
    const tour = async (k) => {
      const id = ids[k % ids.length];
      if (id === 'menu') return null;
      await d.panel(id);
      await sleep(700);
      await shot(`page-${id}`);
      return id;
    };
    await d.speed(1);
    await stretch('1x', 45, tour);
    await d.speed(10);
    await stretch('10x', 45, tour);
    await d.speed(200);
    await stretch('200x', 45, tour);
  },
};

try {
  await plays[PLAY]();
} catch (e) {
  console.log('STOPPED', String(e?.stack ?? e).slice(0, 800));
  await shot('error').catch(() => {});
} finally {
  writeFileSync(resolve(here, 'log.json'), JSON.stringify(log, null, 1));
  for (const r of log.filter((x) => x.audit)) console.log('AUDIT', JSON.stringify(r));
  console.log('REALSPEED DONE');
  b.close();
  process.exit(0);
}
