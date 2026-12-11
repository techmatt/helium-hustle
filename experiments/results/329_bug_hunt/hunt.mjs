// 329's hunt lane against a `vite preview` (HH_URL), at HH_WIDTH (default 1280) in HH_THEME
// (default light): the areas 323-328 changed and 322's deferred rows, each moment shot and
// audited (scripts/audit.mjs), page errors, frame times and the JS heap logged.
//   A. The fall and the records (324, 327): Act 2, no fleet, the arrival: the status bar's
//      date behind the fall (322's deferred row), the battle's first frames, the timeline
//      summary's wave line; timeline 2 with 30 warships at its arrival: a won wave, its
//      summary and records, the Timeline view, Achievements' bars.
//   B. Alert and the Telescope (325-326): timeline 1 from the reveal to First Contact,
//      Recent Activity's warship lines and the banners before the first scout, the
//      Ideologies line, the Space screen's Alert, Output and Strength cards.
//   C. Variables (328): the panel (odd numbers typed, a full table), header lines in Text,
//      Blocks read-only, the Blocks switch timed and profiled, a reload, a retirement.
//   D. 322's deferred rows in play: locked building cards' reasons, a capped resource's
//      "to projects" mark, ATLAS's card on a new run's first day.
// Run from web/: HH_URL=http://localhost:<port>/ node ../experiments/results/329_bug_hunt/hunt.mjs
// HH_ONLY picks steps (default ABCD). Output: out/329_bug_hunt/hunt-<width>-<theme>/ (log.txt).
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { AUDIT } from '../../../web/scripts/audit.mjs';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('hunt');
const WIDTH = Number(process.env.HH_WIDTH ?? 1280);
const THEME = process.env.HH_THEME ?? 'light';
const ONLY = process.env.HH_ONLY ?? 'ABCD';
const out = resolve(here, `../../../out/329_bug_hunt/hunt-${WIDTH}-${THEME}`);
mkdirSync(out, { recursive: true });
const b = await launch({ width: WIDTH, height: 900, emulate: true, profileRoot: resolve(out, 'profile'), portBase: 9740 });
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
/** Starts recording frame gaps (requestAnimationFrame in the page). */
const framesOn = () =>
  evaluate(`(() => { window.__ft = []; window.__ftOn = true; let last = 0;
    const f = (t) => { if (!window.__ftOn) return; if (last) window.__ft.push(t - last); last = t; requestAnimationFrame(f); };
    requestAnimationFrame(f); })()`);
const framesOff = async () => {
  const ft = await evaluate(`(() => { window.__ftOn = false; return window.__ft ?? []; })()`);
  const s = [...ft].sort((x, y) => x - y);
  const pct = (p) => (s.length ? s[Math.min(s.length - 1, Math.floor(p * s.length))] : 0);
  return { count: s.length, first: ft.slice(0, 5).map((x) => Math.round(x)), p50: pct(0.5), p95: pct(0.95), max: Math.round(s.at(-1) ?? 0), over50: s.filter((x) => x > 50).length };
};
const frames = async (ms) => {
  await framesOn();
  await sleep(ms);
  return framesOff();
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
const statusDate = () => text('#day');
/** Reaches the arrival by cheat and waits for its battle takeover. */
const toBattle = async () => {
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
  return exists('[data-testid="arrival-battle"]');
};
/** Plays the battle on screen to its end at its top speed. */
const battleToEnd = async (tag) => {
  if (!(await exists('[data-testid="arrival-continue"]'))) return;
  await evaluate(`[...document.querySelectorAll('[data-battle-speed]')].at(-1)?.click()`);
  await waitFor(`!document.querySelector('[data-testid="arrival-continue"]').disabled`, 'the battle ends', 300000);
  await sleep(1200);
  await shot(`${tag}-battle-end`);
  note(`${tag} ending: ${flat(await text('[data-testid="arrival-battle"]'), 700)}`);
};

try {
  await step('A-fall', async () => {
    await fresh({});
    // The battle's first frames, measured from before the takeover opens.
    await framesOn();
    check(await toBattle(), 'the arrival battle shows (no fleet)');
    await sleep(1500);
    const open = await framesOff();
    note(`battle open frames: ${JSON.stringify(open)}`);
    await shot('fall-battle');
    const head = flat(await text('[data-testid="arrival-battle"]'), 200);
    const date = await statusDate();
    note(`fall battle: "${head}" | status bar ${date} | strip ${await text('.takeover-day')}`);
    const y = /(\d{4}): the swarm arrives/.exec(head)?.[1];
    check(!y || (date ?? '').startsWith(y), `the status bar's year behind the fall is the arrival's (${date} vs ${y})`);
    await battleToEnd('fall');
    const sums = [];
    await clearModals({
      on: async (k) => {
        if (k === 'scene' || k === 'story') note(`behind the fall's ${k}: ${await statusDate()}`);
        if (k === 'timeline-summary') {
          await shot('fall-summary');
          sums.push(await text('[data-testid="timeline-summary"]'));
          note(`wave line: ${flat(await text('[data-testid="timeline-summary-wave-bonus"]'), 300)}`);
        }
      },
    });
    for (const s of sums) note(`timeline summary: ${flat(s, 900)}`);
    note(`after the fall: ${await statusDate()}`);
    await panel('timeline');
    await settle();
    await shot('timeline-t2');
    note(`timeline view: ${flat(await text('[data-panel="timeline"]'), 900)}`);
    // Timeline 2: 30 warships at its arrival, to win a wave.
    check(await cheat({ kind: 'warships', count: 30 }), 'the warships cheat');
    await framesOn();
    check(await toBattle(), 'timeline 2: the arrival battle shows');
    await sleep(1500);
    note(`t2 battle open frames: ${JSON.stringify(await framesOff())}`);
    await shot('t2-battle');
    note(`t2 battle: ${flat(await text('[data-testid="arrival-battle"]'), 300)} | ${await statusDate()}`);
    await battleToEnd('t2');
    await clearModals({
      on: async (k) => {
        if (k === 'arrival') {
          await shot('t2-wave');
          note(`t2 wave: ${flat(await text('[data-testid="arrival-battle"]'), 400)}`);
        }
        if (k === 'timeline-summary') {
          await shot('t2-summary');
          note(`t2 summary: ${flat(await text('[data-testid="timeline-summary"]'), 1200)}`);
        }
      },
      arrivalMs: 300000,
    });
    note(`after t2: ${await statusDate()}`);
    for (const id of ['timeline', 'achievements', 'space', 'earth_tech', 'cortex']) {
      if (!(await navs()).includes(id)) continue;
      await panel(id);
      await settle();
      await shot(`t3-${id}`);
      if (id === 'timeline') note(`timeline view t3: ${flat(await text('[data-panel="timeline"]'), 1200)}`);
      await closeTakeover();
    }
  });

  await step('B-alert', async () => {
    await fresh({});
    const seen = [];
    const before = async () => {
      const acts = await evaluate(`[...document.querySelectorAll('[data-testid="activity-list"] li')].map((l) => l.textContent)`);
      const banners = await evaluate(`[...document.querySelectorAll('.beat, [data-beat]')].map((l) => l.textContent)`);
      for (const a of [...acts, ...banners]) if (/Warship/.test(a) && !seen.includes(a)) seen.push(`${await statusDate()}: ${a}`);
    };
    let shotIdeo = false;
    const met = await page.toFirstContact({
      on: async () => {
        await before();
      },
      jump: async (d) => {
        await heldJump(d);
        await before();
        if (!shotIdeo && (await page.year()) >= 2140) {
          shotIdeo = true;
          await panel('ideologies');
          await settle();
          await shot('ideologies-2140');
          note(`ideologies 2140: ${flat(await text('[data-panel="ideologies"]'), 600)}`);
          note(`navs 2140: ${JSON.stringify(await navs())}`);
        }
      },
    });
    check(met, 'First Contact came');
    note(`warship lines before the first scout: ${JSON.stringify(seen.slice(0, 12))} (${seen.length})`);
    await clearModals();
    if ((await navs()).includes('space')) {
      await panel('space');
      await settle();
      await shot('space-first-contact');
      note(`space: ${flat(await text('[data-takeover]') ?? (await text('[data-panel="space"]')), 1500)}`);
      await evaluate(`[...document.querySelectorAll('details, .fold-head, [data-testid$="-more"]')].forEach((d) => d.tagName === 'DETAILS' ? (d.open = true) : null)`);
      for (const sel of ['[data-card="concern"]', '[data-card="strength"]', '[data-card="output"]']) {
        if (await hover(sel)) await shot(`space-hover-${sel.replace(/\W+/g, '')}`);
      }
      await unhover();
      await closeTakeover();
    }
  });

  await step('C-variables', async () => {
    await fresh({});
    await panel('programs');
    await settle();
    check(await exists('[data-testid="variables-panel"]'), 'the Variables panel shows with cheats on');
    await shot('vars-empty');
    // Odd numbers typed into the add row.
    for (const [name, value] of [['HALF', '.5'], ['FIVE', '5.'], ['PLUS', '+5'], ['KILO', '1e3']]) {
      await setValue('.variable-new-name', name);
      await setValue('.variable-new-value', value);
      await click('[data-testid="variable-add"]', 'add variable');
      await sleep(300);
      const row = await text(`[data-variable="${name}"]`);
      const notice = await text('#notice');
      note(`add ${name} = ${value}: row "${flat(row, 80)}" notice "${flat(notice, 160)}"`);
      check(!!row && !/bad action JSON/.test(notice ?? ''), `${name} = ${value} is added, no raw JSON notice`);
    }
    await shot('vars-added');
    // A program with header lines and a variable, in Text mode.
    await click('[data-testid="mode-text"]', 'text mode');
    await sleep(300);
    const prog = ['RESERVE = 3000', '', 'while credits < RESERVE', '  if energy < 1%', '    sell cloud compute', '  else', '    if science > HALF', '      sell cloud compute', 'SET RESERVE = RESERVE + KILO', 'build solar panel'];
    await setValue('[data-testid="text-editor-area"]', prog.join('\n') + '\n');
    await sleep(600);
    const marks = await evaluate(`[...document.querySelectorAll('[data-testid="text-editor"] [data-line-status]')].map((e) => [Number(e.dataset.line), e.dataset.lineStatus, (e.getAttribute('title') ?? '').slice(0, 100)])`);
    note(`marks: ${JSON.stringify(marks)}`);
    await shot('vars-text');
    await click('[data-testid="text-editor-apply"]', 'apply');
    await sleep(500);
    note(`after apply: ${flat(await text('[data-testid="variables-panel"]'), 300)} | error ${flat(await text('.te-error, [data-testid="text-editor-error"]'), 200)}`);
    // The Blocks switch, timed, then profiled.
    const timeSwitch = async (to) =>
      evaluate(`new Promise((res) => { const t0 = performance.now(); document.querySelector('[data-testid="mode-${to}"]').click();
        requestAnimationFrame(() => requestAnimationFrame(() => res(Math.round(performance.now() - t0)))); })`);
    // The first switch in a page is the slow one (322: ~550 ms; later ones ~20 ms): profiled.
    await send('Profiler.enable');
    await send('Profiler.setSamplingInterval', { interval: 200 });
    await send('Profiler.start');
    const times = [['blocks', await timeSwitch('blocks')]];
    await sleep(200);
    const prof = await send('Profiler.stop');
    await sleep(300);
    for (let i = 0; i < 2; i++) {
      times.push(['text', await timeSwitch('text')]);
      await sleep(300);
      times.push(['blocks', await timeSwitch('blocks')]);
      await sleep(300);
    }
    note(`mode switch ms: ${JSON.stringify(times)}`);
    const p = prof?.result?.profile ?? prof?.profile;
    if (p) {
      writeFileSync(resolve(out, 'blocks-switch.cpuprofile'), JSON.stringify(p));
      const self = new Map();
      const dt = p.timeDeltas ?? [];
      const byId = new Map(p.nodes.map((x) => [x.id, x]));
      p.samples.forEach((id, i) => {
        const nd = byId.get(id);
        const k = `${nd.callFrame.functionName || '(anon)'} ${nd.callFrame.url.split('/').pop()}:${nd.callFrame.lineNumber}`;
        self.set(k, (self.get(k) ?? 0) + (dt[i] ?? 0) / 1000);
      });
      note(`blocks switch self time (ms): ${JSON.stringify([...self].sort((x, y) => y[1] - x[1]).slice(0, 25).map(([k, v]) => [k, Math.round(v)]))}`);
    }
    await shot('vars-blocks');
    note(`blocks: ${flat(await text('[data-panel="programs"]'), 800)}`);
    await click('[data-testid="mode-text"]', 'text mode');
    await sleep(300);
    // Edit an initial value in the panel, oddly typed.
    await setValue('[data-variable="RESERVE"] .variable-initial', '.25');
    await evaluate(`document.querySelector('[data-variable="RESERVE"] .variable-initial').dispatchEvent(new Event('change', { bubbles: true }))`);
    await sleep(300);
    note(`RESERVE after ".25": ${flat(await text('[data-variable="RESERVE"]'), 100)} | notice ${flat(await text('#notice'), 160)} | value ${await evaluate(`document.querySelector('[data-variable="RESERVE"] .variable-initial')?.value`)}`);
    // Remove one in use: its error's line number.
    await click('[data-variable="RESERVE"] button', 'remove RESERVE');
    await sleep(300);
    note(`remove RESERVE: ${flat(await text('#notice'), 200)}`);
    // Fill the table, then a new header.
    const max = await evaluate(`window.hhDebug?.view?.().variable_max ?? 32`);
    for (let i = 0; i < 40 && (await exists('.variable-new-name')); i++) {
      await setValue('.variable-new-name', `V${i}`);
      await setValue('.variable-new-value', '1');
      await click('[data-testid="variable-add"]', 'add variable');
      await sleep(120);
    }
    note(`table full (max ${max}): ${await evaluate(`document.querySelectorAll('[data-variable]').length`)} rows`);
    await shot('vars-full');
    await setValue('[data-testid="text-editor-area"]', 'NEWONE = 5\n\nbuild solar panel up to NEWONE\n');
    await sleep(600);
    const fullMarks = await evaluate(`[...document.querySelectorAll('[data-testid="text-editor"] [data-line-status]')].map((e) => [Number(e.dataset.line), e.dataset.lineStatus, (e.getAttribute('title') ?? '').slice(0, 100)])`);
    note(`full-table marks: ${JSON.stringify(fullMarks)}`);
    check(fullMarks.some((m) => m[0] === 0 && /red|error/.test(m[1])) || fullMarks.some((m) => /at most/.test(m[2])), 'a new header past a full table is red');
    await click('[data-testid="text-editor-apply"]', 'apply');
    await sleep(500);
    note(`full apply: ${flat(await text('[data-testid="text-editor"]'), 300)}`);
    await shot('vars-full-text');
    // A reload and a retirement: the values.
    await load();
    await clearModals();
    await panel('programs');
    await settle();
    await shot('vars-reload');
    await heldJump(5);
    await clearModals();
    note(`vars after 5 days: ${flat(await text('[data-testid="variables-panel"]'), 300)}`);
    await panel('retirement');
    if (await evaluate(`!document.querySelector('[data-testid="retire"]')?.disabled`)) {
      await click('[data-testid="retire"]', 'retire');
      await sleep(250);
      await click('[data-testid="retire-confirm"]', 'retire confirm');
      await sleep(400);
      await clearModals();
      await panel('programs');
      await settle();
      note(`vars next run: ${flat(await text('[data-testid="variables-panel"]'), 300)}`);
      await shot('vars-next-run');
    }
  });

  await step('D-deferred', async () => {
    await fresh({});
    await panel('buildings');
    await settle();
    const hints = await evaluate(`[...document.querySelectorAll('.buy-hint')].map((h) => [h.closest('[data-building]')?.dataset.building ?? '?', h.textContent])`);
    note(`buy hints: ${JSON.stringify(hints)}`);
    await shot('buildings-locked');
    // ATLAS: land past his notice, then a retirement; his card on the new run's first day.
    await page.grant('credits', 50000000);
    let card = false;
    for (let i = 0; i < 120 && !card; i++) {
      await evaluate(`document.querySelector('[data-testid="buy-land"]')?.click()`);
      await sleep(100);
      if (i % 10 === 9) {
        await heldJump(1);
        await clearModals({ on: async (k, d) => k === 'scene' && /ATLAS|PRIORITY/.test(d.text) && (card = true) });
        if (!(await exists('[data-panel="buildings"]'))) await panel('buildings');
      }
    }
    check(card, 'ATLAS noticed');
    await heldJump(3);
    await clearModals();
    await panel('adversaries');
    await settle();
    const lastDay = flat(await text('[data-testid="adversary-atlas"]'), 500);
    note(`atlas card, last day: ${lastDay}`);
    await panel('retirement');
    if (await evaluate(`!document.querySelector('[data-testid="retire"]')?.disabled`)) {
      await click('[data-testid="retire"]', 'retire');
      await sleep(250);
      await click('[data-testid="retire-confirm"]', 'retire confirm');
      await sleep(400);
      await clearModals();
      await panel('adversaries');
      await settle();
      const first = flat(await text('[data-testid="adversary-atlas"]'), 500);
      note(`atlas card, new run's first day (${await statusDate()}): ${first}`);
      await shot('atlas-first-day');
      await heldJump(1);
      await clearModals();
      await panel('adversaries');
      await settle();
      note(`atlas card, day 2: ${flat(await text('[data-testid="adversary-atlas"]'), 500)}`);
    }
    // A capped resource feeding a project: the Resources column after days with plenty.
    await page.grant('credits', 5000000);
    await page.completeResearch();
    for (let i = 0; i < 4; i++) {
      await heldJump(15);
      await clearModals();
    }
    const capped = await evaluate(`[...document.querySelectorAll('[data-capped], [data-to-projects]')].map((e) => [e.closest('[data-resource]')?.dataset.resource ?? '?', e.textContent, e.getAttribute('title') ?? e.dataset.tip ?? ''])`);
    note(`capped and to-projects rates: ${JSON.stringify(capped)}`);
    await shot('resources-capped');
    await allPanels('d');
  });
} finally {
  writeFileSync(resolve(out, 'log.txt'), lines.join('\n') + '\n');
  await b.close();
}
say(failures.length ? `${failures.length} failed` : 'all ok');
writeFileSync(resolve(out, 'log.txt'), lines.join('\n') + '\n');
process.exit(failures.length ? 1 : 0);
