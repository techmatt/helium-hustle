// 140's browser check, against a `vite preview` of web/ (HH_URL):
//   1. late_unlocks (Projects open, 6 Solar Panels): Electrochemistry hidden; the Research
//      header line.
//   2. everything (Projects open, 30 Solar Panels): Electrochemistry shown with the gold ∞
//      chip; the Buildings sections in order (Core, then Capacity with the Dome).
//   3. pad_loading: a full pad short of propellant turns the Launch Pad card and the Launch
//      Pads nav dot yellow, with the hover; topped up, both go back to normal.
//   4. Then Idle x6 added; raised to x7 while the pointer is on it: the pointer stays there.
// Run from web/:  HH_URL=http://localhost:<port>/ node ../experiments/results/140_ui_batch_legacy_capacity_pointer_modals/check.mjs <out dir>
import { resolve } from 'node:path';
import { mkdirSync } from 'node:fs';
import { capture, launch, driver, sleep } from '../../../web/scripts/cdp.mjs';

const url = process.env.HH_URL;
const out = resolve(process.argv[2] ?? '.');
mkdirSync(out, { recursive: true });
const b = await launch({ width: 1440, height: 900, profileRoot: resolve(out, 'profiles') });
const d = driver(b, { url });
const ev = b.evaluate;
const results = {};
const scenario = async (name) => {
  await d.debugMenu();
  await d.setValue('#scenario', name);
  await d.click('#start-scenario', 'scenario');
  await sleep(600);
  await d.readStory();
  await d.speed(0);
};
const research = () =>
  ev(`(() => ({
    header: document.querySelector('[data-panel="research"] > p.muted')?.innerText.replace(/\\s+/g, ' '),
    kept: [...document.querySelectorAll('.card.research.kept')].map((c) => ({ id: c.dataset.id, chip: c.querySelector('.kept-chip')?.textContent, hover: c.querySelector('.kept-chip')?.title, desc: c.querySelector('.desc')?.textContent })),
    electro: !!document.querySelector('[data-testid="research-electrochemistry"]'),
    diamonds: document.querySelectorAll('[data-panel="research"] .scope-icon').length,
  }))()`);
try {
  await d.load();
  await d.readStory();
  await d.speed(0);

  // 1. Electrochemistry waits for Projects and 8 Solar Panels.
  await scenario('late_unlocks');
  await d.panel('research');
  results.before8 = await research();
  // (Its titanium caps under a 7th panel's price: Projects open with 8 panels is item 2's.)

  // 2. Kept cards, and the Buildings sections (everything: Projects open, 30 Solar Panels).
  await scenario('everything');
  await d.panel('research');
  results.everything = await research();
  await capture(b, `${out}/140_research_kept.png`);
  await d.panel('buildings');
  await sleep(300);
  results.sections = await ev(`[...document.querySelectorAll('[data-panel="buildings"] .fold-head')].map((h) => h.innerText.trim())`);
  results.capacity = await ev(`(() => {
    const folds = [...document.querySelectorAll('[data-panel="buildings"] .fold')];
    const cap = folds.find((f) => /CAPACITY/.test(f.querySelector('.fold-head')?.innerText ?? ''));
    return cap ? [...cap.querySelectorAll('.card.building')].map((c) => c.dataset.id) : null;
  })()`);
  await capture(b, `${out}/140_buildings_capacity.png`);

  // 3. A full pad short of propellant.
  // pad_loading has no Data Center: one, with its processor on Program A, runs Load Pads.
  await scenario('pad_loading');
  await d.cheats();
  await d.grant('credits', 1000);
  await d.grant('titanium', 100);
  await d.grant('circuits', 50);
  await d.panel('buildings');
  await d.click('[data-testid="buy-data_center"]', 'buy data center');
  await sleep(300);
  while (await ev(`!document.querySelector('[data-testid="proc-plus"]')?.disabled`)) {
    await d.click('[data-testid="proc-plus"]', 'assign a processor');
    await sleep(100);
  }
  results.dataCenter = await ev(`(() => { const c = document.querySelector('[data-testid="buy-data_center"]'); return { owned: c?.dataset.owned, short: c?.dataset.short, procs: document.querySelector('[data-testid="proc-plus"]')?.parentElement?.innerText.replace(/\\s+/g, ' ').slice(0, 80) }; })()`);
  await d.panel('launch_pads');
  await d.setValue('[data-pad="0"] select', 'he3');
  await d.panel('commands');
  await d.click('[data-testid="add-load_pads"]', 'add load pads');
  await d.speed(10);
  let state = null;
  for (let i = 0; i < 60 && state !== 'blocked'; i++) {
    // A popup (a phase of boredom, a beat) holds the clock: read it, play on.
    if (await d.exists('[data-testid="story-modal"]')) {
      await d.readStory();
      await d.speed(10);
    }
    await d.cheats();
    await d.grant('he3', 20);
    await sleep(400);
    await d.panel('launch_pads');
    state = await ev(`document.querySelector('[data-pad="0"]')?.dataset.padState ?? null`);
    const at = await ev(`[document.querySelector('[data-pad="0"]')?.dataset.cargo, document.querySelector('[data-testid="fuel-0"]')?.innerText, !!document.querySelector('[data-testid="story-modal"]')].join(' | ')`);
    (results.trace ??= []).push(`${state} ${at}`);
  }
  await d.speed(0);
  const yellow = () =>
    ev(`(() => {
      const card = document.querySelector('.card.building[data-id="launch_pad"]');
      const dot = document.querySelector('[data-testid="pads-no-fuel"]');
      return { pad: document.querySelector('[data-pad="0"]')?.dataset.padState, card: card?.classList.contains('pads-no-fuel') ?? null, status: card?.querySelector('.card-status')?.innerText, dot: dot?.title ?? null };
    })()`);
  results.padState = state;
  await d.panel('buildings');
  await sleep(300);
  results.blocked = await yellow();
  await capture(b, `${out}/140_pads_need_propellant.png`);
  await d.cheats();
  await d.grant('propellant', 5);
  await d.panel('buildings');
  await sleep(300);
  results.fueled = await yellow();

  // 4. Raising a row's count mid-run keeps the pointer (Program A: Load Pads x1, Idle x6).
  await d.panel('commands');
  await d.click('[data-testid="add-idle"]', 'add idle');
  await sleep(300);
  const row = (k) => `document.querySelectorAll('.col-right ol.lines > li')[${k}]`;
  const plus = (k) => ev(`[...${row(k)}.querySelectorAll('button')].find((x) => x.textContent.trim() === '+').click()`);
  for (let i = 0; i < 5; i++) {
    await plus(1);
    await sleep(150);
  }
  const pointer = () =>
    ev(`(() => { const ls = [...document.querySelectorAll('.col-right ol.lines > li')]; const i = ls.findIndex((l) => l.classList.contains('current')); return { at: i, row: ls[i]?.innerText.replace(/\\s+/g, ' ') }; })()`);
  await d.speed(1);
  await d.waitFor(`${row(1)}?.classList.contains('current')`, 'the pointer on Idle', 15000);
  await sleep(2500);
  await d.speed(0);
  await sleep(300);
  results.pointerBefore = await pointer();
  await plus(1);
  await sleep(400);
  results.pointerAfter = await pointer();
  await capture(b, `${out}/140_pointer_kept.png`);
  results.errors = b.errors;
} finally {
  console.log(JSON.stringify(results, null, 2));
  b.close();
}
