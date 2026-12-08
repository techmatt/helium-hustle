// 292's hunt lane against a `vite preview` (HH_URL), at HH_WIDTH (default 1280) in HH_THEME
// (default light): the areas 288-290 changed, each step shot and audited (scripts/audit.mjs).
//   A. Act 1's end (288): from the Telescope's checkpoint, the run retired into 2120; the
//      Timeline view's run 2 (its hover card's years) and Act 1's band; Stats, Achievements.
//   B. Earth Tech (289): the funnel after some days of income; a row reached by cheat
//      (Industry Axiom) and its popup's text; cheats off and on.
//   C. The Cortex (290): the unlock's point and dot; talents taken, a setup saved and loaded,
//      a removal, the plan chip; a retirement, a reload; every node's tip audited.
//   D. Ideologies' milestones and the Achievements grid, cheats on and off.
//   E. Programs (290): Process Telemetry's readings in Text mode (`helium-3 demand > 50%`,
//      `alert level > 10%`), the clause editor's readouts.
// Run from web/: HH_URL=http://localhost:<port>/ node ../experiments/results/292_bug_hunt/hunt.mjs
// HH_ONLY picks steps (default ABCDE). Output: out/292_bug_hunt/hunt-<width>-<theme>/.
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { AUDIT } from '../../../web/scripts/audit.mjs';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('hunt');
const WIDTH = Number(process.env.HH_WIDTH ?? 1280);
const THEME = process.env.HH_THEME ?? 'light';
const ONLY = process.env.HH_ONLY ?? 'ABCDE';
const out = resolve(here, `../../../out/292_bug_hunt/hunt-${WIDTH}-${THEME}`);
mkdirSync(out, { recursive: true });
const b = await launch({ width: WIDTH, height: 900, emulate: true, profileRoot: resolve(out, 'profile'), portBase: 9700 });
const { evaluate, send } = b;
const page = driver(b, { url, settle: 700, readyMs: 30000 });
const { waitFor, exists, click, load, panel, text, setValue } = page;
const failures = [];
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures.push(what);
};
const note = (what) => console.log(`note ${what}`);
let n = 0;
const seenAudit = new Set();
const shot = async (name) => {
  await capture(b, resolve(out, `${String(++n).padStart(2, '0')}-${name}.png`));
  for (const f of await evaluate(AUDIT)) {
    const k = `${f.kind}: ${f.what}`;
    if (seenAudit.has(k)) continue;
    seenAudit.add(k);
    console.log(`  audit ${name}: ${k}`);
    failures.push(`audit ${name}: ${f.kind}`);
  }
};
const cheat = (c) => evaluate(`window.hhDebug.cheat(${JSON.stringify(c)})`);
const key = (k) => evaluate(`window.dispatchEvent(new KeyboardEvent('keydown', { key: ${JSON.stringify(k)}, bubbles: true }))`);
const settle = () => sleep(600);
const navs = () => evaluate(`[...document.querySelectorAll('.nav-tile')].map((t) => t.dataset.nav)`);
const closeTakeover = async () => {
  if (await exists('[data-takeover]')) {
    await key('Escape');
    await settle();
  }
};
const openTile = async (id) => {
  await closeTakeover();
  await click(`.nav-tile[data-nav="${id}"]`, id);
  await settle();
};
const setCheats = async (on) => {
  await page.cheats();
  const is = await evaluate(`!!document.querySelector('#cheats-toggle')?.checked`);
  if (is !== on) await click('#cheats-toggle', `cheats ${on ? 'on' : 'off'}`);
  await settle();
};
const hover = async (sel) => {
  const c = await evaluate(`(() => { const e = document.querySelector(${JSON.stringify(sel)}); if (!e) return null;
    const r = e.getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()`);
  if (!c) return false;
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: c.x, y: c.y });
  await sleep(350);
  return true;
};
const press = async (sel) => {
  if (!(await hover(sel))) throw new Error(`nothing at ${sel}`);
  const c = await evaluate(`(() => { const r = document.querySelector(${JSON.stringify(sel)}).getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()`);
  for (const type of ['mousePressed', 'mouseReleased']) await send('Input.dispatchMouseEvent', { type, x: c.x, y: c.y, button: 'left', clickCount: 1 });
  await sleep(400);
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 5, y: 5 });
};
const step = async (name, f) => {
  if (!ONLY.includes(name[0])) return;
  console.log(`== ${name}`);
  try {
    await f();
  } catch (e) {
    check(false, `${name} ran: ${String(e.stack ?? e).slice(0, 300)}`);
    await capture(b, resolve(out, `error-${name}.png`)).catch(() => {});
  }
};

try {
  await load();
  await page.readStory();
  if (THEME !== 'light') {
    await panel('options');
    await click(`#theme [data-theme-pick="${THEME}"]`, `theme ${THEME}`);
  }

  await step('A-handoff', async () => {
    await page.toAct2({ quest: 'qdeep_space_telescope' });
    const day = await text('#day');
    check(/^2120, day/.test(day ?? ''), `Act 2 opens in 2120 (${day})`);
    check(!(await exists('[data-testid="summary"]')), 'no run summary at Act 1\'s end');
    await shot('act2-start');
    const tiles = await navs();
    note(`nav: ${tiles.join(' ')}`);
    if (tiles.includes('timeline')) {
      await openTile('timeline');
      await shot('timeline');
      const runs = await evaluate(`[...document.querySelectorAll('[data-testid="tl-runs"] [data-run]')].map((r) => r.textContent.replace(/\\s+/g, ' ').trim())`);
      note(`runs table: ${JSON.stringify(runs)}`);
      const segs = await evaluate(`[...document.querySelectorAll('[data-seg]')].map((s) => s.dataset.seg)`);
      note(`segments: ${segs.join(' ')}`);
      for (const s of segs) {
        if (!(await hover(`[data-seg="${s}"]`))) continue;
        const card = await text('[data-testid="tl-card"]');
        note(`seg ${s}: ${card?.replace(/\s+/g, ' ').slice(0, 160)}`);
        if (/Run 2/.test(card ?? '')) check(!/Act 1/.test(card ?? ''), `run 2's card dates it in the calendar: ${card?.slice(0, 120)}`);
      }
      await shot('timeline-hover');
      await closeTakeover();
    }
    for (const p of ['stats', 'achievements', 'story']) {
      await panel(p);
      await settle();
      await shot(`a-${p}`);
    }
    const stats = await evaluate(`document.querySelector('[data-panel="stats"]')?.textContent ?? document.querySelector('.col-mid')?.textContent ?? ''`);
    note(`stats head: ${stats.replace(/\s+/g, ' ').slice(0, 300)}`);
  });

  await step('B-earth-tech', async () => {
    await page.heldJump(30);
    await page.clearModals();
    await openTile('earth_lab');
    await shot('et-30-days');
    const r0 = await text('[data-testid="et-funnel-rate"]');
    if (await exists('[data-testid="et-funnel-up"]:not([disabled])')) {
      await click('[data-testid="et-funnel-up"]', 'funnel up');
      await sleep(300);
      const r1 = await text('[data-testid="et-funnel-rate"]');
      await click('[data-testid="et-funnel-down"]', 'funnel down');
      await sleep(300);
      const r2 = await text('[data-testid="et-funnel-rate"]');
      const sci = await evaluate(`document.querySelector('tr[data-res="science"]')?.textContent ?? ''`);
      note(`funnel ${r0} -> ${r1} -> ${r2}; science row ${sci}`);
    }
    await cheat({ kind: 'earth_tech_row', upgrade: 'industry_axiom' });
    await sleep(500);
    const pop = await text('[data-testid="et-popup"]');
    note(`popup: ${pop}`);
    check(/Cortex/.test(pop ?? ''), `the popup says what Industry Axiom does (its Cortex Axiom): ${pop}`);
    await shot('et-popup');
    await setCheats(false);
    await shot('et-cheats-off');
    await setCheats(true);
    await openTile('earth_lab');
    await shot('et-cheats-on');
    await closeTakeover();
  });

  await step('C-cortex', async () => {
    for (let i = 0; i < 8 && !(await navs()).includes('cortex'); i++) {
      await cheat({ kind: 'complete_quest' });
      await settle();
      await page.clearModals();
    }
    check((await navs()).includes('cortex'), 'the Cortex tile');
    check(await exists('[data-testid="cortex-point-dot"]'), 'its dot');
    // Programming, for a loadout.
    await cheat({ kind: 'grant', resource: 'science', amount: '100000' });
    await panel('research');
    await settle();
    if (await exists('.card.research[data-id="programming"]:not(.done)')) await click('.card.research[data-id="programming"]', 'Programming');
    await settle();
    await openTile('cortex');
    await shot('cortex-open');
    const strip = await text('.takeover-day');
    check(strip === (await text('#day')), `the takeover strip's date is the status bar's (${strip})`);
    check(/\/day/.test((await text('.takeover-bored')) ?? ''), `the strip's boredom has its rate (${await text('.takeover-bored')})`);
    const buyable = () => evaluate(`[...document.querySelectorAll('[data-node][data-state="buyable"]')].map((e) => e.dataset.node)`);
    const ranks = () => evaluate(`Object.fromEntries([...document.querySelectorAll('[data-node]')].filter((e) => Number(e.dataset.rank) > 0).map((e) => [e.dataset.node, Number(e.dataset.rank)]))`);
    await cheat({ kind: 'grant', resource: 'insight', amount: '9000' });
    await settle();
    const taken = [];
    const tried = new Set();
    for (let i = 0; i < 14 && taken.length < 4; i++) {
      const next = (await buyable()).find((x) => !tried.has(x));
      if (!next) break;
      tried.add(next);
      const had = (await ranks())[next] ?? 0;
      await press(`[data-node="${next}"]`);
      if (((await ranks())[next] ?? 0) > had) taken.push(next);
      if (!(await exists('[data-testid="cortex"]'))) await openTile('cortex');
    }
    note(`taken ${taken.join(', ')}; free ${await text('#cortex-tp')}`);
    await shot('cortex-taken');
    // Every node's tip, audited.
    const nodes = await evaluate(`[...document.querySelectorAll('[data-node]')].map((e) => e.dataset.node)`);
    for (const id of nodes) {
      await hover(`[data-node="${id}"]`);
      for (const f of await evaluate(AUDIT)) {
        const k = `${f.kind}: ${f.what}`;
        if (!seenAudit.has(k)) {
          seenAudit.add(k);
          console.log(`  audit tip ${id}: ${k}`);
        }
      }
    }
    await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 5, y: 5 });
    // Save into a loadout (a program line first), respec, load.
    await closeTakeover();
    await openTile('programs');
    if (!(await exists('[data-testid="text-editor"]'))) await click('[data-testid="mode-text"]', 'Text');
    await setValue('[data-testid="text-editor-area"]', 'introspect\n');
    await sleep(400);
    await click('[data-testid="text-editor-apply"]', 'apply');
    await closeTakeover();
    await click('[data-testid="loadout-save"]', 'loadout save');
    await settle();
    await setValue('[data-testid="loadout-name"]', 'Hunt');
    await click('[data-testid="loadout-save-new"]', 'save new');
    await settle();
    await closeTakeover();
    await openTile('cortex');
    await click('#cortex-save', 'cortex save');
    await settle();
    note(`slot: ${await text('#cortex-slot')}`);
    await evaluate(`window.confirm = () => true`);
    await click('#cortex-respec', 'respec');
    await settle();
    note(`after respec: plan ${await text('[data-testid="cortex-plan"]')} queued ${await text('[data-testid="cortex-queued"]')} free ${await text('#cortex-tp')}`);
    await shot('cortex-respec');
    if (await exists('#cortex-load:not([disabled])')) await click('#cortex-load', 'load');
    await settle();
    note(`after load: plan ${await text('[data-testid="cortex-plan"]')} queued ${await text('[data-testid="cortex-queued"]')}`);
    await shot('cortex-loaded');
    // A removal of the first talent taken.
    if (taken[0]) {
      await press(`[data-node="${taken[0]}"]`);
      await settle();
      note(`after a click on ${taken[0]}: flash ${await text('#cortex-flash')} plan ${await text('[data-testid="cortex-plan"]')} queued ${await text('[data-testid="cortex-queued"]')}`);
      await shot('cortex-remove');
    }
    // A retirement, then a reload.
    await closeTakeover();
    await panel('retirement');
    await settle();
    if (await evaluate(`!document.querySelector('[data-testid="retire"]')?.disabled`)) {
      await click('[data-testid="retire"]', 'retire');
      await sleep(300);
      await click('[data-testid="retire-confirm"]', 'confirm');
      await sleep(500);
      await shot('cortex-retire-summary');
      await page.clearModals();
    }
    await openTile('cortex');
    note(`after retirement: tp ${await text('#cortex-tp')} plan ${await text('[data-testid="cortex-plan"]')} queued ${await text('[data-testid="cortex-queued"]')} dot ${await exists('[data-testid="cortex-point-dot"]')}`);
    await shot('cortex-after-retire');
    const before = await ranks();
    await load();
    await page.clearModals();
    await openTile('cortex');
    const after = await ranks();
    check(JSON.stringify(before) === JSON.stringify(after), `a reload keeps the Cortex (${JSON.stringify(after)})`);
    await shot('cortex-after-reload');
    await closeTakeover();
  });

  await step('D-ideologies-achievements', async () => {
    for (const on of [false, true]) {
      await setCheats(on);
      for (const p of ['ideologies', 'achievements']) {
        if (!(await navs()).includes(p)) continue;
        await panel(p);
        await settle();
        await shot(`${p}-cheats-${on ? 'on' : 'off'}`);
      }
    }
  });

  await step('E-programs', async () => {
    await cheat({ kind: 'grant', resource: 'science', amount: '100000' });
    await panel('research');
    await settle();
    for (const id of ['market_awareness', 'process_telemetry']) {
      if (await exists(`.card.research[data-id="${id}"]:not(.done)`)) await click(`.card.research[data-id="${id}"]`, id);
      await settle();
    }
    await openTile('programs');
    if (!(await exists('[data-testid="text-editor"]'))) await click('[data-testid="mode-text"]', 'Text');
    await setValue('[data-testid="text-editor-area"]', 'if helium-3 demand > 50%\n  idle\nif alert level > 10\n  idle\n');
    await sleep(500);
    note(`text status: ${await text('[data-testid="text-editor-status"]')}`);
    await shot('programs-text');
    await click('[data-testid="text-editor-apply"]', 'apply');
    await settle();
    await click('[data-testid="mode-blocks"]', 'Blocks').catch(() => {});
    await settle();
    note(`blocks: ${(await evaluate(`document.querySelector('.block-lines')?.textContent ?? ''`)).replace(/\s+/g, ' ').slice(0, 300)}`);
    await shot('programs-blocks');
    await closeTakeover();
  });
} catch (e) {
  check(false, `the run: ${String(e.stack ?? e).slice(0, 400)}`);
} finally {
  const errs = b.errors ?? [];
  if (errs.length) console.log(`page errors: ${JSON.stringify(errs).slice(0, 600)}`);
  console.log(`${failures.length} failures`);
  b.close();
}
