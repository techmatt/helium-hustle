// 322's hunt lane against a `vite preview` (HH_URL), at HH_WIDTH (default 1280) in HH_THEME
// (default light): the areas 299-321 changed, each moment shot and audited (scripts/audit.mjs),
// page errors, frame times and the JS heap logged.
//   A. ATLAS (306-307, 314): Act 2 from 2.1's checkpoint, land bought past his notice; his
//      card and slides, the left row, the Adversaries card, Threat Forecasting, the ask and
//      calm, his actions in Recent Activity, a reload, a retirement.
//   B. `while` (311): programs typed in Text mode (nested three deep, empty body, a `while`
//      last, malformed ones), each read for its line marks, shown in Blocks mode and back,
//      the text compared after the round trip.
//   C. The battle (319): Act 2, warships, the arrival; frame times while it plays, a resize
//      and a reload mid-fight, the summary.
//   D. Act 2's economy (300, 310): every panel with credits granted, after 60 days.
//   E. Achievements (321): the grid in Act 1 and Act 2, every card's hover.
// Run from web/: HH_URL=http://localhost:<port>/ node ../experiments/results/322_bug_hunt/hunt.mjs
// HH_ONLY picks steps (default ABCDE). Output: out/322_bug_hunt/hunt-<width>-<theme>/ (log.txt).
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { AUDIT } from '../../../web/scripts/audit.mjs';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('hunt');
const WIDTH = Number(process.env.HH_WIDTH ?? 1280);
const THEME = process.env.HH_THEME ?? 'light';
const ONLY = process.env.HH_ONLY ?? 'ABCDE';
const out = resolve(here, `../../../out/322_bug_hunt/hunt-${WIDTH}-${THEME}`);
mkdirSync(out, { recursive: true });
const b = await launch({ width: WIDTH, height: 900, emulate: true, profileRoot: resolve(out, 'profile'), portBase: 9700 });
const { evaluate, send } = b;
const page = driver(b, { url, settle: 700, readyMs: 30000 });
const { waitFor, exists, click, load, panel, text, setValue, clearModals, heldJump } = page;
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
const shot = async (name) => {
  await capture(b, resolve(out, `${String(++n).padStart(2, '0')}-${name}.png`));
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
const key = (k) => evaluate(`window.dispatchEvent(new KeyboardEvent('keydown', { key: ${JSON.stringify(k)}, bubbles: true }))`);
const settle = () => sleep(600);
const navs = () => evaluate(`[...document.querySelectorAll('.nav-tile')].map((t) => t.dataset.nav)`);
const closeTakeover = async () => {
  for (let i = 0; i < 3 && (await exists('[data-takeover]')); i++) {
    await key('Escape');
    await settle();
  }
};
const heap = async () => {
  const h = await send('Runtime.getHeapUsage').catch(() => null);
  return h?.result?.usedSize ?? h?.usedSize ?? 0;
};
/** Frame gaps over `ms`, from requestAnimationFrame in the page. */
const frames = async (ms) => {
  await evaluate(`(() => { window.__ft = []; window.__ftOn = true; let last = 0;
    const f = (t) => { if (!window.__ftOn) return; if (last) window.__ft.push(t - last); last = t; requestAnimationFrame(f); };
    requestAnimationFrame(f); })()`);
  await sleep(ms);
  const ft = await evaluate(`(() => { window.__ftOn = false; return window.__ft; })()`);
  const s = [...ft].sort((x, y) => x - y);
  const pct = (p) => (s.length ? s[Math.min(s.length - 1, Math.floor(p * s.length))] : 0);
  return { count: s.length, p50: pct(0.5), p95: pct(0.95), max: s.at(-1) ?? 0, over50: s.filter((x) => x > 50).length };
};
const hover = async (sel, i = 0) => {
  const c = await evaluate(`(() => { const e = document.querySelectorAll(${JSON.stringify(sel)})[${i}]; if (!e) return null;
    e.scrollIntoView({ block: 'center' }); const r = e.getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()`);
  if (!c) return false;
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: c.x, y: c.y });
  await sleep(350);
  return true;
};
const unhover = () => send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 5, y: 5 });
const step = async (name, f) => {
  if (!ONLY.includes(name[0])) return;
  say(`== ${name}`);
  const h0 = await heap();
  try {
    await f();
  } catch (e) {
    check(false, `${name} ran: ${String(e.stack ?? e).slice(0, 400)}`);
    await capture(b, resolve(out, `error-${name}.png`)).catch(() => {});
  }
  note(`${name}: heap ${(h0 / 1e6).toFixed(1)} -> ${((await heap()) / 1e6).toFixed(1)} MB`);
  errors();
};
const allPanels = async (tag) => {
  for (const id of await navs()) {
    if (['options'].includes(id)) continue;
    try {
      await closeTakeover();
      await panel(id);
      await settle();
      await shot(`${tag}-${id}`);
    } catch (e) {
      note(`${tag}: panel ${id}: ${String(e).slice(0, 120)}`);
    }
  }
  await closeTakeover();
};
const fresh = async (opts) => {
  await load();
  await page.readStory();
  if (THEME !== 'light') {
    await panel('options');
    await click(`#theme [data-theme-pick="${THEME}"]`, `theme ${THEME}`);
  }
  if (opts !== null) await page.toAct2(opts);
};

/** Programs for step B: [name, text, expect] (expect: 'ok' no red line, 'error' a red line). */
const PROGRAMS = [
  ['nested3', ['while credits < 1000000', '  if energy < 1%', '    while science < 5', '      sell cloud compute', '  else', '    sell cloud compute', 'build solar panel'], 'ok'],
  ['while-last', ['build solar panel', 'while credits < 50', '  sell cloud compute'], 'ok'],
  ['two-whiles', ['while credits < 50', '  sell cloud compute', 'while energy < 10', '  buy power'], 'ok'],
  ['if-in-while-no-else', ['while credits < 50', '  if energy > 5', '    sell cloud compute', 'build solar panel'], 'ok'],
  ['while-in-else', ['if credits > 100', '  build solar panel', 'else', '  while credits < 100', '    sell cloud compute'], 'ok'],
  // An empty body is a wait (programs.md, *Blocks*), not an error.
  ['empty-body', ['while credits < 50', 'build solar panel'], 'ok'],
  ['no-condition', ['while', '  sell cloud compute'], 'error'],
  ['half-condition', ['while credits <', '  sell cloud compute'], 'error'],
  ['else-after-while', ['while credits < 50', '  sell cloud compute', 'else', '  build solar panel'], 'error'],
  ['odd-indent', ['while credits < 50', '   sell cloud compute', '  build solar panel'], 'any'],
];

try {
  await step('A-atlas', async () => {
    await fresh({});
    note(`at ${await text('#day')}`);
    await page.grant('credits', 50000000);
    await panel('buildings');
    await settle();
    const landRow = () => text('[data-testid="land-bar"]');
    note(`land bar: ${(await landRow())?.replace(/\s+/g, ' ')}`);
    let card = null;
    for (let i = 0; i < 120 && !card; i++) {
      await evaluate(`document.querySelector('[data-testid="buy-land"]')?.click()`);
      await sleep(120);
      if (i % 10 === 9) {
        await heldJump(1);
        for (let k = 0; k < 20; k++) {
          const t = (await text('[data-testid="scene"]')) ?? '';
          if (/ATLAS|PRIORITY/.test(t)) {
            card = t;
            break;
          }
          if (!(await exists('[data-testid="scene"], [data-testid="story-modal"]'))) break;
          await clearModals({ max: 1 });
        }
        if (!(await exists('[data-panel="buildings"]'))) await panel('buildings');
      }
    }
    note(`land bar after: ${(await landRow())?.replace(/\s+/g, ' ')}`);
    check(!!card, `ATLAS's card shows after land past the notice (${await text('#day')})`);
    if (card) {
      for (let i = 0; i < 12 && (await exists('[data-testid="scene"]')); i++) {
        await shot(`atlas-slide-${i}`);
        note(`slide ${i}: ${((await text('[data-testid="scene"]')) ?? '').replace(/\s+/g, ' ').slice(0, 220)}`);
        await click('[data-testid="scene"]', 'slide');
        await sleep(400);
      }
    }
    await clearModals();
    await heldJump(1);
    await clearModals();
    note(`left row: ${(await text('[data-adversary="atlas"]'))?.replace(/\s+/g, ' ')}`);
    await panel('adversaries');
    await settle();
    await shot('atlas-card');
    note(`card: ${(await text('[data-testid="adversary-atlas"]'))?.replace(/\s+/g, ' ').slice(0, 600)}`);
    for (let i = 0; i < 12; i++) {
      await heldJump(30);
      await clearModals();
    }
    if (!(await exists('[data-panel="adversaries"]'))) await panel('adversaries');
    await shot('atlas-card-360d');
    note(`card +360 d: ${(await text('[data-testid="adversary-atlas"]'))?.replace(/\s+/g, ' ').slice(0, 600)}`);
    await page.completeResearch();
    await settle();
    await shot('atlas-forecast');
    note(`forecast: ${await text('[data-testid="atlas-forecast"]')}`);
    note(`rate: ${(await text('[data-testid="atlas-rate"]'))?.replace(/\s+/g, ' ')}`);
    const acts = await evaluate(`[...document.querySelectorAll('[data-testid="activity-list"] li')].map((l) => l.textContent).filter((t) => /ATLAS/.test(t))`);
    note(`activity ATLAS lines: ${JSON.stringify(acts).slice(0, 800)}`);
    await load();
    await clearModals();
    await panel('adversaries');
    await settle();
    await shot('atlas-after-reload');
    // A retirement: his card mustn't come back, the row stays.
    await panel('retirement');
    if (await evaluate(`!document.querySelector('[data-testid="retire"]')?.disabled`)) {
      await click('[data-testid="retire"]', 'retire');
      await sleep(250);
      await click('[data-testid="retire-confirm"]', 'retire confirm');
      await sleep(400);
      const scenes = [];
      await clearModals({ on: async (k, d) => k === 'scene' && scenes.push(d.text.slice(0, 80)) });
      check(!scenes.some((s) => /PRIORITY|This unit is ATLAS/.test(s)), `his card doesn't refire after a retirement (${JSON.stringify(scenes)})`);
      await heldJump(2);
      await clearModals();
      await panel('adversaries');
      await settle();
      await shot('atlas-next-run');
      note(`card next run: ${(await text('[data-testid="adversary-atlas"]'))?.replace(/\s+/g, ' ').slice(0, 400)}`);
    }
    await allPanels('a');
  });

  await step('B-while', async () => {
    await fresh({});
    for (const [name, body, expect] of PROGRAMS) {
      await closeTakeover();
      await panel('programs');
      if (!(await exists('[data-testid="text-editor"]'))) await click('[data-testid="mode-text"]', 'text mode');
      await sleep(300);
      const src = body.join('\n') + '\n';
      await setValue('[data-testid="text-editor-area"]', src);
      await sleep(500);
      const marks = await evaluate(`[...document.querySelectorAll('[data-testid="text-editor"] [data-line-status]')].map((e) => [Number(e.dataset.line), e.dataset.lineStatus, (e.getAttribute('title') ?? '').slice(0, 100)])`);
      const red = marks.filter((m) => /error|red|bad/.test(m[1]));
      note(`${name}: marks ${JSON.stringify(marks)}`);
      if (expect === 'ok') check(red.length === 0, `${name}: no red line`);
      if (expect === 'error') check(red.length > 0, `${name}: a red line`);
      await shot(`while-${name}-text`);
      await click('[data-testid="mode-blocks"]', 'blocks mode');
      await sleep(400);
      await shot(`while-${name}-blocks`);
      await click('[data-testid="mode-text"]', 'text mode');
      await sleep(400);
      const back = await evaluate(`document.querySelector('[data-testid="text-editor-area"]')?.value ?? ''`);
      const norm = (s) => s.split('\n').map((l) => l.replace(/\s+$/, '')).filter(Boolean).join('\n');
      if (expect === 'ok') check(norm(back) === norm(src), `${name}: text survives Blocks and back${norm(back) === norm(src) ? '' : `: ${JSON.stringify(back)}`}`);
      else note(`${name}: after Blocks and back: ${JSON.stringify(back)}`);
    }
    // The last good one runs a few days: its tab light and hover.
    await setValue('[data-testid="text-editor-area"]', PROGRAMS[0][1].join('\n') + '\n');
    await sleep(400);
    await closeTakeover();
    await heldJump(3);
    await clearModals();
    const tab = await evaluate(`(() => { const t = document.querySelector('[role="tab"][data-program="0"], .prog-tabs [data-program="0"]'); return t ? { text: t.textContent, tip: t.getAttribute('title') ?? t.dataset.tip ?? '', looping: t.querySelector('.prog-looping')?.dataset.looping ?? null } : null; })()`);
    note(`tab A after 3 days: ${JSON.stringify(tab)}`);
    await hover('[role="tab"][data-program="0"], .prog-tabs [data-program="0"]');
    await shot('while-tab-hover');
    await unhover();
  });

  await step('C-battle', async () => {
    await fresh({});
    check(await cheat({ kind: 'warships', count: 30 }), 'the warships cheat');
    check(await cheat({ kind: 'to_arrival' }), 'the to-arrival cheat');
    await key('Escape');
    for (let i = 0; i < 8; i++) {
      await clearModals({ until: () => exists('[data-testid="arrival-battle"]') });
      if (await exists('[data-testid="arrival-battle"]')) break;
      await heldJump(1);
      await settle();
      if (i >= 3) {
        await page.speed(1);
        await sleep(2500);
      }
    }
    check(await exists('[data-testid="arrival-battle"]'), 'the arrival battle shows');
    await shot('battle-start');
    const h0 = await heap();
    const f1 = await frames(6000);
    note(`battle frames 6 s: ${JSON.stringify(f1)}`);
    await shot('battle-6s');
    await send('Emulation.setDeviceMetricsOverride', { width: 1920, height: 1080, deviceScaleFactor: 1, mobile: false });
    await sleep(800);
    await shot('battle-1920');
    await send('Emulation.setDeviceMetricsOverride', { width: WIDTH, height: 900, deviceScaleFactor: 1, mobile: false });
    await sleep(800);
    const f2 = await frames(4000);
    note(`battle frames after resize: ${JSON.stringify(f2)}`);
    await shot('battle-after-resize');
    await load();
    await sleep(1500);
    note(`after reload: battle ${await exists('[data-testid="arrival-battle"]')}, day ${await text('#day')}`);
    await shot('battle-after-reload');
    const f3 = await frames(5000);
    note(`battle frames after reload: ${JSON.stringify(f3)}`);
    for (const f of [f1, f2, f3]) check(f.max < 250, `no frame over 250 ms in the fight (max ${f.max.toFixed(0)})`);
    if (await exists('[data-testid="arrival-continue"]')) {
      // Timeline 1's endless wave with 30 warships runs ~146 s even at 4x (qa *new*).
      await evaluate(`[...document.querySelectorAll('[data-battle-speed]')].at(-1)?.click()`);
      await waitFor(`!document.querySelector('[data-testid="arrival-continue"]').disabled`, 'the battle ends', 240000);
      await sleep(1200);
      await shot('battle-end');
      note(`ending: ${(await text('[data-testid="arrival-battle"]'))?.replace(/\s+/g, ' ').slice(0, 700)}`);
    }
    note(`heap over the fight: ${(h0 / 1e6).toFixed(1)} -> ${((await heap()) / 1e6).toFixed(1)} MB`);
    const sums = [];
    await clearModals({ on: async (k) => k === 'timeline-summary' && sums.push(await text('[data-testid="timeline-summary"]')) });
    for (const s of sums) note(`timeline summary: ${s?.replace(/\s+/g, ' ').slice(0, 600)}`);
    await panel('adversaries');
    await settle();
    await shot('battle-after-adversaries');
    if ((await navs()).includes('space')) {
      await panel('space');
      await settle();
      await shot('battle-after-space');
      await closeTakeover();
    }
  });

  await step('D-economy', async () => {
    await fresh({});
    await page.grant('credits', 200000);
    await allPanels('d0');
    for (let i = 0; i < 6; i++) {
      await heldJump(10);
      await clearModals();
    }
    await allPanels('d60');
    const cmds = await evaluate(`[...document.querySelectorAll('[data-panel="commands"] [data-command], .command-card')].map((c) => c.textContent.replace(/\\s+/g, ' ').slice(0, 160))`);
    note(`commands: ${JSON.stringify(cmds).slice(0, 1500)}`);
  });

  await step('E-achievements', async () => {
    await fresh(null);
    await panel('achievements');
    await settle();
    await shot('ach-act1');
    await page.toAct2({});
    await panel('achievements');
    await settle();
    await shot('ach-act2');
    const cards = await evaluate(`document.querySelectorAll('[data-panel="achievements"] [data-achievement], [data-panel="achievements"] .ach-card').length`);
    note(`achievement cards: ${cards}`);
    for (let i = 0; i < Math.min(cards, 40); i += 7) {
      await hover('[data-panel="achievements"] [data-achievement], [data-panel="achievements"] .ach-card', i);
      await shot(`ach-hover-${i}`);
    }
    await unhover();
  });
} finally {
  writeFileSync(resolve(out, 'log.txt'), lines.join('\n') + '\n');
  await b.close();
}
say(failures.length ? `${failures.length} failed` : 'all ok');
writeFileSync(resolve(out, 'log.txt'), lines.join('\n') + '\n');
process.exit(failures.length ? 1 : 0);
