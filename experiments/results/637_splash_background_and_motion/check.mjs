// 637's browser checks of the splash screen's motion, against a `vite preview` (HH_URL), a part a browser:
//   watch [<size 0|1> <dark|light>]   ten minutes and more of the splash's clock, sped up, at both sizes in both themes: the excavator
//            never over the title, the menu or a building, one thing moving at a time, the pieces on their places
//   pages    every page of the splash at seven window sizes: the excavator hides where one covers its ground
//   still [<size 0|1>]   reduced motion: two screenshots a minute apart are the same, no timer; the setting turned
//            on and off with the splash open
//   stop     a hidden tab holds the clock; after Continue nothing of the splash is left running
//   looks    screenshots, and a strip of moments (crops of the painting)
//   load     the time to a splash ready to play: HH_URL, the same with reduced motion, and HH_BASE (another
//            build's preview), and both with the painting blocked, turn by turn
//   idle     the processor time of the whole browser over an idle splash, the same three
// Run from web/: HH_URL=http://localhost:<port>/ node ../experiments/results/637_splash_background_and_motion/check.mjs <part>
// Each size and theme can run beside the others; load and idle alone, on a quiet box.
// Output: out/637_splash_background_and_motion/check/.
import { spawnSync } from 'node:child_process';
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const out = resolve(here, '../../../out/637_splash_background_and_motion/check');
mkdirSync(out, { recursive: true });
const PART = process.argv[2] ?? '';
const url = pageUrl('check');
let failures = 0;
const say = (s) => console.log(`${PART}: ${s}`);
const check = (ok, what, got = '') => {
  say(`${ok ? 'ok  ' : 'FAIL'} ${what}${got === '' ? '' : ` (${typeof got === 'string' ? got : JSON.stringify(got)})`}`);
  if (!ok) failures++;
};
const ALL = [[1280, 720], [2560, 1330]];
const ONE = process.argv[3];
const SIZES = ONE === undefined ? ALL : [ALL[Number(ONE)]];
const T = (id) => `[data-testid="${id}"]`;
const SPLASH = `document.querySelector('${T('splash')}')?.dataset.started === '1' && document.querySelector('.splash-stage')?.dataset.doing !== undefined`;

// Counts the page's own intervals, so a check can tell one left running.
const COUNT = `(() => {
  const set = window.setInterval, clear = window.clearInterval;
  window.__timers = new Map();
  window.setInterval = (f, ms, ...a) => { const id = set(f, ms, ...a); window.__timers.set(id, ms); return id; };
  window.clearInterval = (id) => { window.__timers.delete(id); clear(id); };
  let hidden = false;
  Object.defineProperty(document, 'hidden', { get: () => hidden });
  Object.defineProperty(document, 'visibilityState', { get: () => (hidden ? 'hidden' : 'visible') });
  window.__hide = (v) => { hidden = v; document.dispatchEvent(new Event('visibilitychange')); };
})();`;

let ports = { watch: 14000, pages: 20000, still: 22000, stop: 26000, looks: 28000, load: 30000, idle: 34000 }[PART] + 1000 * Number(ONE ?? 0) + (process.argv[4] === 'light' ? 2000 : 0);
async function open({ width = 1280, height = 720, speed = 1, reduced = false, emulate = true, at = url } = {}) {
  const b = await launch({ width, height, emulate, profileRoot: resolve(out, `profile-${PART}${process.argv.slice(3).join('')}`), portBase: (ports += 500), splash: true });
  const d = driver(b, { url: at, settle: 400, readyMs: 30000 });
  await b.send('Page.addScriptToEvaluateOnNewDocument', { source: `window.hhSplashSpeed = ${speed}; ${PART === 'load' || PART === 'idle' ? '' : COUNT}` });
  const motion = (on) => b.send('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-reduced-motion', value: on ? 'reduce' : 'no-preference' }] });
  await motion(reduced);
  const visit = async (until = SPLASH) => {
    await b.evaluate('window.__stale = true');
    await b.send('Page.navigate', { url: at });
    await d.waitFor(`!window.__stale && (${until})`, 'the visit', 30000);
  };
  const size = (w, h) => b.send('Emulation.setDeviceMetricsOverride', { width: w, height: h, deviceScaleFactor: 1, mobile: false });
  /** A late career in slot 1, so the splash has its Continue and a full row. */
  const career = async () => {
    await visit(`document.querySelector('${T('splash')}')?.dataset.started === '1'`);
    await d.click(T('slot-new-1'));
    await sleep(200);
    await d.click(T('mode-start'));
    await d.waitFor(`!!document.querySelector('.nav-tile')`, 'the game', 30000);
    await sleep(500);
    await d.clearModals({ pause: 60 });
    await d.speed(0);
    await d.namedCheckpoint('mid_act2');
    await d.clearModals({ pause: 60 });
    await d.speed(0);
    await sleep(1500);
  };
  return { ...b, d, b, visit, size, motion, career, click: d.click, shot: (n) => capture(b, resolve(out, `${n}.png`)) };
}

// The buildings' boxes in the 2560 x 1440 painting: habitat, pad with its tower, refinery with the rest.
const BUILDINGS = [[1050, 980, 1532, 1236], [1544, 938, 1926, 1206], [1946, 770, 2520, 1262]];
/** Every step, in the page: what the pieces do, and what the excavator touches. */
const WATCH = `(() => {
  const w = (window.__watch = { steps: 0, doing: {}, over: [], both: 0, crossings: 0, x: [1e9, -1e9], y: [1e9, -1e9], sky: [1e9, 1e9, -1e9, -1e9], lights: {} });
  const q = (s) => document.querySelector(s);
  let was = null;
  const ob = new MutationObserver(() => {
    const st = q('.splash-stage'), ex = q('.splash-excavator'), sh = q('.splash-shuttle');
    if (!st || !ex) return;
    const s = st.getBoundingClientRect();
    const pct = (r) => [(r.left - s.left) / s.width * 100, (r.top - s.top) / s.height * 100, (r.right - s.left) / s.width * 100, (r.bottom - s.top) / s.height * 100];
    const parts = [...ex.querySelectorAll('img')].map((i) => i.getBoundingClientRect());
    const box = { left: Math.min(...parts.map((r) => r.left)), top: Math.min(...parts.map((r) => r.top)), right: Math.max(...parts.map((r) => r.right)), bottom: Math.max(...parts.map((r) => r.bottom)) };
    const hit = (r) => r.left < box.right && r.right > box.left && r.top < box.bottom && r.bottom > box.top;
    const shown = !ex.classList.contains('is-covered');
    const title = document.createRange(); title.selectNodeContents(q('.splash-title'));
    for (const [n, r] of [['title', title.getBoundingClientRect()], ...[...q('.splash-scroll').children].slice(1).map((c) => ['menu', c.getBoundingClientRect()]), ...${JSON.stringify(BUILDINGS)}.map(([a, b, c, d]) => ['building', { left: s.left + a / 2560 * s.width, top: s.top + b / 1440 * s.height, right: s.left + c / 2560 * s.width, bottom: s.top + d / 1440 * s.height }])])
      if (shown && hit(r)) w.over.push(n);
    const p = pct(box);
    w.x = [Math.min(w.x[0], p[0]), Math.max(w.x[1], p[2])];
    w.y = [Math.min(w.y[0], p[1]), Math.max(w.y[1], p[3])];
    const now = { x: ex.dataset.transform, arm: ex.lastElementChild.dataset.transform, sky: Number(sh.dataset.opacity) > 0, doing: st.dataset.doing };
    if (now.sky) {
      const i = pct(sh.firstElementChild.getBoundingClientRect());
      w.sky = [Math.min(w.sky[0], i[0]), Math.min(w.sky[1], i[1]), Math.max(w.sky[2], i[2]), Math.max(w.sky[3], i[3])];
    }
    if (was && now.doing === was.doing && (now.x !== was.x) + (now.arm !== was.arm) + now.sky > 1) w.both++;
    if (was && now.sky && !was.sky) w.crossings++;
    for (const l of document.querySelectorAll('.splash-light')) { const v = Number(l.dataset.opacity), r = (w.lights[l.dataset.light] ??= [1, 0]); r[0] = Math.min(r[0], v); r[1] = Math.max(r[1], v); }
    w.doing[now.doing] = (w.doing[now.doing] ?? 0) + 1;
    w.steps++;
    was = now;
  });
  // The one attribute every step writes last.
  ob.observe(q('.splash-stage'), { attributes: true, attributeFilter: ['data-doing'] });
})()`;

const round = (a) => a.map((v) => Math.round(v * 10) / 10);
const parts = {
  async watch() {
    const SPEED = 20;
    const p = await open({ speed: SPEED });
    await p.career();
    for (const theme of process.argv[4] ? [process.argv[4]] : ['dark', 'light']) {
      for (const [w, h] of SIZES) {
        const name = `${theme} ${w}x${h}`;
        await p.evaluate(`localStorage.setItem('hh.theme', '${theme}')`);
        await p.size(w, h);
        await p.visit();
        await p.evaluate(WATCH);
        // A second of the clock a step at this speed.
        await p.d.waitFor('window.__watch.steps > 620', 'ten minutes of its clock', 90_000);
        const r = await p.evaluate('window.__watch');
        check(r.steps > 600, `${name}: over ten minutes of its clock`, `${r.steps} s, ${JSON.stringify(r.doing)}`);
        check(r.over.length === 0, `${name}: the excavator over no title, menu or building`, r.over.slice(0, 3));
        check(r.both === 0, `${name}: one thing moves at a time`, r.both);
        check(r.crossings >= 2, `${name}: shuttles crossed`, `${r.crossings}, within ${round(r.sky)} percent`);
        check(Object.values(r.lights).every(([a, z]) => z - a > 0.4 && z < 0.8), `${name}: every light swells and sinks, none to dark`);
        check(r.x[0] >= 20 && r.x[1] <= 40 && r.y[0] >= 74.7 && r.y[1] <= 81.5, `${name}: it kept to its ground in the painting`, `${round(r.x)} by ${round(r.y)} percent`);
      }
    }
    return p;
  },

  async pages() {
    const p = await open();
    await p.career();
    for (const [w, h] of [...SIZES, [1440, 900], [1920, 1080], [2048, 1152], [1280, 1330], [2560, 720]]) {
      await p.size(w, h);
      await p.visit();
      const seen = {};
      const look = async (page) => {
        await sleep(900);
        seen[page] = await p.evaluate(`(() => {
          const e = document.querySelector('.splash-excavator'), s = document.querySelector('.splash-stage').getBoundingClientRect();
          const top = s.top + s.height * 0.762, bottom = s.top + s.height * 0.812, left = s.left + s.width * 0.2, right = s.left + s.width * 0.4;
          const hit = [...document.querySelector('.splash-scroll').children].some((c) => { const r = c.getBoundingClientRect(); return r.left < right && r.right > left && r.top < bottom && r.bottom > top; });
          return { shown: getComputedStyle(e.firstElementChild).opacity === '1', hit };
        })()`);
      };
      await look('home');
      await p.click(T('slot-delete-1'));
      await look('delete asked');
      await p.click(T('splash-open-settings'));
      await look('settings');
      await p.click(T('splash-back'));
      await p.click(T('splash-open-about'));
      await look('about');
      await p.click(T('splash-back'));
      await p.click(T('slot-new-2'));
      await look('mode view');
      await p.click(T('splash-back'));
      await look('home again');
      const bad = Object.entries(seen).filter(([, v]) => v.hit && v.shown);
      check(bad.length === 0, `${w}x${h}: hidden where a page covers its ground; shown on`, Object.entries(seen).filter(([, v]) => v.shown).map(([k]) => k).join(', '));
      if (SIZES.some(([a, b]) => a === w && b === h)) check(seen.home.shown && seen['home again'].shown, `${w}x${h}: shown beside the home menu`);
    }
    return p;
  },

  async still() {
    const p = await open({ reduced: true });
    for (const [w, h] of SIZES) {
      await p.size(w, h);
      await p.visit();
      await sleep(1500);
      const shot = async () => (await p.send('Page.captureScreenshot', { format: 'png' })).result.data;
      const a = await shot();
      await p.shot(`still-${w}`);
      await sleep(60_000);
      check((await shot()) === a, `${w}x${h}: two screenshots a minute apart are the same`);
      check(!(await p.evaluate('[...window.__timers.values()].includes(50)')), `${w}x${h}: no timer runs`);
    }
    const at = () => p.evaluate(`[...document.querySelectorAll('.splash-light')].map((l) => l.dataset.opacity).join()`);
    await p.motion(false);
    await sleep(1500);
    check(/0\.[1-9]/.test(await at()), 'the setting turned off: it moves');
    await p.motion(true);
    await sleep(300);
    check(!/0\.0*[1-9]/.test(await at()), 'turned on again: still, as painted', await at());
    return p;
  },

  async stop() {
    const p = await open();
    await p.career();
    await p.visit();
    const state = () => p.evaluate(`[...document.querySelectorAll('.splash-light')].map((l) => l.dataset.opacity).join() + document.querySelector('.splash-excavator').dataset.transform`);
    const timers = () => p.evaluate('[...window.__timers.values()]');
    check((await timers()).filter((v) => v === 50).length === 1, 'one timer moves it', await timers());
    await p.evaluate('window.__hide(true)');
    const a = await state();
    await sleep(3000);
    check((await state()) === a && !(await timers()).includes(50), 'a hidden tab: nothing moves, no timer');
    await p.evaluate('window.__hide(false)');
    await sleep(100);
    const near = await p.evaluate(`Number(document.querySelector('.splash-light').dataset.opacity)`);
    check(Math.abs(near - Number(a.split(',')[0])) < 0.05, 'shown again: it goes on from where it was');
    await sleep(1500);
    check((await state()) !== a && (await timers()).filter((v) => v === 50).length === 1, 'and moves, on one timer');
    await p.click(T('splash-continue'));
    await p.d.waitFor(`!!document.querySelector('.nav-tile')`, 'the game', 30000);
    await sleep(500);
    await p.d.speed(0);
    await sleep(500);
    check(!(await timers()).includes(50), 'after Continue: no timer of it', await timers());
    check((await p.evaluate(`document.querySelectorAll('[class*="splash"]').length`)) === 0, 'nothing of it on the page');
    const names = await p.evaluate(`document.getAnimations().map((a) => a.effect?.target?.className ?? '').filter((c) => String(c).includes('splash'))`);
    check(names.length === 0, 'no animation of it');
    return p;
  },

  async looks() {
    const p = await open({ speed: 1 });
    await p.career();
    for (const theme of ['dark', 'light'])
      for (const [w, h] of SIZES) {
        await p.evaluate(`localStorage.setItem('hh.theme', '${theme}')`);
        await p.size(w, h);
        await p.visit();
        await sleep(4000);
        await p.shot(`look-${theme}-${w}`);
      }
    const until = (what) => p.d.waitFor(`document.querySelector('.splash-stage').dataset.doing === '${what}'`, what, 150_000);
    const crop = async (name, x, y, w, h) => capture(p.b, resolve(out, `${name}.png`), { clip: { x, y, width: w, height: h, scale: 1 } });
    await p.size(2560, 1330);
    await p.visit();
    for (let i = 0; i < 4; i++) {
      await crop(`travel-${i}`, 460, 960, 640, 140);
      await sleep(5000);
    }
    await until('dig');
    for (let i = 0; i < 8; i++) {
      await crop(`dig-${i}`, 460, 960, 640, 140);
      await sleep(950);
    }
    await until('shuttle');
    for (let i = 0; i < 5; i++) {
      await sleep(4000);
      await p.shot(`shuttle-${i}`);
    }
    return p;
  },

  async load() {
    const base = process.env.HH_BASE;
    const arms = { motion: await open({ emulate: false }), still: await open({ emulate: false, reduced: true }), base: await open({ emulate: false, at: base }), 'motion, no painting': await open({ emulate: false }), 'base, no painting': await open({ emulate: false, at: base }) };
    const TIME = `new Promise((done) => { const go = () => (document.querySelector('${T('splash')}')?.dataset.started === '1' ? done(performance.now()) : requestAnimationFrame(go)); go(); })`;
    const got = Object.fromEntries(Object.keys(arms).map((k) => [k, { cold: [], warm: [] }]));
    for (const [k, p] of Object.entries(arms)) {
      await p.career();
      await p.send('Network.enable');
      if (k.endsWith('no painting')) await p.send('Network.setBlockedURLs', { urls: ['*behind*', '*a1_end4*'] });
    }
    const turn = Object.entries(arms);
    for (let i = 0; i < 15; i++, turn.push(turn.shift()))
      for (const [k, p] of turn)
        for (const kind of ['cold', 'warm']) {
          await p.send('Network.setCacheDisabled', { cacheDisabled: kind === 'cold' });
          await p.evaluate('window.__stale = true');
          // Away first: a page reached from the splash itself would be a refresh.
          await p.send('Page.navigate', { url: k.startsWith('base') ? base : url });
          await p.d.waitFor(`!window.__stale && !!document.querySelector('${T('splash')}')`, 'the splash', 30000);
          got[k][kind].push(await p.evaluate(TIME));
          await sleep(150);
        }
    const mid = (a) => [...a].sort((x, y) => x - y)[Math.floor(a.length / 2)];
    for (const [k, v] of Object.entries(got)) say(`${k}: cold ${Math.round(mid(v.cold))} ms, warm ${Math.round(mid(v.warm))} ms (medians of ${v.cold.length}; warm ${v.warm.map(Math.round).sort((a, b) => a - b)})`);
    for (const p of Object.values(arms)) p.close();
    return null;
  },

  async idle() {
    const SECS = 20;
    const cpu = () => {
      const r = spawnSync('powershell', ['-NoProfile', '-Command', `(Get-CimInstance Win32_Process | Where-Object { $_.CommandLine -like '*profile-idle*' -and $_.Name -match 'chrome|msedge' } | ForEach-Object { "$($_.ProcessId) $(($_.KernelModeTime + $_.UserModeTime) / 1e7)" })`], { encoding: 'utf8' });
      return new Map(r.stdout.trim().split(/\r?\n/).map((l) => l.split(' ').map(Number)));
    };
    for (const [w, h] of SIZES)
      for (const [name, o] of [['motion', {}], ['still', { reduced: true }], ['base', { at: process.env.HH_BASE }]]) {
        const p = await open({ width: w, height: h, ...o });
        await p.visit(`document.querySelector('${T('splash')}')?.dataset.started === '1'`);
        await sleep(5000);
        await p.send('Performance.enable');
        const main = async () => (await p.send('Performance.getMetrics')).result.metrics.find((m) => m.name === 'TaskDuration').value;
        const [c0, m0, t0] = [cpu(), await main(), Date.now()];
        await sleep(SECS * 1000);
        const [c1, m1, t1] = [cpu(), await main(), Date.now()];
        const secs = (t1 - t0) / 1000;
        // Process by process: one that ended in between takes its time with it.
        const used = [...c1].reduce((n, [id, v]) => n + (v - (c0.get(id) ?? 0)), 0);
        say(`${w}x${h} ${name}: the browser ${((100 * used) / secs).toFixed(1)}% of one core, the page's own thread ${((100 * (m1 - m0)) / secs).toFixed(2)}%`);
        p.close();
        await sleep(1000);
      }
    return null;
  },
};

if (!parts[PART]) throw new Error(`a part: ${Object.keys(parts).join(', ')}`);
const p = await parts[PART]();
if (p) {
  check(p.errors.length === 0, 'no page error', p.errors.slice(0, 3));
  p.close();
}
say(failures ? `${failures} FAILED` : 'all ok');
process.exit(failures ? 1 : 0);
