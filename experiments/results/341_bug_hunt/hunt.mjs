// 341's bug hunt driver: what 330-340 added, against a `vite preview` (HH_URL), cheats on.
// Steps (HH_ONLY, default ABCD):
//   A: timeline 1's arrival wave (a fall) as flocks: the follow camera's framing sampled
//      (`hhDebug.flock()`: craft outside the canvas), frame gaps, a resize to the other width
//      and back mid-wave, a reload mid-wave, Skip mashed, Continue into the fall.
//   B: timeline 2's wave 1 beaten by a strong fleet, then the gap: the Space field's hurt
//      ships (damage that carries, 339), wave 2's picture and its summary.
//   C: Programs (334, 340): the compact instruction list, Blocks rows and the right column's
//      status slots with failing, locked and unknown lines, hovers, both modes.
//   D: Projects (334): every card with the Ships group open.
//   E (HH_ONLY=E, ~1 min): timeline 2's wave 1 watched to its end at real speed, no Skip.
//   F (HH_ONLY=F, ~2 min): the Space field's staged scout fights, frames at 200x, a reload.
// HH_WIDTH (1280), HH_THEME (light). Shots and `log.txt` to out/341_bug_hunt/hunt-<w>-<theme>.
// Run from web/:  HH_URL=http://localhost:57246/ node ../experiments/results/341_bug_hunt/hunt.mjs
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { AUDIT } from '../../../web/scripts/audit.mjs';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('hunt');
const WIDTH = Number(process.env.HH_WIDTH ?? 1280);
const OTHER = WIDTH === 1280 ? 1920 : 1280;
const THEME = process.env.HH_THEME ?? 'light';
const ONLY = process.env.HH_ONLY ?? 'ABCD';
const out = resolve(here, `../../../out/341_bug_hunt/hunt-${WIDTH}-${THEME}`);
mkdirSync(out, { recursive: true });
const b = await launch({ width: WIDTH, height: 900, emulate: true, profileRoot: resolve(out, 'profile'), portBase: 9760 });
const { evaluate, send } = b;
const page = driver(b, { url, settle: 700, readyMs: 30000 });
const { waitFor, exists, click, load, panel, text, setValue, clearModals, toAct2 } = page;
const failures = [];
const lines = [];
const say = (s) => {
  console.log(s);
  lines.push(s);
};
const check = (ok, what) => {
  say(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures.push(what);
};
const note = (what) => say(`note ${what}`);
const flat = (s, n = 600) => (s ?? '').replace(/\s+/g, ' ').trim().slice(0, n);
let n = 0;
const seenAudit = new Set();
let errorsSeen = 0;
const errors = () => {
  const e = b.errors ?? [];
  for (const x of e.slice(errorsSeen)) {
    say(`  page error: ${String(x).slice(0, 300)}`);
    failures.push('page error');
  }
  errorsSeen = e.length;
};
const shot = async (name, audit = true) => {
  await capture(b, resolve(out, `${String(++n).padStart(2, '0')}-${name}.png`));
  if (audit)
    for (const f of await evaluate(AUDIT)) {
      const k = `${f.kind}: ${f.what}`;
      if (seenAudit.has(k)) continue;
      seenAudit.add(k);
      say(`  audit ${name}: ${k}`);
      failures.push(`audit ${name}: ${f.kind}`);
    }
  errors();
};
const cheat = (c) => evaluate(`window.hhDebug.cheat(${JSON.stringify(c)})`);
const settle = () => sleep(600);
const speedTo = (sp) => evaluate(`document.querySelector('#speeds button[data-speed="${sp}"]')?.click()`);
const fastest = () => evaluate(`(() => { const bs = [...document.querySelectorAll('#speeds button[data-speed]')]; const b = bs.at(-1); b?.click(); return b?.dataset.speed ?? null; })()`);
const heap = async () => {
  const h = await send('Runtime.getHeapUsage').catch(() => null);
  return h?.result?.usedSize ?? h?.usedSize ?? 0;
};
const resize = async (w) => {
  await send('Emulation.setDeviceMetricsOverride', { width: w, height: 900, deviceScaleFactor: 1, mobile: false });
  await sleep(700);
};
/** Frame gaps over `ms` and, every 250 ms, the flock camera's framing. */
const watch = async (ms) => {
  await evaluate(`(() => { window.__g = []; window.__f = []; let last = performance.now(); window.__on = true;
    const f = (t) => { window.__g.push(t - last); last = t; if (window.__on) requestAnimationFrame(f); }; requestAnimationFrame(f);
    window.__fi = setInterval(() => { const x = window.hhDebug.flock(); if (x) window.__f.push(x); }, 250); })()`);
  await sleep(ms);
  return evaluate(`(() => { window.__on = false; clearInterval(window.__fi); const g = window.__g.slice(2).sort((a, b) => a - b);
    const f = window.__f; const out = f.filter((x) => x.outside > 0);
    return { frames: g.length, p95: Math.round(g[Math.floor(g.length * 0.95)] ?? 0), max: Math.round(g.at(-1) ?? 0),
      samples: f.length, craftMax: Math.max(0, ...f.map((x) => x.craft)), outsideSamples: out.length,
      worstOutside: out.reduce((m, x) => (x.outside / x.craft > m.r ? { r: x.outside / x.craft, x } : m), { r: 0, x: null }) }; })()`);
};
const hover = async (sel, i = 0) => {
  const c = await evaluate(`(() => { const e = document.querySelectorAll(${JSON.stringify(sel)})[${i}]; if (!e) return null;
    e.scrollIntoView({ block: 'center' }); const r = e.getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()`);
  if (!c) return false;
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: c.x, y: c.y });
  await sleep(350);
  return true;
};
/** Program rows under `list` sampled every 250 ms for 8 s with the game at 3x and credits
 * granted and spent (so build lines flip between "have N" and "needs …"): the rows whose
 * height changed with their status. Returns their count. */
const rowHeights = async (list, name) => {
  await evaluate(`(() => { window.__rows = {}; window.__ri = setInterval(() => {
    for (const li of document.querySelectorAll(${JSON.stringify(list)} + ' li[data-line]')) {
      const k = li.dataset.line; const h = Math.round(li.getBoundingClientRect().height); if (!h) continue;
      const st = li.querySelector('.line-status');
      const geo = [li.querySelector('.line-main'), li.querySelector('.line-logic'), st].map((e) => e ? Math.round(e.getBoundingClientRect().width) + 'x' + Math.round(e.getBoundingClientRect().height) : '-').join(' ');
      const s = (st?.textContent ?? '').trim() + ' [' + geo + ']';
      const r = (window.__rows[k] ??= {}); (r[h] ??= new Set()).add(s); } }, 250); })()`);
  await speedTo(3);
  for (let i = 0; i < 4; i++) {
    await sleep(2000);
    await cheat({ kind: 'grant', resource: i % 2 ? 'circuits' : 'credits', amount: '400' });
  }
  await speedTo(0);
  const rows = await evaluate(`(() => { clearInterval(window.__ri); return Object.entries(window.__rows).map(([k, r]) => [k, Object.entries(r).map(([h, s]) => [Number(h), [...s]])]); })()`);
  const moved = rows.filter(([, hs]) => hs.length > 1);
  note(`${name} row heights: ${JSON.stringify(moved.length ? moved : rows.slice(0, 3))}`);
  return moved.length;
};
const step = async (name, f) => {
  if (!ONLY.includes(name[0])) return;
  say(`== ${name}`);
  const h0 = await heap();
  const t0 = Date.now();
  try {
    await f();
  } catch (e) {
    check(false, `${name} ran: ${String(e.stack ?? e).slice(0, 400)}`);
    await capture(b, resolve(out, `error-${name}.png`)).catch(() => {});
  }
  note(`${name}: ${Math.round((Date.now() - t0) / 1000)} s, heap ${(h0 / 1e6).toFixed(1)} -> ${((await heap()) / 1e6).toFixed(1)} MB`);
  errors();
};
const fresh = async () => {
  await load();
  await settle();
  // The theme as `setTheme` saves it (theme.ts), read as the checkpoint's reload starts.
  await evaluate(`localStorage.setItem('hh.theme', ${JSON.stringify(THEME)})`).catch(() => {});
  await toAct2();
  await clearModals();
  await speedTo(0);
};
/** Read story pages and scenes away. */
const readAway = async () => {
  for (let i = 0; i < 40; i++) {
    if (await exists('[data-testid="scene"]')) await click('[data-testid="scene"]');
    else if (await exists('[data-testid="story-next"]')) await click('[data-testid="story-next"]');
    else break;
    await sleep(700);
  }
};
/** The calendar to the arrival with `ships` warships, until the wave shows. */
const toWave = async (name, ships, { cheatTo = true } = {}) => {
  if (ships) check(await cheat({ kind: 'warships', count: ships }), `${name}: warships`);
  if (cheatTo) check(await cheat({ kind: 'to_arrival' }), `${name}: to the arrival`);
  await settle();
  for (let i = 0; i < 60 && !(await exists('[data-testid="arrival-battle"]')); i++) {
    await readAway();
    await clearModals({ until: () => exists('[data-testid="arrival-battle"]') });
    if (await exists('[data-testid="arrival-battle"]')) break;
    await evaluate(`window.hhDebug.jump(1)`);
    await sleep(900);
  }
  await waitFor(`!!document.querySelector('[data-testid="arrival-battle"]')`, `${name}: the wave`, 15000);
  await readAway();
};
const camera = (name, w) => {
  note(`${name}: ${JSON.stringify(w)}`);
  check(w.samples > 0, `${name}: the flock picture reports frames`);
  check(w.p95 < 50, `${name}: frame p95 ${w.p95} ms (max ${w.max})`);
  check(w.worstOutside.r <= 0.02, `${name}: the camera keeps the craft on the canvas (worst ${(100 * w.worstOutside.r).toFixed(1)}% outside in ${w.outsideSamples}/${w.samples} samples)`);
};

try {
  await step('A flock fall', async () => {
    await fresh();
    // Warships first: the Space tile opens with them.
    check(await cheat({ kind: 'warships', count: 20 }), 'A: warships');
    await settle();
    await panel('space');
    await toWave('A', 0);
    await speedTo(1);
    const w1 = await watch(12000);
    camera('A first 12 s', w1);
    await shot('A-wave-12s');
    await resize(OTHER);
    await shot(`A-wave-at-${OTHER}`);
    const w2 = await watch(3000);
    camera(`A at ${OTHER}`, w2);
    await resize(WIDTH);
    await shot('A-wave-back');
    // A reload mid-wave: the wave comes back (its record is the day's).
    await evaluate('location.reload()');
    await sleep(1500);
    await waitFor(`!!document.querySelector('[data-testid="arrival-battle"]') || !!document.querySelector('.nav-tile')`, 'A: after the reload', 30000);
    await sleep(1500);
    check(await exists('[data-testid="arrival-battle"]'), 'A: the wave is back after a reload');
    await shot('A-after-reload');
    const w3 = await watch(4000);
    camera('A after reload', w3);
    // Skip mashed: one ending, no error.
    for (let i = 0; i < 5; i++) await evaluate(`document.querySelector('[data-testid="battle-skip"]')?.click()`);
    await waitFor(`!!document.querySelector('[data-testid="battle-ending"], .battle-ending, [data-testid="arrival-continue"]:not([disabled])')`, 'A: the ending after Skip', 10000);
    await sleep(1500);
    await shot('A-skipped');
    const w4 = await watch(3000);
    note(`A after Skip: ${JSON.stringify(w4)}`);
    note(`A ending: ${flat(await text('[data-testid="battle-ending"]'), 500)}`);
    await click('[data-testid="arrival-continue"]:not([disabled])', 'continue');
    await sleep(1500);
    await shot('A-fall');
  });

  await step('B kept damage', async () => {
    if (!ONLY.includes('A')) {
      await fresh();
      await toWave('B0', 20);
      await evaluate(`document.querySelector('[data-testid="battle-skip"]')?.click()`);
      await sleep(1000);
      await click('[data-testid="arrival-continue"]:not([disabled])', 'continue');
    }
    // Through the fall into timeline 2.
    for (let i = 0; i < 6; i++) {
      await clearModals({ max: 120 });
      await readAway();
    }
    await speedTo(0);
    note(`B: year ${await page.year()}`);
    await panel('space').catch(() => {});
    await toWave('B1', 60);
    await speedTo(1);
    const w1 = await watch(15000);
    camera('B wave 1', w1);
    await shot('B-wave1-15s');
    await evaluate(`document.querySelector('[data-testid="battle-skip"]')?.click()`);
    await sleep(1500);
    note(`B wave 1 ending: ${flat(await text('[data-testid="battle-ending"]'), 700)}`);
    await shot('B-wave1-ending');
    await click('[data-testid="arrival-continue"]:not([disabled])', 'continue');
    await sleep(1000);
    await clearModals();
    await speedTo(0);
    const hurt = await evaluate(`(() => { const sw = window.hhDebug.swarm(); if (!sw) return null; const s = sw.ships; return { ships: s.length, hurt: s.filter((u) => Number(u.hull) < Number(u.max_hull)).length,
      share: s.reduce((a, u) => a + Number(u.hull), 0) / Math.max(1, s.reduce((a, u) => a + Number(u.max_hull), 0)) }; })()`);
    note(`B after wave 1: ${JSON.stringify(hurt)}`);
    await panel('space').catch(() => {});
    await settle();
    await shot('B-space-after-wave1');
    note(`B space: ${flat(await text('[data-panel="space"], .space'), 900)}`);
    // Half the gap, then the eve of wave 2: the hull mended by a small share only.
    await evaluate(`window.hhDebug.jump(180)`);
    await sleep(1500);
    await clearModals();
    await readAway();
    const mid = await evaluate(`(() => { const s = window.hhDebug.swarm()?.ships ?? []; return s.reduce((a, u) => a + Number(u.hull), 0) / Math.max(1, s.reduce((a, u) => a + Number(u.max_hull), 0)); })()`);
    note(`B hull share mid-gap: ${mid}`);
    await panel('space').catch(() => {});
    await settle();
    await shot('B-space-mid-gap');
    // The cheat reaches wave 1 only: the calendar on to the eve of wave 2.
    for (let i = 0; i < 12 && !(await exists('[data-testid="arrival-battle"]')); i++) {
      await evaluate(`window.hhDebug.jump(15)`);
      await sleep(900);
      await clearModals({ until: () => exists('[data-testid="arrival-battle"]') });
      await readAway();
    }
    await toWave('B2', 0, { cheatTo: false });
    await speedTo(1);
    const w2 = await watch(10000);
    camera('B wave 2', w2);
    await shot('B-wave2-10s');
    await evaluate(`document.querySelector('[data-testid="battle-skip"]')?.click()`);
    await sleep(1500);
    note(`B wave 2 ending: ${flat(await text('[data-testid="battle-ending"]'), 900)}`);
    await shot('B-wave2-ending');
  });

  // E (not in the default set): timeline 2's wave 1 watched to its end at real speed, no Skip:
  // its length, a shot every 20 s, frames and framing throughout.
  await step('E real speed', async () => {
    await fresh();
    await toWave('E0', 20);
    await evaluate(`document.querySelector('[data-testid="battle-skip"]')?.click()`);
    await sleep(1000);
    await click('[data-testid="arrival-continue"]:not([disabled])', 'continue');
    for (let i = 0; i < 6; i++) {
      await clearModals({ max: 120 });
      await readAway();
    }
    await speedTo(0);
    await panel('space').catch(() => {});
    await toWave('E1', 40);
    await speedTo(1);
    const t0 = Date.now();
    let worst = 0;
    // The opening's strip (the lead-in before the first units: no "Regrouping").
    note(`E opening strip: ${flat(await text('[data-testid="battle-theirs"]'), 120)}`);
    check(!(await exists('[data-testid="battle-regroup"]')), 'E: no "Regrouping" before the wave came');
    for (let i = 0; i < 30 && !(await exists('[data-testid="battle-ending"]')); i++) {
      await readAway();
      const w = await watch(10000);
      worst = Math.max(worst, w.worstOutside.r);
      if (w.p95 >= 50) check(false, `E: frame p95 ${w.p95} ms at ${Math.round((Date.now() - t0) / 1000)} s`);
      if (i % 2 === 1) await shot(`E-wave-${Math.round((Date.now() - t0) / 1000)}s`);
    }
    const secs = Math.round((Date.now() - t0) / 1000);
    check(await exists('[data-testid="battle-ending"]'), `E: the wave ends on its own (${secs} s at real speed)`);
    check(worst <= 0.02, `E: the camera keeps the craft on the canvas throughout (worst ${(100 * worst).toFixed(1)}%)`);
    note(`E ending: ${flat(await text('[data-testid="battle-ending"]'), 300)}`);
    await shot('E-ending');
  });

  // F (HH_ONLY=F, ~2 min): the Space field before the arrival (338's `space.ts`): warships in
  // orbit, days on until a scout is hunted, its staged fight shot, frames at the top speed,
  // a reload with the fight on.
  await step('F scout fights', async () => {
    await fresh();
    check(await cheat({ kind: 'warships', count: 10 }), 'F: warships');
    await settle();
    await panel('space');
    const fought = () =>
      evaluate(`(() => { const sw = window.hhDebug.swarm(); if (!sw) return false; const d = sw.day; return sw.ships.some((w) => w.target !== null && d >= w.land && sw.scouts.some((s) => s.number === w.target && d >= s.land)); })()`);
    let on = await fought();
    for (let i = 0; i < 120 && !on; i++) {
      await evaluate(`window.hhDebug.jump(${(await page.year()) < 2160 ? 150 : 5})`);
      await sleep(400);
      await clearModals();
      await readAway();
      await speedTo(0);
      if (!(await exists('[data-testid="space-canvas"]'))) await panel('space').catch(() => {});
      on = await fought();
    }
    check(on, 'F: a scout hunted on the field');
    if (!on) return;
    await speedTo(1);
    for (const t of [1, 2, 3]) {
      await sleep(900);
      await shot(`F-scout-fight-${t}`);
    }
    const top = await fastest();
    const w = await watch(4000);
    check(w.p95 < 50, `F: the field at ${top}x: frame p95 ${w.p95} ms (max ${w.max})`);
    await speedTo(0);
    await evaluate('location.reload()');
    await sleep(2500);
    await waitFor(`!!document.querySelector('.nav-tile')`, 'F: after the reload', 30000);
    await panel('space').catch(() => {});
    await speedTo(1);
    await sleep(1500);
    await shot('F-after-reload');
    await speedTo(0);
  });

  await step('C programs', async () => {
    await fresh();
    await panel('programs');
    await settle();
    await shot('C-programs-blocks');
    if (await exists('[data-testid="mode-text"]')) {
      await click('[data-testid="mode-text"]', 'text mode');
      await sleep(300);
      const prog = ['build solar panel', 'buy power', 'sell cloud compute', 'load pads all', 'launch pads all', 'build data center', 'nonsense line here', 'if credits < 100', '  sell cloud compute'];
      await setValue('[data-testid="text-editor-area"]', prog.join('\n') + '\n');
      await sleep(600);
      await shot('C-programs-text');
      await click('[data-testid="text-editor-apply"]', 'apply');
      await sleep(500);
      await click('[data-testid="mode-blocks"]', 'blocks mode');
      await sleep(400);
    }
    await speedTo(1);
    await sleep(4000);
    await speedTo(0);
    await shot('C-programs-blocks-run');
    const rows = await evaluate(`[...document.querySelectorAll('.block-lines li[data-line]')].map((li) => ({ line: li.dataset.line, h: Math.round(li.getBoundingClientRect().height), status: (li.querySelector('.line-status')?.textContent ?? '').trim(), cls: li.className, title: (li.getAttribute('title') ?? li.dataset.tip ?? '').slice(0, 160) }))`);
    note(`C rows: ${JSON.stringify(rows)}`);
    // Each row's height as its status comes and goes, days running (334, 340: never changes).
    check((await rowHeights('.block-lines', 'C Blocks')) === 0, 'C: Blocks rows keep their height through their statuses');
    for (let i = 0; i < Math.min(6, rows.length); i++) {
      await hover('li[data-line]', i);
      await shot(`C-hover-${i}`, false);
    }
    // The instruction list (334): the compact list, filtered.
    await shot('C-instructions');
    const filt = await exists('[data-testid="instructions-filter"]');
    if (filt) {
      for (const q of ['pads', 'xyz', 'build', 'energy']) {
        await setValue('[data-testid="instructions-filter"]', q);
        await sleep(300);
        await shot(`C-filter-${q}`);
        note(`C filter "${q}": ${flat(await text('.instructions, [data-testid="instructions"]'), 300)}`);
      }
    } else note('C: no instruction filter found');
    // The right column's program rows (340's status slots) with the game running.
    await evaluate(`document.querySelector('[data-takeover] [data-testid="takeover-close"], .takeover-close')?.click()`);
    await evaluate(`window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))`);
    await settle();
    await shot('C-right-column');
    const right = await evaluate(`[...document.querySelectorAll('.lines:not(.block-lines) li[data-line]')].map((li) => ({ h: Math.round(li.getBoundingClientRect().height), status: (li.querySelector('.line-status')?.textContent ?? '').trim(), cut: (() => { const s = li.querySelector('.line-status'); return s ? s.scrollWidth > s.clientWidth + 1 : false; })() }))`);
    note(`C right column rows: ${JSON.stringify(right)}`);
    check((await rowHeights('.lines:not(.block-lines)', 'C right column')) === 0, 'C: the right column rows keep their height through their statuses');
    await speedTo(0);
  });

  await step('D projects', async () => {
    await fresh();
    for (let i = 0; i < 6; i++) {
      await cheat({ kind: 'complete_quest' });
      await clearModals();
      await readAway();
    }
    await cheat({ kind: 'grant', resource: 'credits', amount: '5000000' });
    await panel('projects');
    await settle();
    await shot('D-projects');
    const cards = await evaluate(`[...document.querySelectorAll('.card.project')].map((c) => c.textContent ?? '')`);
    note(`D cards: ${JSON.stringify(cards.map((c) => flat(c, 220)))}`);
  });
} finally {
  writeFileSync(resolve(out, 'log.txt'), lines.join('\n') + '\n');
  await b.close();
}
say(failures.length ? `RESULT: ${failures.length} finding(s): ${[...new Set(failures)].join('; ')}` : 'RESULT: ok');
process.exit(failures.length ? 1 : 0);
