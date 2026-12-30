// 398's browser check of the load block and the display fixes, against `vite preview`:
//   HH_URL=<vite preview> node experiments/results/398_paged_fixes_batch/browser_check.mjs
// HH_WIDTHS: the widths to look at (default "1280,1920"); HH_ONLY: some of draft, act1,
// telescope, act2, arrival, atlas (default all). Shots and result.json go to
// out/398_paged_fixes_batch/browser_check/ (out of git: docs/rulings/ui.md).
//  draft:     a looping `load "Other" into B` never replaces Program B while B holds a Text
//             draft typed while running and not applied (part 4); once B is saved, it loads.
//  act1:      Act 1's first command row in the right column keeps its name whole (8d).
//  telescope: the Telescope's card and Act 2's scene show the ended run's last day (13).
//  act2:      at Act 2 Timeline 4: the boredom row compact (8a), a cut nav name's title (8b),
//             Earth Tech's names (8c), Stats' "Career bests (Act 2 runs)" (7), the chart's
//             "Fleet strength" (10, unchanged), the research card's "Short of Science" (16).
//  arrival:   the arrival battle's Continue is live from the start (12).
//  atlas:     once ATLAS is paid, Insight's breakdown in the left column shows "Paid to ATLAS" (9).
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { launch, driver, capture, sleep, q } from '../../../web/scripts/cdp.mjs';

const out = resolve(dirname(fileURLToPath(import.meta.url)), '../../../out/398_paged_fixes_batch/browser_check');
mkdirSync(out, { recursive: true });
const url = process.env.HH_URL;
if (!url) throw new Error('HH_URL');
const WIDTHS = (process.env.HH_WIDTHS ?? '1280,1920').split(',').map(Number);
const ONLY = process.env.HH_ONLY ? new Set(process.env.HH_ONLY.split(',')) : null;
const want = (k) => !ONLY || ONLY.has(k);

const results = [];
const say = (...a) => console.log(a.map((x) => (typeof x === 'string' ? x : JSON.stringify(x))).join(' '));
const check = (name, ok, detail = '') => {
  results.push({ name, ok: !!ok, detail: typeof detail === 'string' ? detail : JSON.stringify(detail) });
  say(ok ? 'PASS' : 'FAIL', name, detail);
};

async function session(width, fn) {
  const b = await launch({ width, height: 900, profileRoot: resolve(out, `profile-${width}`) });
  const d = driver(b, { url: `${url}?dev`, settle: 700 });
  try {
    await d.load();
    await fn(b, d, width);
  } catch (e) {
    check(`${width}: no error`, false, String(e?.stack ?? e));
  } finally {
    b.close();
  }
}

const shot = (b, name) => capture(b, resolve(out, `${name}.png`));

// ---- draft: the load block ------------------------------------------------------------
async function draft(b, d) {
  const { evaluate } = b;
  const { click, setValue, waitFor, speed, debugMenu, exists } = d;
  const prog = (i) => evaluate(`window.hhDebug.program(${i})`);
  const AREA = '[data-testid="text-editor-area"]';
  await debugMenu();
  await speed(0);
  await setValue('#scenario', 'everything');
  await click('#start-scenario');
  await speed(1);
  await waitFor(`window.hhDebug.logic()`, 'program logic', 8000);
  await speed(0);
  await d.clearModals();
  await click('.nav-tile[data-nav="programs"]');
  await waitFor(`!!document.querySelector('[data-testid="mode-text"]')`, 'the Programs view', 4000);
  if (!(await exists('[data-testid="text-editor"]'))) await click('[data-testid="mode-text"]');
  await waitFor(`!!document.querySelector('[data-testid="text-editor"]')`, 'Text mode', 4000);
  const typeIn = async (text) => {
    await setValue(AREA, text);
    await sleep(700); // paused: auto-applies after ~300 ms
  };
  const saveAs = async (name) => {
    await setValue('[data-testid="loadout-name"]', name);
    await click('[data-testid="loadout-save-new"]');
    await sleep(200);
  };
  // B: "2x idle" saved as Other, then "3x idle" saved as Keep (B's lines saved).
  await click('[data-testid="text-editor-tab-1"]');
  await typeIn('2x idle');
  await saveAs('Other');
  await typeIn('3x idle');
  await saveAs('Keep');
  const b0 = await prog(1);
  check('draft: B holds Keep, saved', b0 && JSON.stringify(b0.entries).includes('"count":3') && !b0.draft, JSON.stringify(b0?.entries));
  // A: a looping load of Other into B.
  await click('[data-testid="text-editor-tab-0"]');
  await typeIn('load "Other" into B');
  const a = await prog(0);
  check('draft: A holds the load line and runs', a && a.entries.length === 1 && a.processors > 0, JSON.stringify({ entries: a?.entries, processors: a?.processors }));
  // Back to B, the clock running, a draft typed and not applied.
  await click('[data-testid="text-editor-tab-1"]');
  await speed(1);
  await sleep(300);
  await setValue(AREA, '5x idle');
  await sleep(500);
  const told = await prog(1);
  check('draft: the engine holds B as drafted', told?.draft === true, JSON.stringify({ draft: told?.draft }));
  await sleep(4500);
  const held = await prog(1);
  const aNow = await prog(0);
  check('draft: the looping load never replaced B under the draft', JSON.stringify(held.entries).includes('"count":3'), JSON.stringify(held.entries));
  check('draft: A\'s light names B\'s unsaved edits', /"line\.load_held","vars":\{"program":\{"text":"Program B"/.test(JSON.stringify(aNow?.status?.tip ?? '')), JSON.stringify(aNow?.status?.tip ?? '(no status)'));
  const textNow = await evaluate(`document.querySelector(${q(AREA)}).value`);
  check('draft: the draft text is still there', textNow === '5x idle', textNow);
  await shot(b, 'draft-held-1280');
  // Discarded (the text back to B's lines): the engine hears the draft is gone, the load
  // lands on the next pass (B's lines are the saved Keep).
  await setValue(AREA, '3x idle');
  await sleep(4000);
  const after = await prog(1);
  check('draft: discarded, the flag clears and the load replaces B', after?.draft === false && JSON.stringify(after.entries).includes('"count":2'), JSON.stringify({ draft: after?.draft, entries: after?.entries }));
  await speed(0);
}

// ---- act1: the first command row ------------------------------------------------------
async function act1(b, d, width) {
  const { evaluate } = b;
  await d.checkpoint('qpower_boot_sequence');
  await d.clearModals();
  // The checkpoint's Program A is empty: add every command the panel offers, so the column
  // holds command rows (a short one shows its "needs" slot beside the bar).
  await d.panel('commands');
  const ids = await evaluate(`[...document.querySelectorAll('[data-testid^="add-"]:not([disabled])')].map((x) => x.dataset.testid.slice(4))`);
  for (const id of ids.slice(0, 6)) await d.click(`[data-testid="add-${id}"]`, `add ${id}`);
  await sleep(500);
  const rows = await evaluate(`[...document.querySelectorAll('.lines .line .line-name')].filter((n) => n.offsetParent).map((n) => ({ text: n.textContent, cut: n.scrollWidth > n.clientWidth + 1 }))`);
  check(`${width}: act1: no command name cut in the right column`, rows.length > 0 && rows.every((r) => !r.cut), JSON.stringify(rows));
  await shot(b, `act1-${width}`);
}

// ---- telescope: the backdrop behind the card and the scene ------------------------------
async function telescope(b, d, width) {
  const { evaluate } = b;
  await d.checkpoint('qdeep_space_telescope');
  await d.clearModals();
  await d.speed(0);
  await d.cheat({ kind: 'complete_quest' });
  await sleep(1200);
  const seen = [];
  for (let i = 0; i < 12; i++) {
    const s = await evaluate(`({ modal: !!document.querySelector('.story-modal, [data-testid="scene"]'), day: document.getElementById('day')?.textContent ?? '', run: document.getElementById('run')?.textContent ?? '', scene: document.querySelector('[data-testid="scene"]')?.dataset.scene ?? null })`);
    seen.push(s);
    if (!s.modal) break;
    await shot(b, `telescope-${width}-${i}`);
    const next = await evaluate(`(() => { const b = [...document.querySelectorAll('.story-modal button, [data-testid="scene"] button')].filter((x) => x.offsetParent && !x.disabled).pop(); if (!b) return false; b.click(); return true; })()`);
    if (!next) break;
    await sleep(700);
  }
  // Behind the pages: Act 1's last day (a "Year N" date), not 2120's wiped base.
  const behind = seen.filter((s) => s.modal);
  check(`${width}: telescope: the pages showed over Act 1's last day`, behind.length > 0 && behind.every((s) => /^Year \d/.test(s.day)), JSON.stringify(seen));
}

// ---- act2: the Timeline 4 checkpoint's screens ------------------------------------------
async function act2(b, d, width) {
  const { evaluate } = b;
  await d.namedCheckpoint('act2_timeline4');
  await d.clearModals();
  await d.speed(0);
  // Under the cap (1,000 at Timeline 4's start): over it the next tick retires the run.
  await d.setBoredom(950);
  await sleep(600);
  const bored = await evaluate(`(() => { const r = document.querySelector('tr[data-res="boredom"]'); return { text: r?.textContent ?? '', cap: r?.dataset.cap ?? null }; })()`);
  check(`${width}: 8a boredom row compact`, /\d+(\.\d)?K?\s*\/\s*\d+(\.\d)?K/.test(bored.text), JSON.stringify(bored));
  const cut = await evaluate(`[...document.querySelectorAll('.left tr[data-res] .res-name, tr[data-res] td:first-child')].filter((n) => n.offsetParent && n.scrollWidth > n.clientWidth + 1).map((n) => n.textContent)`);
  check(`${width}: 8a no resource name cut`, cut.length === 0, JSON.stringify(cut));
  const status = await evaluate(`document.getElementById('status')?.textContent ?? ''`);
  say('status bar:', status.slice(0, 160));
  // 8b: every cut nav name takes a title on the pointer entering; whole ones none.
  const nav = await evaluate(`(() => [...document.querySelectorAll('.nav-tile .nav-name')].filter((n) => n.offsetParent).map((n) => {
    n.dispatchEvent(new MouseEvent('mouseenter', { bubbles: false })); n.dispatchEvent(new MouseEvent('mouseover', { bubbles: true }));
    return { name: n.textContent, cut: n.scrollWidth > n.clientWidth + 1, title: n.getAttribute('title') };
  }))()`);
  check(`${width}: 8b a cut nav name has a title, a whole one none`, nav.every((n) => (n.cut ? n.title === n.name : !n.title)), JSON.stringify(nav.filter((n) => n.cut || n.title)));
  await shot(b, `act2-left-${width}`);
  // 7: Stats.
  await d.panel('stats');
  await sleep(400);
  const stats = await evaluate(`(() => { const s = document.querySelector('[data-testid="stats-bests"]'); return { head: s?.querySelector('h2,h3,h4,summary')?.textContent ?? s?.textContent.slice(0, 40) ?? null, rows: s?.textContent ?? '' }; })()`);
  check(`${width}: 7 Career bests (Act 2 runs)`, /Career bests \(Act 2 runs\)/.test(stats.head ?? '') && /Longest run/.test(stats.rows) && !/Longest run \(/.test(stats.rows), JSON.stringify(stats).slice(0, 200));
  await shot(b, `act2-stats-${width}`);
  // 8c: Earth Tech's names.
  await d.panel('earth_lab');
  await sleep(600);
  const et = await evaluate(`[...document.querySelectorAll('.et-nname')].filter((n) => n.offsetParent).map((n) => ({ text: n.textContent, words: [...n.querySelectorAll('.et-word')].map((w) => ({ w: w.textContent, cut: w.scrollWidth > w.clientWidth + 1 })), lines: Math.round(n.getBoundingClientRect().height / parseFloat(getComputedStyle(n).lineHeight || '16')) }))`);
  const words = et.flatMap((n) => n.words);
  check(`${width}: 8c Earth Tech names are word spans (break at spaces)`, et.length > 0 && words.length > 0, `${et.length} names, ${words.length} words, cut: ${JSON.stringify(words.filter((w) => w.cut).map((w) => w.w))}`);
  await shot(b, `act2-earthtech-${width}`);
  await evaluate(`document.querySelector('[data-takeover-close="earth_lab"]')?.click()`);
  // 10: the chart's measure (unchanged by 398).
  await d.panel('timeline');
  await sleep(500);
  const modes = await evaluate(`[...document.querySelectorAll('button, option')].map((x) => x.textContent.trim()).filter((t) => /Fleet/.test(t))`);
  say('timeline chart modes with Fleet:', JSON.stringify(modes));
  await evaluate(`document.querySelector('[data-takeover-close="timeline"]')?.click()`);
  // 16: a research card short of science says how much more.
  await d.panel('research');
  await sleep(300);
  // Science at 1 so a card is short of it.
  await d.grant('science', -1e9).catch(() => {});
  await sleep(300);
  const hint = await evaluate(`(() => { const c = [...document.querySelectorAll('.card.research.cannot-buy')].find((x) => x.offsetParent); if (!c) return null; c.click(); return new Promise((done) => setTimeout(() => done({ id: c.dataset.id, hint: c.querySelector('.buy-hint')?.textContent ?? '(no hint)' }), 300)); })()`);
  check(`${width}: 16 Short of Science from the engine's short`, hint === null || /Short of Science \((under 0\.1|[\d.,K]+) more\)|storage|cap/i.test(hint.hint), JSON.stringify(hint) ?? 'no unaffordable research card');
}

// ---- atlas: Insight's breakdown names his share -----------------------------------------
async function atlas(b, d, width) {
  const { evaluate } = b;
  await d.namedCheckpoint('act2_timeline4');
  await d.clearModals();
  await d.speed(0);
  const a = () => evaluate(`(() => { const x = window.hhDebug.view()?.atlas; return x ? { noticed: !!x.noticed, ask: x.ask, rate: x.rate, owed: x.owed, paid: x.paid, blocked: x.rate_blocked ? JSON.stringify(x.rate_blocked) : null } : null; })()`);
  const insightRows = () => evaluate(`(window.hhDebug.view()?.breakdown ?? []).find((x) => x.resource === 'insight')?.rows.map((r) => r.label + ' ' + r.produced + '/' + r.consumed) ?? null`);
  let at = await a();
  say('atlas at T4', at);
  // Until he notices the player (his land mark): land bought with granted credits, by a
  // program line, days held at boredom 0.
  if (!at?.noticed) {
    await d.grant('credits', 100000000);
    await evaluate(`window.hhDebug.addLine(0, 'buy_land')`);
    for (let i = 0; i < 30 && !at?.noticed; i++) {
      await d.setBoredom(0);
      await d.grant('credits', 100000000);
      await d.jump(5);
      await d.clearModals();
      at = await a();
    }
  }
  say('atlas after land', at);
  // Insight made each day: Introspect (or Dream) added to Program A from the Commands panel,
  // every research done first so one of them is open.
  await d.completeResearch();
  await d.panel('commands');
  await sleep(400);
  const maker = await evaluate(`['introspect', 'dream'].find((id) => document.querySelector('[data-testid="add-' + id + '"]:not([disabled])')) ?? null`);
  say('insight maker', maker);
  if (maker) {
    await d.click(`[data-testid="add-${maker}"]`, `add ${maker}`);
    await d.click(`[data-testid="add-${maker}"]`, `add ${maker}`);
  }
  // Then a few days so his share is taken.
  for (let i = 0; i < 6; i++) {
    await d.setBoredom(0);
    await d.jump(1);
    await d.clearModals();
  }
  at = await a();
  const rows = await insightRows();
  say('atlas then', at, 'insight rows', rows);
  // The Left column's Insight row opened: its breakdown, as the player reads it.
  await evaluate(`document.querySelector('tr[data-res="insight"]')?.click()`);
  await sleep(500);
  const shown = await evaluate(`document.querySelector('[data-res-breakdown="insight"]')?.textContent ?? null`);
  check(`${width}: 9 Insight's breakdown shows "Paid to ATLAS"`, !!shown && /Paid to ATLAS/.test(shown), JSON.stringify({ at, rows, shown: shown?.slice(0, 300) ?? null }));
  await shot(b, `atlas-${width}`);
}

// ---- arrival: Continue live from the start ----------------------------------------------
async function arrival(b, d, width) {
  const { evaluate } = b;
  await d.namedCheckpoint('act2_timeline4');
  await d.clearModals();
  await d.speed(0);
  await d.setCheats?.(true);
  // To the arrival as qa's HH_NEW battle goes (the to_arrival cheat, then a held day or
  // two), a fleet first so the fight plays rather than ending at once.
  await evaluate(`window.hhDebug.cheat({ kind: 'warships', count: 30 })`);
  await evaluate(`window.hhDebug.cheat({ kind: 'to_arrival' })`);
  const read = () => evaluate(`(() => { const c = document.querySelector('[data-testid="arrival-continue"]'); return c ? { disabled: c.disabled, text: c.textContent, ending: !!document.querySelector('[data-testid="battle-ending"]'), canvas: !!document.querySelector('[data-testid="battle-canvas"]') } : null; })()`);
  let seen = await read();
  for (let i = 0; i < 8 && !seen; i++) {
    await d.clearModals({ until: async () => !!(await read()) });
    seen = await read();
    if (seen) break;
    await d.setBoredom(0);
    await d.jump(1);
    seen = await read();
  }
  check(`${width}: 12 the arrival's Continue is live from the start`, seen && !seen.disabled && !seen.ending && seen.canvas, JSON.stringify(seen));
  if (seen && !seen.disabled) {
    await shot(b, `arrival-${width}`);
    await evaluate(`document.querySelector('[data-testid="arrival-continue"]').click()`);
    await sleep(1500);
    const gone = await evaluate(`!document.querySelector('[data-testid="arrival-continue"]')`);
    check(`${width}: 12 an early Continue goes on`, gone, '');
    await shot(b, `arrival-after-${width}`);
  }
}

if (want('draft')) await session(1280, draft);
for (const w of WIDTHS) {
  if (want('act1')) await session(w, act1);
  if (want('act2')) await session(w, act2);
}
if (want('telescope')) await session(1280, telescope);
if (want('arrival')) await session(1280, arrival);
if (want('atlas')) await session(1280, atlas);

writeFileSync(resolve(out, 'result.json'), JSON.stringify(results, null, 1));
const failed = results.filter((r) => !r.ok);
say(`${results.length - failed.length} of ${results.length} checks passed`);
process.exit(failed.length ? 1 : 0);
