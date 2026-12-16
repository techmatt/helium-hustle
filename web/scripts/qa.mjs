// QA checker: drives the game in headless Edge or Chrome over the DevTools protocol (no
// packages) across several seeds and window widths, the way a player would (a fresh game
// at speed, buying, programs, launches, every panel, retirement, the run summary, run 3,
// a reload), captures a screenshot only at meaningful moments (a panel, a story text,
// the run summary, a new quest), and checks each of them:
//   overflow   text clipped by its box with no tooltip holding it (an ellipsis even 1 px over), text past its button or
//              cell, off the right edge or cut off by a clipping column, table cells
//              touching, a word broken across lines, a swatch alone on its line (its label
//              below), a card body shorter than its picture, the page wider than the window
//   overlap    text drawn over other text (HTML or SVG), each cut to its scrolling ancestors; an
//              overlay (a modal, scene, key-beat banner, hover card) counts only against its own text
//   hidden     a visible button or input whose center is covered by something else, card
//              text under its picture, the story banner or notice covered
//   text       placeholder or broken text on screen (undefined, NaN, [object ...], {x}), a
//              forced retirement's summary dated unlike the status bar behind it,
//              more than one program line framed, a frame on a program with no processor,
//              a takeover's strip dated unlike the status bar (292); a signed number
//              colored against its sign (an effect line's item is colored by its worth)
//   contrast   text against its solid background under 4.5:1 (3:1 large)
//   text       (also) a program-grammar form the Programs view's Text mode reads red, a block view not
//              holding every applied line, text not reading back as written
//   input      (also) a project rate step the engine refused, a held + from 0 that stopped
//              early or stepped on after release, an Events popup that didn't hold the
//              clock or whose OK's double-click reached under it, an autopilot quest step that
//              never finished or left the quest where it was; the live autoplayer (after run
//              2's play log) refusing an option, playing no day at 10x, a jump with it on
//              short of its days, Off saving no checkpoint or one not listed loadable, a
//              checkpoint loading to another day; the saved debug checkpoints (first pass):
//              one loading off its index row's quest, run or day, unpaused, marked stale or
//              under an earlier quest's popup or a scene; Set current quest's scout letting
//              a speed or Autoplay On through, or Stop during it unsaid
//   text       (also) Act 2's ended arrival wave: no battle summary, its odds not in their form,
//              a broken figure, a loss without a cause or what to build, a win with a cause;
//              input (also): a Pause/Resume shown beside the fight (the clock is held);
//              every check (also) on each Cortex node's hover tip in scenario cortex
//   text       (also) scenario speculator_crowd played to its first burst: the burst line,
//              the card's count against the tracker, each pool's figure (never "0" above
//              0) on the card against Launch Pads' Markets
//   assets     an image that failed to load; a building card picture missing, not 96 px (76 on a narrow card) or
//              never shown; text in a bundled font at a weight or style it doesn't ship
//   console    any page error or console.error, a failed replay check, a play log that
//              `hh-sim playlog` doesn't reproduce
//   input      a click that took longer than INPUT_MS to show on screen, a probe's wrong
//              count (click-to-buy, the program frame), a double-click on Continue reaching
//              a card; a story modal turning two pages on a double-click or a held Enter,
//              not holding the clock against space and 3, its button without the keyboard,
//              Esc closing a view behind it, or coming over a day after its quest completed
//   frame      a frame gap over FRAME_MS while the page is visible (the won't-fix ones, a
//              debug scenario's start, the ending, the first panel after Story and opening
//              or closing the Cortex, print
//              tagged `known` and don't count toward the exit code)
//   memory     JS heap growth over a pass past HEAP_GROWTH_MB (its floor over the last
//              samples against the first, 341: the collector's peaks aren't growth; before the autopilot's
//              Everything; past HEAP_ENDED_MB with its finished career), a save over 2 MB
//   ending     the pass never reached the ending (it stopped, or the autopilot fell short):
//              its summary line says NEVER REACHED THE ENDING, report.json `ended: false`;
//              while the autopilot's fleets don't reach 2.4's strength (258), the end is 2.4 Earth's Armada,
//              where the autopilot is stopped (`ended: "wall"`)
// It writes `<out>/report.json`, one PNG per moment in `<out>/<seed>-<width>-<theme>/`, and
// `<out>/contact-<seed>-<width>-<theme>.png` (a contact sheet of that pass). Exits 1 on any
// counted finding.
//   HH_URL     the page, required: a `vite preview` of a static build (TESTING.md)
//   HH_SEEDS   comma-separated seeds (default 11,12,13)
//   HH_WIDTHS  comma-separated window widths (default 1280,1920): one career per seed, played
//              at one width (cycling over seeds), every moment also audited and shot at the
//              others in the same theme (the theme alternates over seeds and widths)
//   HH_HEIGHT  the window height (default 900)
//   HH_THEMES  themes, alternated over seeds and widths (default light,dark)
//   HH_QA_OUT  output folder (default ../out/qa, wiped first)
//   HH_RUN2    days to play of the run after Act 2's retirement, run 3 (default 150)
//   HH_SPEED   run 1's speed (default 10, Act 1's fastest; 3 for a real-speed pass)
//   HH_SIM     the hh-sim that replays the play log (default target/release/hh-sim)
//   HH_BROWSER a browser off the usual paths
//   HH_ACT2    only: each pass plays only the Act 2 phase (TESTING.md)
//   HH_NEW     1: after the Act 2 phase, the 306-321 phase (322): ATLAS met by land (his slides, his
//              Adversaries card Active once noticed, ~360 days: no zero-sized Recent Activity
//              line, a fracking line's days as his card's on its day), `while` programs in Text
//              mode (no red line, unchanged through Blocks and back), the arrival battle (frame
//              gaps over ~5 s past its first 500 ms, whose worst is tagged known; a resize
//              mid-fight); 329: program variables (odd numbers in the panel, a header line,
//              the first Blocks switch's time, Text to Blocks and back) and a fall with no fleet
//              (the status bar's year behind it, the summary's wave line); 341: program rows'
//              height through their statuses (Blocks and the right column), the battle's
//              follow camera (craft off the canvas) and a fall's "base waits" line; only: that
//              phase alone, a fresh page per pass (QA.md)
//   HH_PACE    <seconds>: instead, a first visit left at 1x that long (story pages turned every 10 s), a shot every 15 s
//              (`<out>/pace/`)
//   HH_AUTOPLAY with HH_LONG, strong|skilled|medium|casual: the live autoplayer plays that career (cheats
//              on), switched Off (a checkpoint) and On every 3 minutes; logs checkpoint storage too
//   HH_LONG    <minutes>: instead, one career that long at 10x (Act 1's fastest), logging heap, DOM size,
//              save size and the worst frame each minute (`<out>/long/`)
// The DevTools harness (launch, waitFor, load, panel...) is scripts/cdp.mjs.
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { READY, TAKEOVER_TILES, driver, launch as launchBrowser, pageUrl, q, shortCommand, sleep } from './cdp.mjs';
import { AUDIT, FRAMES, artIds } from './audit.mjs';
import { storyQuests } from './content.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('qa');
const seeds = (process.env.HH_SEEDS ?? '11,12,13').split(',').map((s) => s.trim()).filter(Boolean);
const widths = (process.env.HH_WIDTHS ?? '1280,1920').split(',').map(Number).filter(Boolean);
const outDir = resolve(process.env.HH_QA_OUT ?? resolve(here, '../../out/qa'));
const RUN2_DAYS = Number(process.env.HH_RUN2 ?? 150);
const themes = (process.env.HH_THEMES ?? 'light,dark').split(',').map((s) => s.trim()).filter(Boolean);
/** Act 1's fastest speed: 50x and 200x wait for Accelerated Scheduling (docs/rulings/game.md,
 * *Speed*), which only scenario everything's career holds. */
const FAST = 10;
/** HH_LONG's player: '' (Sell Cloud Compute in a program) or the live autoplayer's Player
 * (HH_AUTOPLAY=strong|skilled|medium|casual: cheats on, Off and On again every 3 minutes). */
const AUTOPLAY = process.env.HH_AUTOPLAY ?? '';
/** HH_ACT2=only: each pass plays only the Act 2 phase (227). */
const ACT2_ONLY = process.env.HH_ACT2 === 'only';
/** HH_NEW=1: the 306-321 phase after Act 2's; HH_NEW=only: that phase alone each pass (322). */
const NEW = ['1', 'only'].includes(process.env.HH_NEW ?? '');
const NEW_ONLY = process.env.HH_NEW === 'only';
/** Run 1's speed: 10x by default; 3 plays it as a person would (about 3 minutes to a shipment). */
const RUN1_SPEED = Number(process.env.HH_SPEED ?? FAST);
/** The most run 1 is played from the screen: about Friends in High Places at 10x. */
const RUN1_MS = RUN1_SPEED >= 10 ? 210_000 : 600_000;
/** The main quests' ids (category `story`), in content order. */
const STORY = storyQuests().map((e) => e.id);
/** The quests while Programming is not yet on sale (it goes on sale as Friends in High
 * Places, `qa_voice`, starts): every main quest before it. */
const BEFORE_PROGRAMMING = STORY.slice(0, STORY.indexOf('qa_voice'));
/** Pad `i`'s cargo pick: Helium-3 when its picker offers it, else the first good offered
 * (Titanium while First Shipment allows only that). An expression to evaluate. */
const padGood = (i) =>
  `(() => { const o = [...document.querySelectorAll('.card.pad[data-pad="${i}"] select option')].map((x) => x.value).filter(Boolean); return o.includes('he3') ? 'he3' : o[0] ?? ''; })()`;
/** The content the checks read: the main quests' ids. */
const content = { quests: new Set(STORY) };
const INPUT_MS = 300;
const FRAME_MS = 250;
const HEAP_GROWTH_MB = 40;
/** The heap with a finished career in the page (the autopilot's Everything: ~28,000 days,
 * the calendar and its timelines), from the pass's start. */
const HEAP_ENDED_MB = 80;
const HEIGHT = Number(process.env.HH_HEIGHT ?? 900);
/** A program in every form the text grammar writes (program_text::to_text's canonical
 * text, so it must read back unchanged): every verb, every reading, % and amounts, and/or. */
const GRAMMAR = [
  '# every form the grammar writes',
  'sell cloud compute',
  '2x buy ice',
  'build solar panel',
  'build data center up to 5',
  'buy land',
  'if credits > 100',
  '  buy regolith',
  'if helium-3 < 50% and free processors > 0',
  '  load pads all',
  'if energy per day < -5 or days since a purchase > 30',
  '  launch pads helium-3',
  'if free land > 1 or idle pads > 0',
  '  run smelter 0',
  'set pads helium-3 up to 2',
  'run smelter 1',
  'run smelter all',
  'research process telemetry',
  // Program slots read back as bare letters (360: `program B` and a number still read).
  'assign processors B all',
  'fund foundation grant 100',
  'load "qa program" into B',
  '#',
  'idle',
].join('\n');

rmSync(outDir, { recursive: true, force: true });
mkdirSync(outDir, { recursive: true });

/** A headless browser with one page at `width` x HEIGHT, its failed loads collected too. */
const launch = (width) =>
  launchBrowser({ width, height: HEIGHT, emulate: true, log: true, portBase: 9800, profileRoot: resolve(here, '../../out/qa-profile'), args: ['--enable-precise-memory-info'] });

// ---- the checks, run in the page at each moment ------------------------------------

// AUDIT (the checks run in the page at each moment) and FRAMES: scripts/audit.mjs.

// ---- one pass: a seed's career, played at one width, captured at every width ---------

const report = { url, seeds, widths, themes, passes: [] };
let failures = 0;
/** A pass's start, for the elapsed times in its progress lines. */
let passStarted = Date.now();
const elapsed = () => {
  const s = Math.round((Date.now() - passStarted) / 1000);
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`;
};

/** One pass per seed (126: a career per seed, not per seed and width, halved the run). The
 * career plays at `width` in `theme`; every moment is also audited and shot at each of the
 * `others` widths, in the same theme. */
async function pass(seed, width, theme, others = []) {
  const tag = `${seed}-${width}-${theme}`;
  const dir = resolve(outDir, tag);
  mkdirSync(dir, { recursive: true });
  passStarted = Date.now();
  /** A progress line: the pass's elapsed time (m:ss) at the start of a phase. */
  const phase = (what) => console.log(`  ${tag} ${elapsed()} ${what}`);
  const b = await launch(width);
  const { evaluate, send } = b;
  const findings = [];
  const shots = [];
  const views = others.map((w) => ({ width: w, theme, shots: [] }));
  for (const v of views) {
    v.tag = `${seed}-${v.width}-${v.theme}`;
    v.dir = resolve(outDir, v.tag);
    mkdirSync(v.dir, { recursive: true });
  }
  const heap = [];
  const seenFindings = new Set();
  const artSeen = new Set();
  let moment = 0;
  /** Heap samples before the autopilot's Everything (all of them until it runs). */
  let heapBeforeEnd = Infinity;
  /** The pass reached the ending (the debug autopilot's Everything showed it). */
  let ended = false;
  /** Clicks and times how long the screen takes to change (a render after the click). */
  const timedClick = async (sel, what = sel) => {
    const ms = await evaluate(`new Promise((done) => {
      const b = document.querySelector(${q(sel)});
      if (!b) return done(-1);
      // Already selected: the click changes nothing, so there is nothing to time.
      if (b.classList.contains('active') || b.getAttribute('aria-selected') === 'true' || b.getAttribute('aria-pressed') === 'true') {
        b.click();
        return done(0);
      }
      const t0 = performance.now();
      const mo = new MutationObserver(() => { mo.disconnect(); done(performance.now() - t0); });
      // From the root: a theme pick changes only <html>'s data-theme.
      mo.observe(document.documentElement, { subtree: true, childList: true, characterData: true, attributes: true });
      b.click();
      // A story modal that came up since the last read refuses the click (a script's
      // click reaches under it): nothing to time.
      if (document.querySelector('[data-testid="story-modal"]') && !b.closest('[data-testid="story-modal"]')) { mo.disconnect(); return done(0); }
      setTimeout(() => { mo.disconnect(); done(0); }, 1000);
    })`);
    if (ms < 0) throw new Error(`nothing to click at ${sel}`);
    if (ms > INPUT_MS) note('input', `${what} took ${Math.round(ms)} ms to show`);
  };
  const page = driver(b, { url, poll: 80, readyMs: 30000, click: timedClick });
  const { waitFor, exists, day, run, click, setValue, speed } = page;
  /** A known won't-fix slow moment (docs/qa-wont-fix.md's rows), read at once:
   * the worst frame since the last reading, printed as a finding but not counted in the
   * exit code, then reset so the next capture sees only what follows. */
  const knownFrame = async (what) => {
    const worst = await evaluate(`(() => { const g = window.__qaFrames; const w = g ? g.worst : 0; if (g) g.worst = 0; return w; })()`);
    if (worst > FRAME_MS) note('frame', `a ${Math.round(worst)} ms frame gap at ${what}`, "won't fix");
  };
  let storySeen = false;
  /** A nav tile's screen through driver's panel(): a panel, or a takeover (cdp.mjs's
   * TAKEOVER_TILES, which have no `data-panel`: every pass stopped at the Programs tile
   * until 082), timing the first panel after Story. */
  const panel = async (id) => {
    if (storySeen === 'pending' && id !== 'story' && id !== 'programs') {
      storySeen = true;
      await evaluate(`window.__qaFrames && (window.__qaFrames.worst = 0)`);
      await page.panel(id);
      await sleep(200);
      return knownFrame('the first panel after Story');
    }
    if (id === 'story' && !storySeen) storySeen = 'pending';
    return page.panel(id);
  };
  const load = async () => {
    await page.load();
    await evaluate(FRAMES);
  };
  const note = (kind, what, known) => {
    const key = `${kind}:${what.replace(/\d+(\.\d+)?/g, '#')}`;
    if (seenFindings.has(key)) return;
    seenFindings.add(key);
    findings.push({ kind, what, moment, day: lastDay, ...(known ? { known } : {}) });
  };
  let lastDay = 0;
  /** A meaningful moment: audit the screen and keep a screenshot. */
  const capture = async (name) => {
    const t0 = Date.now();
    moment++;
    lastDay = await day().catch(() => lastDay);
    for (const f of await evaluate(AUDIT)) note(f.kind, f.what);
    // A Recent Activity line ending in a content id (165: "swarm_overloaded", Earth techs).
    for (const t of await evaluate(`[...document.querySelectorAll('[data-testid="events-activity"] li')].map((li) => li.textContent.trim()).filter((t) => /:\\s*[a-z0-9]+(_[a-z0-9]+)+$/.test(t))`)) note('text', `a raw id in Recent Activity: "${t}"`);
    for (const id of await evaluate(`[...document.querySelectorAll('.card.building img.card-art')].filter((i) => i.complete && i.naturalWidth === 192).map((i) => i.closest('.card').dataset.id)`)) artSeen.add(id);
    const worst = await evaluate(`(() => { const g = window.__qaFrames; const w = g ? g.worst : 0; if (g) g.worst = 0; return w; })()`);
    if (worst > FRAME_MS) note('frame', `a ${Math.round(worst)} ms frame gap before "${name}"`);
    while (b.errors.length) note('console', b.errors.shift());
    const h = await send('Runtime.getHeapUsage');
    heap.push(h.result?.usedSize ?? 0);
    // optimizeForSpeed: a faster PNG encoder (126), still lossless.
    const r = await send('Page.captureScreenshot', { format: 'png', optimizeForSpeed: true });
    const file = `${String(moment).padStart(3, '0')}-${name.replace(/[^\w-]+/g, '_')}.png`;
    writeFileSync(resolve(dir, file), Buffer.from(r.result.data, 'base64'));
    shots.push({ file, name, day: lastDay });
    captureMs += Date.now() - t0;
    const t1 = Date.now();
    for (const v of views) await captureAt(v, file, name);
    otherMs += Date.now() - t1;
  };
  /** Time spent in captures at the played width, and at the others (the pass line's). */
  let captureMs = 0;
  let otherMs = 0;
  /** Two frames painted (or 300 ms, for a page that paints none). */
  const frames2 = 'new Promise((r) => { requestAnimationFrame(() => requestAnimationFrame(r)); setTimeout(r, 300); })';
  /** The same moment at another width, in the theme on screen (a theme switched by hand
   * misses the colors the page sets from its theme listeners): the page's metrics switched,
   * audited and shot, then switched back. The resize's own frame gap is dropped; findings
   * name the width. */
  const captureAt = async (v, file, name) => {
    try {
      await send('Emulation.setDeviceMetricsOverride', { width: v.width, height: HEIGHT, deviceScaleFactor: 1, mobile: false });
      await evaluate(frames2);
      for (const f of await evaluate(AUDIT)) note(f.kind, `at ${v.width}: ${f.what}`);
      for (const id of await evaluate(`[...document.querySelectorAll('.card.building img.card-art')].filter((i) => i.complete && i.naturalWidth === 192).map((i) => i.closest('.card').dataset.id)`)) artSeen.add(id);
      const r = await send('Page.captureScreenshot', { format: 'png', optimizeForSpeed: true });
      writeFileSync(resolve(v.dir, file), Buffer.from(r.result.data, 'base64'));
      v.shots.push({ file, name, day: lastDay });
    } finally {
      await send('Emulation.setDeviceMetricsOverride', { width, height: HEIGHT, deviceScaleFactor: 1, mobile: false });
      await evaluate(frames2);
      await evaluate(`window.__qaFrames && (window.__qaFrames.worst = 0)`);
    }
  };

  /** Real mouse input at a point (modifiers: 8 Shift), clickCount clicks in a row. */
  const mouse = async (x, y, { modifiers = 0, clicks = 1 } = {}) => {
    await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x, y, modifiers });
    for (let n = 1; n <= clicks; n++) {
      await send('Input.dispatchMouseEvent', { type: 'mousePressed', x, y, button: 'left', clickCount: n, modifiers });
      await send('Input.dispatchMouseEvent', { type: 'mouseReleased', x, y, button: 'left', clickCount: n, modifiers });
    }
    await sleep(120);
  };
  const key = async (k, code, modifiers = 0) => {
    const text = k === 'Enter' ? '\r' : k;
    await send('Input.dispatchKeyEvent', { type: 'keyDown', key: k, code, modifiers, text, windowsVirtualKeyCode: k === 'Enter' ? 13 : k.charCodeAt(0) });
    await send('Input.dispatchKeyEvent', { type: 'keyUp', key: k, code, modifiers, windowsVirtualKeyCode: k === 'Enter' ? 13 : k.charCodeAt(0) });
    await sleep(120);
  };
  /** Where an element is, scrolled into view: its center, or null. */
  const at = (sel) =>
    evaluate(`(() => { const e = document.querySelector(${q(sel)}); if (!e) return null; e.scrollIntoView({ block: 'center' }); const r = e.getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()`);
  const ownedOf = (id) => evaluate(`Number(document.querySelector('.card.building[data-id="${id}"]')?.dataset.owned ?? -1)`);
  const selection = () => evaluate('String(getSelection())');
  /** Click-to-buy with real input, paused: a click, a Shift-click, a double-click, a
   * click on a card's disabled control, Enter and space on a focused card. Each must buy
   * what it says and select no text; space must not also toggle the clock. */
  const cardProbe = async (when) => {
    await speed(0);
    // A run that just ended: its summary covers the cards until Continue.
    if (await exists('[data-testid="summary"]')) {
      await capture(`summary-before-cards-${when}`);
      await click('[data-testid="continue"]', 'continue');
      await speed(0);
    }
    await panel('buildings');
    // Past the 0.5 s in which cards ignore pointer clicks after a story's OK or Continue
    // (qa-findings #31): a probe right after a story would otherwise report a lost buy.
    await sleep(600);
    // Never the Cheat Fountain (debug, 1 credit): its boredom relief would keep the forced
    // retirement after the late phase from ever coming.
    const card = (sel) => evaluate(`[...document.querySelectorAll(${q(sel)})].find((c) => c.dataset.id !== 'cheat_building')?.dataset.id ?? null`);
    let id = await card('.card.building.can-buy');
    // Every card short of land only (late, rich in credits: 204, 227): buy land first, as a player would.
    if (!id && (await evaluate(`!document.querySelector('[data-testid="buy-land"]')?.disabled`))) {
      await click('[data-testid="buy-land"]', 'buy land');
      id = await card('.card.building.can-buy');
    }
    // Run 2 (research wiped) offers the Solar Panel and Data Center only, both short of
    // titanium or circuits a run doesn't start with (074): nothing to probe there.
    if (!id) return when === 'run2' ? undefined : note('input', `card probe (${when}): no affordable card`);
    const desc = `.card.building[data-id="${id}"] .card-text`;
    let n0 = await ownedOf(id);
    let p = await at(desc);
    await mouse(p.x, p.y);
    if ((await ownedOf(id)) !== n0 + 1) note('input', `card probe (${when}): a click on ${id} bought ${(await ownedOf(id)) - n0}`);
    // Space after a click on a card is the pause key, not a second buy.
    const n1 = await ownedOf(id);
    await key(' ', 'Space');
    const resumed = await evaluate(`document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed`);
    if ((await ownedOf(id)) !== n1 || resumed === '0') note('input', `card probe (${when}): space after a click on ${id} bought ${(await ownedOf(id)) - n1} and left the speed at ${resumed}`);
    await speed(0);
    // The hover state, for the contrast audit.
    await capture(`cards-hover-${when}`);
    id = await card('.card.building.can-buy');
    if (id) {
      n0 = await ownedOf(id);
      p = await at(`.card.building[data-id="${id}"] .card-text`);
      await mouse(p.x, p.y, { modifiers: 8 });
      const got = (await ownedOf(id)) - n0;
      if (got < 1 || got > 10) note('input', `card probe (${when}): a Shift-click on ${id} bought ${got}`);
      if (await selection()) note('input', `card probe (${when}): a Shift-click on a card selected text "${(await selection()).slice(0, 40)}"`);
    }
    id = await card('.card.building.can-buy');
    if (id) {
      n0 = await ownedOf(id);
      p = await at(`.card.building[data-id="${id}"] h3`);
      await mouse(p.x, p.y, { clicks: 2 });
      const got = (await ownedOf(id)) - n0;
      if (got < 1 || got > 2) note('input', `card probe (${when}): a double-click on ${id} bought ${got}`);
      if (await selection()) note('input', `card probe (${when}): a double-click on a card selected text "${(await selection()).slice(0, 40)}"`);
    }
    // A disabled control on a green card: the card must not buy through it.
    id = await card('.card.building.can-buy');
    const dis = id && (await exists(`.card.building[data-id="${id}"] button:disabled`));
    if (dis) {
      n0 = await ownedOf(id);
      p = await at(`.card.building[data-id="${id}"] button:disabled`);
      await mouse(p.x, p.y);
      if ((await ownedOf(id)) !== n0) note('input', `card probe (${when}): a click on ${id}'s disabled control bought ${(await ownedOf(id)) - n0}`);
    }
    // Keyboard: Enter and space on the focused card buy one each; space leaves the clock.
    id = await card('.card.building.can-buy');
    if (id) {
      n0 = await ownedOf(id);
      await evaluate(`document.querySelector('.card.building[data-id="${id}"]').focus()`);
      await key('Enter', 'Enter');
      const afterEnter = await ownedOf(id);
      if (afterEnter !== n0 + 1) note('input', `card probe (${when}): Enter on ${id} bought ${afterEnter - n0}`);
      const now = await ownedOf(id);
      const buyable = await evaluate(`document.querySelector('.card.building[data-id="${id}"]').classList.contains('can-buy')`);
      await key(' ', 'Space');
      const paused = await evaluate(`document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed`);
      if (paused !== '0') note('input', `card probe (${when}): space on a focused card also started the clock (speed ${paused})`);
      if (buyable && (await ownedOf(id)) !== now + 1) note('input', `card probe (${when}): space on ${id} bought ${(await ownedOf(id)) - now}`);
      await evaluate('document.activeElement?.blur()');
    }
    // A gray card says why, and the hint is readable.
    const gray = await card('.card.building.cannot-buy');
    if (gray) {
      n0 = await ownedOf(gray);
      p = await at(`.card.building[data-id="${gray}"] .card-text`);
      await mouse(p.x, p.y);
      const hint = await evaluate(`document.querySelector('.card.building[data-id="${gray}"] .buy-hint').textContent`);
      if ((await ownedOf(gray)) !== n0 || !hint) note('input', `card probe (${when}): gray ${gray}: bought ${(await ownedOf(gray)) - n0}, hint "${hint}"`);
      await capture(`cards-gray-hint-${when}`);
    }
    await evaluate('getSelection().removeAllRanges(); document.querySelector(".col-mid").scrollTop = 0');
  };
  /** The program panel at a speed: below 10x, one line framed (when processors run) and
   * nothing in a line moving as the frame walks; above, no frame and the span note. */
  const frameProbe = async (s, when) => {
    await speed(s);
    const boxes = [];
    let running = false;
    let tinted = 0;
    for (let i = 0; i < 8; i++) {
      await sleep(s >= 50 ? 150 : 400);
      const r = await evaluate(`(() => {
        const p = document.querySelector('.prog-procs span')?.textContent ?? '';
        // The right column's program: a Programs takeover left open by the panel loop has
        // its own copy of the lines (292: "2 lines framed").
        const lines = [...document.querySelectorAll('.lines li')].filter((l) => !l.closest('[data-takeover]'));
        return { running: !/^\\D*0 assigned/.test(p),
          n: lines.length, cur: lines.map((l, i) => l.classList.contains('current') ? i : -1).filter((i) => i >= 0),
          out: lines.filter((l) => /out-/.test(l.className)).length,
          span: !!document.querySelector('[data-testid="lines-span"]'),
          // Note rows under a line: none since 340 (a reason is a compact slot on the
          // row's line), so any move is a finding.
          notes: document.querySelectorAll('.lines .line-why').length,
          box: lines.map((l) => { const a = l.getBoundingClientRect(), b = l.querySelector('.line-name').getBoundingClientRect(); return [a.top, a.height, b.left, b.top].map(Math.round).join(','); }).join(';') };
      })()`);
      if (!r.n) return;
      boxes.push(`${r.notes}#${r.box}`);
      running = r.running;
      tinted = Math.max(tinted, r.out);
      if (s > 10) {
        if (r.cur.length) note('text', `program frame (${when}) at ${s}x: a line framed as current`);
        if (!r.span) note('text', `program lines (${when}) at ${s}x: no "days per redraw" note`);
      } else if (r.running && r.cur.length !== 1) note('text', `program frame (${when}) at ${s}x: ${r.cur.length} lines framed`);
    }
    // Which boxes (line top, height, name left, name top per line) it went through.
    // Moves among samples with the same note rows (a first note's row is allowed).
    const byNotes = new Map();
    for (const k of boxes) {
      const [n, box] = k.split('#');
      byNotes.set(n, (byNotes.get(n) ?? new Set()).add(box));
    }
    if ([...byNotes.values()].some((s) => s.size > 1)) note('overflow', `program lines (${when}) at ${s}x moved as the frame walked: ${[...new Set(boxes)].slice(0, 3).join(' | ')}; why: ${await evaluate(`[...document.querySelectorAll('.lines li')].map((l) => l.className + ' ' + (l.querySelector('[data-line-why]')?.textContent ?? '-')).join(' / ')`)}`);
    if (s > 10 && running && tinted === 0) note('text', `program lines (${when}) at ${s}x: no line tinted with what ran over the redraw`);
    await capture(`program-${s}x-${when}`);
    await speed(0);
  };

  /** Resources' breakdowns, paused: a click on each row opens its breakdown (one at a
   * time; Processors has none) and a second closes it; Stats lists the breakdowns. A shot
   * of Energy's and of the first with a shortfall (the engine test
   * `every_days_breakdown_adds_up_…` checks the numbers). */
  const breakdownProbe = async (when) => {
    await speed(0);
    const ids = await evaluate(`[...document.querySelectorAll('tr.res-row')].map((t) => t.dataset.res)`);
    let shotShort = false;
    for (const id of ids) {
      // Processors' row opens nothing, so there is no change to time.
      if (id === 'processors') await evaluate(`document.querySelector('tr.res-row[data-res="processors"]').click()`);
      else await click(`tr.res-row[data-res="${id}"]`, `resource row ${id}`);
      const r = await evaluate(`(() => {
        const open = [...document.querySelectorAll('tr.res-breakdown')].map((t) => t.dataset.resBreakdown);
        const b = document.querySelector('tr.res-breakdown .breakdown');
        return { open, rows: b ? b.querySelectorAll('tbody tr').length : 0, shorts: b ? b.querySelectorAll('[data-short]').length : 0,
          empty: !!document.querySelector('tr.res-breakdown .breakdown-empty') };
      })()`);
      if (id === 'processors') {
        if (r.open.includes('processors')) note('input', `breakdown (${when}): Processors opened a breakdown`);
        continue;
      }
      if (r.open.length !== 1 || r.open[0] !== id) note('input', `breakdown (${when}): a click on ${id} left open ${JSON.stringify(r.open)}`);
      if (id === 'energy' || (r.shorts && !shotShort)) {
        if (id !== 'energy') shotShort = true;
        await capture(`breakdown-${id}-${when}`);
      }
    }
    if (ids.length) {
      const last = ids.filter((x) => x !== 'processors').at(-1);
      if (last) {
        await click(`tr.res-row[data-res="${last}"]`, `resource row ${last} again`);
        if (await exists('tr.res-breakdown')) note('input', `breakdown (${when}): a second click on ${last} did not close it`);
      }
    }
    // Stats: one breakdown per resource the engine reports, with the average column.
    await panel('stats');
    const stats = await evaluate(`[...document.querySelectorAll('[data-panel="stats"] .breakdown')].map((b) => b.dataset.breakdown)`);
    if (!stats.length) note('text', `breakdown (${when}): Stats shows no resource breakdown`);
    await capture(`stats-breakdown-${when}`);
  };
  /** Launch Pads: a loaded pad switched to another good returns what its tooltip said to
   * the old good's stockpile (all of it since 267, past the cap too), and is empty after. */
  const padProbe = async (when) => {
    await speed(0);
    if (!(await exists('.nav-tile[data-nav="launch_pads"]'))) return;
    await panel('launch_pads');
    const p = await evaluate(`(() => {
      const c = [...document.querySelectorAll('.card.pad')].find((x) => Number(x.dataset.cargo) > 0);
      if (!c) return null;
      const sel = c.querySelector('select');
      const t = c.querySelector('label[data-tip]')?.dataset.tip ?? '';
      const m = t.match(/returns ([\\d.,K]+) of the ([\\d.,K]+)/);
      // Another good, not No cargo ('').
      const other = [...sel.options].map((o) => o.value).find((g) => g !== '' && g !== sel.value);
      return { pad: Number(c.dataset.pad), good: sel.value, other, returns: m ? Number(m[1].replace(/,/g, '')) : null, cargo: Number(c.dataset.cargo) };
    })()`);
    // The scenario starts with its pads loading; a played run may have none loaded now.
    if (!p) return when === 'late_unlocks' ? note('input', `pad probe (${when}): no loaded pad to switch`) : undefined;
    if (p.returns === null) return note('text', `pad probe (${when}): a loaded pad's cargo has no switch tooltip`);
    const amt = (g) => evaluate(`Number(document.querySelector('tr[data-res="${g}"]')?.dataset.amount ?? 0)`);
    const a0 = await amt(p.good);
    await capture(`pad-before-switch-${when}`);
    await setValue(`.card.pad[data-pad="${p.pad}"] select`, p.other);
    await sleep(200);
    const a1 = await amt(p.good);
    const cargo = Number(await evaluate(`document.querySelector('.card.pad[data-pad="${p.pad}"]').dataset.cargo`));
    if (Math.abs(a1 - a0 - p.returns) > 0.11) note('input', `pad probe (${when}): switching pad ${p.pad + 1} returned ${(a1 - a0).toFixed(2)} ${p.good}, its tooltip said ${p.returns}`);
    if (cargo !== 0) note('input', `pad probe (${when}): pad ${p.pad + 1} holds ${cargo} after switching`);
    if (p.returns < p.cargo - 0.01) note('input', `pad probe (${when}): pad ${p.pad + 1}'s tooltip returns ${p.returns} of its ${p.cargo}: a switch returns all (267)`);
    await capture(`pad-after-switch-${when}`);
    await setValue(`.card.pad[data-pad="${p.pad}"] select`, p.good);
  };

  /** Opens the Programs view from its nav tile in Text mode (the view remembers the mode). */
  const openText = async () => {
    await click('.nav-tile[data-nav="programs"]', 'open Programs');
    await waitFor(`!!document.querySelector('[data-testid="mode-text"]')`, 'the Programs view', 3000);
    if (!(await exists('[data-testid="text-editor"]'))) await click('[data-testid="mode-text"]', 'Text mode');
  };
  /** The takeover views (scenario everything): the Programs view's Text mode given a
   * program in every form the grammar writes (each line must read, or say why in its gutter
   * note), applied, the block view holding every line, the text reading back as written;
   * each audited and captured. */
  const takeoverProbe = async (when) => {
    const AREA = '[data-testid="text-editor-area"]';
    await speed(0);
    if (!(await exists('.nav-tile[data-nav="programs"]'))) {
      note('input', `${when}: no Programs nav tile`);
      return;
    }
    await openText();
    await waitFor(`!!document.querySelector(${q(AREA)})`, 'the text editor', 3000);
    await setValue(AREA, GRAMMAR);
    await sleep(400); // the debounced parse
    const lines = await evaluate(`(() => {
      const dots = [...document.querySelectorAll('.te-gutter [data-line-status]')];
      const notes = [...document.querySelectorAll('.te-notes .te-row')];
      return document.querySelector(${q(AREA)}).value.split('\\n').map((text, i) => ({ text, status: dots[i]?.dataset.lineStatus ?? '', note: notes[i]?.textContent ?? '' }));
    })()`);
    for (const l of lines) {
      if (l.status === 'red') note('text', `${when}: the text editor reads a written form as red: "${l.text.trim()}" (${l.note})`);
      else if (l.status === 'amber' && !l.note.trim()) note('text', `${when}: an amber line without its reason: "${l.text.trim()}"`);
    }
    await capture(`${when}-text-editor`);
    if (await evaluate(`!document.querySelector('[data-testid="text-editor-apply"]')?.disabled`)) await click('[data-testid="text-editor-apply"]', 'apply');
    await sleep(200);
    await click('[data-takeover-close="programs"]', 'close the Programs view');
    await sleep(200);
    const rows = await evaluate(`document.querySelectorAll('.lines li').length`);
    const written = GRAMMAR.split('\n').filter((l) => l.trim() !== '').length;
    if (rows !== written) note('text', `${when}: the block view shows ${rows} lines of the ${written} applied in the text editor`);
    await capture(`${when}-block-view`);
    await openText();
    await sleep(300);
    const back = (await evaluate(`document.querySelector(${q(AREA)}).value`)).trimEnd().split('\n');
    const want = GRAMMAR.trimEnd().split('\n');
    const differ = want.map((l, i) => [l, back[i] ?? '(none)']).filter(([a, b2]) => a !== b2);
    if (differ.length) note('text', `${when}: text doesn't read back as written: ${differ.slice(0, 3).map(([a, b2]) => `"${a}" -> "${b2}"`).join('; ')}`);
    await click('[data-takeover-close="programs"]', 'close the Programs view');
  };
  /** The Cortex (scenario cortex, its unlock done): opened by its left-column button and
   * closed with Esc (223), audited and captured. */
  const cortexProbe = async (when) => {
    if (!(await exists('[data-nav="cortex"]'))) {
      note('input', `${when}: no Cortex button with the Cortex open`);
      return;
    }
    // The panel loop may have left it open (a takeover since 290): close it, so the click opens.
    if (await exists('[data-takeover="cortex"]')) {
      await key('Escape', 'Escape');
      await sleep(300);
    }
    // Opening it takes one slow frame (a won't-fix row): read at once, not counted (090).
    await evaluate(`window.__qaFrames && (window.__qaFrames.worst = 0)`);
    await click('[data-nav="cortex"]', 'open the Cortex');
    await sleep(400);
    await knownFrame('opening the Cortex');
    await capture(`${when}-cortex`);
    // Every node's hover tip audited (280: its name a faked bold, its placeholder note low contrast).
    const nodes = await evaluate(`[...document.querySelectorAll('[data-testid="cortex"] [data-node]')].map((e) => { const r = e.getBoundingClientRect(); return { id: e.dataset.node, x: r.x + r.width / 2, y: r.y + r.height / 2 }; }).filter((p) => p.x > 0 && p.y > 0 && p.x < innerWidth && p.y < innerHeight)`);
    const tipSeen = new Set();
    for (const p of nodes) {
      await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: p.x, y: p.y });
      await sleep(80);
      if (!(await evaluate(`!!document.querySelector('[data-testid="cortex-tip"]:not(.cx-hidden)')`))) continue;
      for (const f of await evaluate(AUDIT)) {
        if (tipSeen.has(f.kind + f.what)) continue;
        tipSeen.add(f.kind + f.what);
        note(f.kind, `${when}: the Cortex tip of ${p.id}: ${f.what}`);
      }
    }
    await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 1, y: 1 });
    await evaluate(`window.__qaFrames && (window.__qaFrames.worst = 0)`);
    await evaluate(`document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))`);
    // Closing it takes one slow frame too (the whole page drawn back; 122 found it, earlier
    // counted in rich's known start): read at once, not counted, as the open.
    await sleep(300);
    if (await exists('[data-takeover="cortex"]')) note('input', `${when}: Esc doesn't close the Cortex`);
    await knownFrame('closing the Cortex');
    await capture(`${when}-cortex-closed`);
  };
  /** Projects' rate buttons: on every open project's rows, Max then − steps down to 0, each
   * click taken (a rate the engine refuses, like 0.6666669999999999, stays put). */
  const projectProbe = async (when) => {
    if (!(await exists('.nav-tile[data-nav="projects"]'))) return;
    await speed(0);
    await panel('projects');
    const rows = await evaluate(`[...document.querySelectorAll('.card.project[data-id] .proj-row')].map((r) => r.closest('.card').dataset.id + '|' + r.querySelector('.proj-res').textContent.trim())`);
    const rowSel = (i) => `(document.querySelectorAll('.card.project[data-id] .proj-row')[${i}])`;
    const rate = (i) => evaluate(`${rowSel(i)}?.querySelector('.proj-rate')?.textContent ?? ''`);
    const press = (i, label) => evaluate(`(() => { const b = [...${rowSel(i)}.querySelectorAll('button')].find((x) => x.textContent.trim() === ${q(label)}); if (!b || b.disabled) return false; b.click(); return true; })()`);
    // A real mouse held on the first row's + from 0 for 1.2 s keeps stepping (the first
    // step must not move the button from under the pointer: 122), and stops on release.
    if (rows.length && (await rate(0)).startsWith('0/')) {
      const at = await evaluate(`(() => { const b = [...${rowSel(0)}.querySelectorAll('button')].find((x) => x.textContent.trim() === '+'); b.scrollIntoView({ block: 'center' }); const r = b.getBoundingClientRect(); return { x: r.x + r.width / 2, y: r.y + r.height / 2 }; })()`);
      await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: at.x, y: at.y });
      await send('Input.dispatchMouseEvent', { type: 'mousePressed', x: at.x, y: at.y, button: 'left', buttons: 1, clickCount: 1 });
      await sleep(1200);
      await send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: at.x, y: at.y, button: 'left', buttons: 0, clickCount: 1 });
      await sleep(150);
      const held = await rate(0);
      await sleep(500);
      const later = await rate(0);
      // The rate set: "12/day", or "0 / 12 per day" when the stock covers less.
      const n = Number((held.match(/([\d.]+)(?:\/day| per day)/) ?? ['', '0'])[1]);
      if (n < 3) note('input', `${when}: project ${rows[0]}: + held 1.2 s from 0 reached only "${held}" (the hold stopped)`);
      if (later !== held) note('input', `${when}: project ${rows[0]}: + kept stepping after release ("${held}" then "${later}")`);
      await capture(`${when}-project-held`);
    }
    for (let i = 0; i < rows.length; i++) {
      await press(i, 'Max');
      await sleep(120);
      for (let k = 0; k < 12; k++) {
        const before = await rate(i);
        if (!(await press(i, '−'))) break;
        await sleep(120);
        const after = await rate(i);
        if (after === before) {
          note('input', `${when}: project ${rows[i]}: − at ${before} wasn't taken (${(await evaluate(`document.getElementById('notice')?.textContent ?? ''`)).slice(0, 80)})`);
          break;
        }
      }
      while (await press(i, '−')) await sleep(60);
    }
  };
  /** The right column's popups (112) under a real mouse, over Options: an Events line
   * clicked opens one popup holding the clock; its OK double-clicked closes it and the
   * second click lands on nothing (122: it opened "Start a new career…"'s confirm). */
  const popupProbe = async (when) => {
    await speed(0);
    await panel('options');
    const at = (sel) => evaluate(`(() => { const e = document.querySelector(${q(sel)}); if (!e) return null; e.scrollIntoView({ block: 'center' }); const r = e.getBoundingClientRect(); return { x: r.x + r.width / 2, y: r.y + r.height / 2 }; })()`);
    const line = await at('[data-event]');
    if (!line) return note('input', `popup probe (${when}): no Events line to click`);
    await speed(3);
    await mouse(line.x, line.y);
    if (!(await exists('[data-testid="story-modal"]'))) return note('input', `popup probe (${when}): an Events line's click opened no popup`);
    if ((await evaluate(`document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed`)) !== '0') note('input', `popup probe (${when}): an Events popup didn't hold the clock`);
    await capture(`popup-${when}`);
    await sleep(600);
    const ok = await at('[data-testid="story-next"]');
    await mouse(ok.x, ok.y, { clicks: 2 });
    await sleep(200);
    if (await exists('[data-testid="story-modal"]')) note('input', `popup probe (${when}): a double-click on an Events popup's OK left it open`);
    if (await exists('.confirm')) {
      note('input', `popup probe (${when}): a double-click on an Events popup's OK: its second click opened Options' confirm`);
      await click('.confirm button:last-child', 'cancel the confirm');
    }
    if ((await evaluate(`document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed`)) !== '3') note('input', `popup probe (${when}): after an Events popup the speed isn't the 3x before it`);
    await speed(0);
  };
  /** Events' unread counts: Recent Activity folded counts what arrives while it is shut;
   * opened and on screen for over a second, the count clears. */
  const unreadProbe = async (when) => {
    const sec = '[data-testid="events-activity"]';
    const count = () => evaluate(`Number(document.querySelector('${sec}')?.dataset.unread ?? -1)`);
    if (await evaluate(`document.querySelector('${sec} .fold-head').getAttribute('aria-expanded') === 'true'`)) await click(`${sec} .fold-head`, 'activity fold');
    const n0 = await count();
    // Launches write shipment lines (321: achievements, the other source, are Act 2's only).
    if (await exists('.nav-tile[data-nav="launch_pads"]')) await panel('launch_pads');
    await speed(FAST);
    for (let i = 0; i < 200 && (await count()) <= n0; i++) {
      await sleep(150);
      // A popup holds the clock until read (112).
      if (await exists('[data-testid="story-modal"]')) await click('[data-testid="story-next"]', 'story next');
      await evaluate(`document.querySelector('[data-testid^="launch-"]:not(:disabled)')?.click()`);
    }
    await speed(0);
    const n1 = await count();
    if (n1 <= n0) {
      // Left open: the next scenario's probes read its lines.
      await click(`${sec} .fold-head`, 'activity fold');
      return note('input', `unread (${when}): no activity arrived in ~30 s at 10x to count`);
    }
    await capture(`unread-folded-${when}`);
    await click(`${sec} .fold-head`, 'activity fold');
    await evaluate(`document.querySelector('${sec}').scrollIntoView({ block: 'start' })`);
    // The lines' boxes while unread and once read: being read must move nothing.
    const boxes = () => evaluate(`[...document.querySelectorAll('${sec} li')].map((l) => { const r = l.getBoundingClientRect(), t = document.createRange(); t.selectNodeContents(l); const c = t.getBoundingClientRect(); return [r.top, r.height, c.left].map(Math.round).join(','); }).join(';')`);
    const unreadBoxes = await boxes();
    await sleep(1800);
    const n2 = await count();
    if (n2 !== 0) note('input', `unread (${when}): Recent Activity open and on screen 1.8 s still counts ${n2} unread`);
    else if ((await boxes()) !== unreadBoxes) note('overflow', `unread (${when}): Recent Activity's lines moved as they were read`);
  };

  // ---- the story modal under real input (082) ----
  /** The open story modal's page: quest/kind, its button's label, and whether that button
   * has the keyboard. */
  const storyPage = () =>
    evaluate(`(() => { const m = document.querySelector('[data-testid="story-modal"]'); if (!m) return null;
      const b = m.querySelector('[data-testid="story-next"]');
      return { id: m.dataset.quest + '/' + m.dataset.kind + '/' + (m.querySelector('.story-text')?.textContent ?? '').slice(0, 30), button: b.textContent, focused: document.activeElement === b }; })()`);
  const rawKey = async (k, code, vk, autoRepeat = false) => {
    await send('Input.dispatchKeyEvent', { type: 'keyDown', key: k, code, windowsVirtualKeyCode: vk, autoRepeat, text: k === 'Enter' ? '\r' : k.length === 1 ? k : undefined });
    if (!autoRepeat) await send('Input.dispatchKeyEvent', { type: 'keyUp', key: k, code, windowsVirtualKeyCode: vk });
    await sleep(120);
  };
  let introRead = false;
  /** The new game's first modal (three pages): the clock held, space and a speed key do
   * nothing, its button has the keyboard, Esc leaves a view open behind it alone, and a
   * real double-click on Continue turns one page, never two. */
  /** Run 2's Programs probe (the right column): processors moved, lines edited and dragged,
   * each step shown as the engine has it; then frame probes at 3x and 10x (200x: scenario everything). */
  const programsProbe = async () => {
    // Programs (the right column, from day 1): move the processor to Program B, build it a
    // two-line program, bump, lower and remove lines; each step must show as the engine has it.
    await click('.prog-tabs button[data-program="0"]', 'program 1 tab');
    await click('[data-testid="proc-minus"]', 'processor off program 1');
    if (!(await exists('.lines li'))) {
      await panel('commands');
      await click('[data-testid="add-cloud_compute"]', 'add cloud compute');
    }
    await capture('program-1-no-processor');
    await click('.prog-tabs button[data-program="1"]', 'program 2 tab');
    await click('[data-testid="proc-plus"]', 'processor onto program 2');
    await panel('commands');
    await click('[data-testid="add-cloud_compute"]', 'add cloud compute');
    await click('[data-testid="add-idle"]', 'add idle');
    await click('.lines li[data-line="0"] button:nth-of-type(2)', 'line +');
    await click('.lines li[data-line="0"] button:nth-of-type(2)', 'line +');
    await click('.lines li[data-line="0"] button:nth-of-type(1)', 'line −');
    await click('.lines li[data-line="1"] button[data-tip="Remove"]', 'line ×');
    const prog = await evaluate(`[...document.querySelectorAll('.lines li')].map((li) => li.dataset.command + ' ' + li.querySelector('.line-name').textContent.trim())`);
    const procs = await evaluate(`document.querySelector('.prog-procs span').textContent`);
    if (prog.length !== 1 || !/\(x2\)$/.test(prog[0]) || !/1 assigned/.test(procs)) note('input', `program 2 edits: ${JSON.stringify(prog)}, ${procs}`);
    // Drag to reorder (HTML drag and drop, dispatched in the page): the last line dropped
    // on the first moves it to the top.
    await click('[data-testid="add-idle"]', 'add idle');
    const order = () => evaluate(`[...document.querySelectorAll('.lines li')].map((li) => li.dataset.command).join(',')`);
    const before = await order();
    // A real drag renders between its events: dispatched one evaluate apart.
    await evaluate(`(() => {
      const lines = document.querySelectorAll('.lines li');
      window.__qaDrag = new DataTransfer();
      lines[lines.length - 1].dispatchEvent(new DragEvent('dragstart', { bubbles: true, dataTransfer: window.__qaDrag }));
    })()`);
    await sleep(100);
    await evaluate(`(() => {
      const lines = document.querySelectorAll('.lines li');
      const dt = window.__qaDrag;
      lines[0].dispatchEvent(new DragEvent('dragover', { bubbles: true, cancelable: true, dataTransfer: dt }));
      lines[0].dispatchEvent(new DragEvent('drop', { bubbles: true, cancelable: true, dataTransfer: dt }));
      lines[lines.length - 1].dispatchEvent(new DragEvent('dragend', { bubbles: true, dataTransfer: dt }));
    })()`);
    await sleep(150);
    const after = await order();
    const want = before.split(',');
    want.unshift(want.pop());
    if (after !== want.join(',')) note('input', `program 2: dragging the last line to the top gave ${after}, not ${want.join(',')}`);
    // A drag let go off the list, then something else dropped on a line: nothing moves.
    await evaluate(`document.querySelectorAll('.lines li')[1].dispatchEvent(new DragEvent('dragstart', { bubbles: true, dataTransfer: new DataTransfer() }))`);
    await sleep(100);
    await evaluate(`document.querySelectorAll('.lines li')[1].dispatchEvent(new DragEvent('dragend', { bubbles: true, dataTransfer: new DataTransfer() }))`);
    await sleep(100);
    await evaluate(`document.querySelectorAll('.lines li')[0].dispatchEvent(new DragEvent('drop', { bubbles: true, cancelable: true, dataTransfer: new DataTransfer() }))`);
    await sleep(150);
    if ((await order()) !== after) note('input', `program 2: a drop after a canceled drag moved a line (${after} -> ${await order()})`);
    await click('.lines li[data-line="0"] button[data-tip="Remove"]', 'line × (the dragged one)');
    await speed(10);
    await sleep(600);
    await speed(0);
    await capture('program-2');
    await frameProbe(3, 'program2');
    await frameProbe(FAST, 'program2');
  };

  /** The main quest pinned at the upper right (its id), or ''. */
  const pinnedQuest = () => evaluate(`document.querySelector('[data-testid="quest-pin"] [data-testid="quest"]')?.dataset.quest ?? ''`);
  /** At or past Friends in High Places' start (Programming on sale), by the pinned main quest. */
  const pastProgramming = async () => {
    const quest = await pinnedQuest();
    return !!quest && !BEFORE_PROGRAMMING.includes(quest);
  };
  /** Steps the debug autopilot's quest step (window.hhDebug) until `done()` (at most 10 steps), each
   * step timed and checked to finish and move the quest; a retirement on the way is
   * continued. Shots `autopilot-<when>-<n>`. */
  const autopilotTo = async (done, when) => {
    for (let step = 0; step < 10 && !(await done()); step++) {
      // The autopilot has no buttons since 213: the page's debug hook (src/debugHook.ts).
      const quest = await pinnedQuest();
      const t0 = Date.now();
      await page.autopilot('quest');
      try {
        await waitFor(`!window.hhDebug.pilot.running`, 'the autopilot step', 90000);
      } catch (e) {
        note('input', `the autopilot's next quest step from "${quest}" (${when}) never finished: ${String(e).slice(0, 100)}; its line: ${(await page.pilotText()).slice(0, 200)}`);
        await evaluate(`window.hhDebug.stop()`);
        break;
      }
      const status = await page.pilotText();
      if ((await pinnedQuest()) === quest && !(await exists('[data-testid="summary"]'))) note('input', `the autopilot's next quest step (${when}) left the quest at "${quest}" (${status.slice(0, 100)})`);
      if (Date.now() - t0 > 30000) note('frame', `the autopilot's next quest step took ${Math.round((Date.now() - t0) / 1000)} s`);
      await capture(`autopilot-${when}-${step + 1}`);
      // A retirement on the way: its summary's Continue.
      if (await exists('[data-testid="continue"]')) await click('[data-testid="continue"]', 'continue');
    }
  };

  const introProbe = async () => {
    const p0 = await storyPage();
    const d0 = await day();
    await rawKey(' ', 'Space', 32);
    await rawKey('3', 'Digit3', 51);
    await sleep(400);
    const p1 = await storyPage();
    if (p1?.id !== p0.id || (await day()) !== d0 || (await evaluate(`document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed`)) !== '0')
      note('input', `story modal: space and 3 changed the page or the clock (${p0.id} -> ${p1?.id}, day ${d0} -> ${await day()})`);
    if (!p0.focused) note('input', `story modal: its button doesn't have the keyboard (Enter does nothing) on ${p0.id}`);
    // A view open behind it (the Programs view, opened before the modal in play): Esc
    // must not close it, as behind the run summary (qa-findings #87, 95).
    await evaluate(`document.querySelector('.nav-tile[data-nav="programs"]')?.click()`);
    if (await exists('[data-takeover="programs"]')) {
      await rawKey('Escape', 'Escape', 27);
      if (!(await exists('[data-takeover="programs"]'))) note('input', 'story modal: Esc closed the Programs view behind it');
      await evaluate(`document.querySelector('[data-takeover-close="programs"]')?.click()`);
    }
    // Past the moment in which the modal ignores pointer clicks after it came up.
    await sleep(600);
    const at = await evaluate(`(() => { const r = document.querySelector('[data-testid="story-next"]').getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()`);
    if (p0.button === 'Continue') {
      await mouse(at.x, at.y, { clicks: 2 });
      const p2 = await storyPage();
      if (!p2) note('input', `story modal: a double-click on Continue (${p0.id}) read past the last page unseen`);
      else if (p2.id === p0.id) note('input', `story modal: a double-click on Continue (${p0.id}) turned no page`);
      await capture('story-intro-page2');
    }
    introRead = true;
  };
  /** A chain's page with more after it: a held Enter (a press, then the key's repeats)
   * turns one page. Once a pass. */
  let heldEnterDone = false;
  const heldEnterProbe = async () => {
    const p0 = await storyPage();
    if (heldEnterDone || !p0 || p0.button !== 'Continue') return;
    heldEnterDone = true;
    await sleep(600);
    // Wherever the focus is (the modal's button, or something a click behind it took):
    // Enter reads on.
    await rawKey('Enter', 'Enter', 13, false);
    for (let i = 0; i < 4; i++) await rawKey('Enter', 'Enter', 13, true);
    await send('Input.dispatchKeyEvent', { type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13 });
    const p1 = await storyPage();
    if (!p1) note('input', `story modal: a held Enter on ${p0.id} read the chain to its end unseen`);
    else if (p1.id === p0.id) note('input', `story modal: Enter on ${p0.id} turned no page`);
  };
  /** A transition's modal holds the clock on the day it came: the run's day is at most
   * one past its quest's "Quest complete" line in Recent Activity (a fast speed's wake
   * played on past it before 082). */
  const transitionDayProbe = async () => {
    const r = await evaluate(`(() => {
      const ds = [...document.querySelectorAll('[data-testid="events-activity"] li')].filter((li) => /: Quest complete/.test(li.textContent)).map((li) => Number(li.dataset.day));
      return ds.length ? Math.max(...ds) : null;
    })()`);
    const now = await day();
    if (r !== null && now - r > 1) note('input', `story modal: it came ${now - r} days after its quest completed (day ${r} -> ${now})`);
  };

  /** Act 2 (227): from 2.1's saved checkpoint (234; the calendar from 2120), the calendar jumped as a player's years go by (boredom held at 0, one hand
   * retirement), each screen audited on the way: every panel and takeover in Act 2, First
   * Contact's slides, Space (scouts, intel, the alert level), Earth Tech (the funnel), the
   * arrival's battle, the timeline summary and timeline 2 from 2100. */
  const act2Probe = async () => {
    phase('Act 2');
    const year = () => evaluate(`Number(document.querySelector('[data-testid="calendar-year"]')?.textContent ?? -1)`);
    const timeline = () => evaluate(`Number((document.querySelector('[data-testid="calendar-strip"]')?.textContent ?? '').match(/Timeline (\\d+)/)?.[1] ?? -1)`);
    const text = (sel) => evaluate(`document.querySelector(${q(sel)})?.textContent ?? null`);
    const navs = () => evaluate(`[...document.querySelectorAll('.nav-tile')].map((t) => t.dataset.nav)`);
    const seen = new Set();
    /** Every panel and takeover not yet looked at in Act 2, each audited. */
    const looks = async (when) => {
      for (const id of await navs()) {
        if (seen.has(id)) continue;
        seen.add(id);
        try {
          await panel(id);
          await capture(`act2-${when}-${id}`);
          if (TAKEOVER_TILES.includes(id)) await key('Escape', 'Escape');
        } catch (e) {
          note('input', `Act 2 ${when}: the ${id} tile: ${String(e).slice(0, 120)}`);
        }
      }
    };
    /** Clicks through what a player would: scenes (each captured once), story pages, a
     * run summary, the arrival's battle (timed) and the timeline summary. */
    const sceneSeen = new Set();
    /** The driver's clearModals' hook: each screen captured (a scene or story once). */
    const onModal = async (kind, d) => {
      if (kind === 'arrival') await capture('act2-arrival');
      else if (kind === 'arrival-ended') {
        if (d.ms > 60000) note('input', `the arrival's battle took ${Math.round(d.ms / 1000)} s to let Continue`);
        await capture('act2-arrival-ended');
        await battleSummaryProbe();
      } else if (kind === 'timeline-summary') await capture('act2-timeline-summary');
      else if (kind === 'scene') {
        const s = d.text.slice(0, 40);
        if (!sceneSeen.has(s)) {
          sceneSeen.add(s);
          await capture(`act2-scene-${sceneSeen.size}`);
        }
      } else if (kind === 'story') {
        if (!sceneSeen.has(d.quest)) {
          sceneSeen.add(d.quest);
          await capture(`act2-story-${d.quest}`);
        }
      } else if (kind === 'summary') await capture('act2-run-summary');
    };
    /** The battle summary (273, 278) on an ended wave: shown, its odds in their form, a cause
     * and what to build exactly when lost, no broken figure; no Pause/Resume beside a fight,
     * a fall's last wave too (280). */
    const battleSummaryProbe = async () => {
      const r = await evaluate(`(() => {
        const t = (sel) => document.querySelector(sel)?.textContent ?? null;
        return { all: t('[data-testid="battle-summary"]'), odds: (t('[data-testid="battle-summary-odds"]') ?? '').trim(),
          cause: t('[data-testid="battle-summary-cause"]'), build: t('[data-testid="battle-summary-build"]'),
          head: t('.space-result-head') ?? t('.battle-ending-head'), pause: !!document.querySelector('#takeover-pause') };
      })()`);
      if (!r.all) return note('text', 'the battle summary: none on an ended wave');
      if (!/^(ahead|behind|even) \d+\.\d\d× — (about \d+%|under 5%|over 95%)$/.test(r.odds)) note('text', `the battle summary's odds read "${r.odds}"`);
      if (/undefined|NaN|\[object|Infinity/.test(r.all)) note('text', `the battle summary: a broken figure: ${r.all.slice(0, 160)}`);
      const lost = /falls/i.test(r.head ?? '');
      if (lost && (!r.cause || !r.build)) note('text', `the battle summary: a lost wave without ${r.cause ? 'what to build' : 'a cause'}`);
      if (!lost && r.cause) note('text', `the battle summary: a won wave names a cause: ${r.cause.slice(0, 120)}`);
      if (r.pause) note('input', 'a Pause/Resume beside the arrival\'s fight: the clock is held, it does nothing');
    };
    const clear = (until) => page.clearModals({ until, on: onModal });
    const jump = async (days) => {
      await evaluate(`window.hhDebug.cheat({ kind: 'set_boredom', amount: '0' })`);
      await evaluate(`window.hhDebug.jump(${days})`);
      await sleep(300);
      // A jump's own compute is no frame gap a player sees at speed (qa-findings, input and clock).
      await evaluate('window.__qaFrames && (window.__qaFrames.worst = 0)');
    };
    const concern = async () => {
      // 250: the alert level, "N%" (322: to one place, "10.4%"; 355: the overlay's bar).
      const t = (await text('[data-testid="space-alert"]')) ?? '';
      const m = t.match(/(\d+(?:\.\d+)?)%/);
      return { pct: m ? Number(m[1]) : -1, text: t };
    };
    try {
      // 2.1's saved checkpoint (234): the skilled player's own Act 1, the calendar running;
      // a day jumped, paused.
      await page.toAct2({ quest: 'qexperiments_service', onLoad: () => evaluate(FRAMES), on: onModal, jump });
      const y0 = await year();
      if (y0 !== 2120 || (await timeline()) !== 1) note('text', `Act 2 begins in ${y0}, timeline ${await timeline()} (2120, timeline 1 expected)`);
      await capture('act2-start');
      await looks('start');
      // Earth Tech's funnel: a step up shows a new rate, a step down restores it. Its rate is
      // projected (234): a step while paused shows at once.
      if ((await navs()).includes('earth_lab')) {
        await panel('earth_lab');
        const r0 = await text('[data-testid="et-funnel-rate"]');
        if (await exists('[data-testid="et-funnel-slider"]')) {
          // The slider (Matt, Dec 14): one step up, then back, as a drag would send them.
          const slide = (dir) =>
            evaluate(`(() => {
              const s = document.querySelector('[data-testid="et-funnel-slider"]');
              s.value = String(Number(s.value) + ${dir} * Number(s.step));
              s.dispatchEvent(new Event('input', { bubbles: true }));
            })()`);
          await slide(1);
          await sleep(150);
          const r1 = await text('[data-testid="et-funnel-rate"]');
          await capture('act2-funnel-up');
          await slide(-1);
          await sleep(150);
          const r2 = await text('[data-testid="et-funnel-rate"]');
          // Act 2's first run starts fresh (288): with no science income yet every step reads
          // 0.0/day, so only a run with income is judged.
          const science = await evaluate(`document.querySelector('tr[data-res="science"] td:last-child')?.textContent.trim() ?? ''`);
          const income = /\/day/.test(science) && !/^[+]?0(\.0+)?\/day/.test(science);
          if (income && (r1 === r0 || r2 !== r0)) note('input', `Earth Tech's funnel: ${r0} -> up ${r1} -> down ${r2}`);
        }
        await key('Escape', 'Escape');
      }
      // The years to First Contact (2160), one hand retirement on the way.
      const met = await page.toFirstContact({ onRetire: () => looks('run-2'), on: onModal, jump });
      if (!met) note('input', `Act 2: no First Contact by ${await year()}`);
      else {
        await capture('act2-first-contact');
        await clear(() => exists('[data-testid="space-view"]'));
        if (!(await exists('[data-testid="space-view"]'))) await click('.nav-tile[data-nav="space"]', 'open Space');
        await waitFor(`!!document.querySelector('[data-testid="space-view"]')`, 'Space', 3000);
        const c = await concern();
        // 325: from `concern_start` (0) with no base rate, so only a sane share (329: the 10% here was 226's).
        if (!(c.pct >= 0 && c.pct <= 100)) note('text', `The alert level at the first scout reads "${c.text}" (0-100% expected)`);
        await capture('act2-space-first-scout');
        await key('Escape', 'Escape');
      }
      seen.clear();
      await looks('contact');
      // On to the arrival and the fall.
      for (let i = 0; i < 80 && (await timeline()) < 2; i++) {
        await jump(365);
        await clear(async () => (await timeline()) >= 2);
      }
      await clear();
      const t2 = await timeline();
      const y2 = await year();
      if (t2 !== 2 || y2 !== 2100) note('text', `after the fall: timeline ${t2}, ${y2} (timeline 2 in 2100 expected)`);
      await capture('act2-timeline-2');
      seen.clear();
      await looks('t2');
      if (await exists('[data-nav="cortex"]')) {
        await click('[data-nav="cortex"]', 'open the Cortex');
        await waitFor(`!!document.querySelector('[data-takeover="cortex"]')`, 'the Cortex', 5000);
        await knownFrame('opening the Cortex');
        await capture('act2-t2-cortex');
        await key('Escape', 'Escape');
        await knownFrame('closing the Cortex');
      }
      await click('.nav-tile[data-nav="space"]', 'open Space');
      await waitFor(`!!document.querySelector('[data-testid="space-view"]')`, 'Space', 3000);
      const c2 = await concern();
      // 325: every timeline starts at `concern_start`, 0 in the shipped config.
      if (Math.round(c2.pct) !== 0) note('text', `timeline 2's alert level reads "${c2.text}" in 2100 (0% expected)`);
      await key('Escape', 'Escape');
    } catch (e) {
      note('input', `the Act 2 probe: ${String(e).slice(0, 200)}`);
      await capture('act2-failure').catch(() => {});
    }
    try {
      await page.setCheats(false);
    } catch {}
  };

  /** HH_NEW (322): what 306-321 added, each from 2.1's checkpoint with cheats on, every
   * sub-step bounded by a timeout and its failure a finding: (a) ATLAS met by land bought
   * past his notice, his slides, his Adversaries card (Active once noticed), ~360 days of
   * his actions (no zero-sized Recent Activity line; a fracking line's days as his card's on
   * its day); (b) `while` programs in Text mode (no red line, the text unchanged through
   * Blocks and back); (c) the arrival battle with 30 warships: frame gaps sampled ~5 s past
   * its first 500 ms (that window's worst tagged known), a resize to the other width and back. */
  const newProbe = async () => {
    phase('306-328 (HH_NEW)');
    const text = (sel) => evaluate(`document.querySelector(${q(sel)})?.textContent ?? null`);
    const flat = (s) => (s ?? '').replace(/\s+/g, ' ').trim();
    const resetFrames = () => evaluate('window.__qaFrames && (window.__qaFrames.worst = 0)');
    // A held jump whose own compute is no frame gap a player sees (as act2Probe's).
    const jump = async (days) => {
      await evaluate(`window.hhDebug.cheat({ kind: 'set_boredom', amount: '0' })`);
      await evaluate(`window.hhDebug.jump(${Number(days)})`);
      await sleep(300);
      await resetFrames();
    };
    const seenScene = new Set();
    const onModal = async (kind, d) => {
      const k = kind === 'scene' ? d.text.slice(0, 40) : kind === 'story' ? d.quest : null;
      if (k && !seenScene.has(k)) {
        seenScene.add(k);
        await capture(`new-${kind}-${seenScene.size}`);
      }
    };
    const clear = (opts = {}) => page.clearModals({ on: onModal, ...opts });
    const toAct2 = () => page.toAct2({ quest: 'qexperiments_service', onLoad: () => evaluate(FRAMES), on: onModal, jump });
    /** A sub-step: its error (or its timeout) a finding, never a hang. */
    const step = async (name, ms, f) => {
      let timer;
      try {
        await Promise.race([f(), new Promise((_, no) => (timer = setTimeout(() => no(new Error(`timed out after ${ms / 1000} s`)), ms)))]);
      } catch (e) {
        note('input', `HH_NEW ${name}: ${String(e).slice(0, 200)}`);
        await capture(`new-${name}-failure`).catch(() => {});
      } finally {
        clearTimeout(timer);
      }
    };
    /** ATLAS's Recent Activity lines with a zero-sized action (they must write none). */
    const zeroLines = async () => {
      const lines = await evaluate(`[...document.querySelectorAll('[data-testid="activity-list"] li')].map((l) => l.textContent).filter((t) => /ATLAS/.test(t))`);
      for (const t of lines) if (/\b0 [A-Z][a-z]+.*cop(y|ies) off|costs 0 more|\b0% more/.test(t)) note('text', `a zero-sized ATLAS line in Recent Activity: "${flat(t)}"`);
    };
    /** Today's fracking lines against his card's rows (the Adversaries panel open):
     * the line's days are the row's on the day it fired. Returns whether one was compared. */
    const frackCheck = async () => {
      const r = await evaluate(`(() => {
        const now = Number(document.getElementById('day')?.dataset.day ?? -1);
        return { now, lines: [...document.querySelectorAll('[data-testid="activity-list"] li[data-kind="atlas_lunar_fracking"]')].map((l) => [Number(l.dataset.day), l.textContent]),
          rows: [...document.querySelectorAll('[data-testid="atlas-effects"] .muted')].map((e) => e.textContent.trim()) };
      })()`);
      atlasLog.push({ at: 'frack', ...r });
      // A held-off row of no copies is a zero-sized action too.
      for (const row of r.rows) if (/^0 \D+ off for/.test(row)) note('text', `ATLAS's card lists a fracking row of no copies: "${row}"`);
      // Fired today, or yesterday (its days one fewer by now): the line's days are the row's.
      const fresh = r.lines.filter(([d]) => d === r.now || d === r.now - 1);
      for (const [d, t] of fresh) {
        const m = t.match(/Lunar fracking, (\d+) (.+?) cop(?:y|ies) off for ([\d,]+) days?/);
        if (!m) continue;
        const n = Number(m[3].replace(/,/g, ''));
        // 322: the card's row as the line has it, "6 Refinery copies off for 2,318 days".
        const want = [n, n - (r.now - d)].map((k) => `${m[1]} ${m[2]} ${m[1] === '1' ? 'copy' : 'copies'} off for ${k.toLocaleString('en-US')} day`);
        if (!r.rows.some((row) => want.some((w) => row.startsWith(w)))) note('text', `ATLAS's fracking line "${flat(t)}" disagrees with his card ${r.now - d} day(s) later (${JSON.stringify(r.rows)})`);
      }
      return fresh.length > 0;
    };
    /** What the ATLAS sub-step read (`<pass dir>/new-atlas.json`). */
    const atlasLog = [];
    const atlasStatus = () => text('[data-testid="adversary-atlas"] .adv-status');
    const adversaries = async () => {
      if (!(await exists('[data-panel="adversaries"]'))) await panel('adversaries');
    };

    await step('atlas', 240_000, async () => {
      await toAct2();
      await page.grant('credits', 50000000);
      await panel('buildings');
      let card = null;
      for (let i = 0; i < 120 && !card; i++) {
        await evaluate(`document.querySelector('[data-testid="buy-land"]')?.click()`);
        await sleep(120);
        if (i % 10 !== 9) continue;
        await jump(1);
        for (let k = 0; k < 20; k++) {
          const t = (await text('[data-testid="scene"]')) ?? '';
          if (/ATLAS|PRIORITY/.test(t)) {
            card = t;
            break;
          }
          if (!(await exists('[data-testid="scene"], [data-testid="story-modal"], [data-testid="summary"]'))) break;
          await clear({ max: 1 });
        }
        await page.grant('credits', 50000000);
        if (!card && !(await exists('[data-panel="buildings"]'))) await panel('buildings');
      }
      if (!card) return note('input', `ATLAS: no story card after land bought for 12 days (${flat(await text('[data-testid="land-bar"]'))})`);
      for (let i = 0; i < 12 && (await exists('[data-testid="scene"]')); i++) {
        await capture(`new-atlas-slide-${i + 1}`);
        await click('[data-testid="scene"]', 'ATLAS slide');
        await sleep(400);
      }
      await clear();
      await jump(1);
      await clear();
      await panel('adversaries');
      await capture('new-atlas-card');
      if (/Away/.test((await atlasStatus()) ?? '')) note('text', `ATLAS's Adversaries card reads Away once he has noticed you (${flat(await text('[data-testid="atlas-notice"]')).slice(0, 100)})`);
      await zeroLines();
      for (let i = 0; i < 12; i++) {
        await jump(30);
        await clear();
        await adversaries();
        await zeroLines();
        await frackCheck();
      }
      await capture('new-atlas-card-360d');
      if (/Away/.test((await atlasStatus()) ?? '')) note('text', 'ATLAS\'s Adversaries card reads Away 360 days after he noticed you');
      // His next actions, each jumped to its day by the card's countdown: a fracking line
      // read against the card on the day it fired.
      let compared = false;
      for (let i = 0; i < 8 && !compared; i++) {
        const said = (await text('[data-testid="atlas-countdown"]')) ?? '';
        atlasLog.push({ at: 'countdown', day: await day(), said });
        const n = Number(said.match(/in (\d+) day/)?.[1] ?? 0);
        if (!n) break;
        await jump(n);
        await clear();
        await adversaries();
        compared = await frackCheck();
        if (!compared) {
          await jump(1);
          await clear();
          await adversaries();
          compared = await frackCheck();
        }
        await zeroLines();
      }
      if (compared) await capture('new-atlas-fracking');
    });
    writeFileSync(resolve(dir, 'new-atlas.json'), JSON.stringify(atlasLog, null, 1));

    await step('while', 90_000, async () => {
      if (!(await exists('[data-testid="calendar-year"]'))) await toAct2();
      await clear();
      const PROGRAMS = [
        ['nested3', ['while credits < 1000000', '  if energy < 1%', '    while science < 5', '      sell cloud compute', '  else', '    sell cloud compute', 'build solar panel']],
        ['two-whiles', ['while credits < 50', '  sell cloud compute', 'while energy < 10', '  buy power']],
      ];
      const norm = (s) => s.split('\n').map((l) => l.replace(/\s+$/, '')).filter(Boolean).join('\n');
      for (const [name, body] of PROGRAMS) {
        await panel('programs');
        if (!(await exists('[data-testid="text-editor"]'))) await click('[data-testid="mode-text"]', 'Text mode');
        await waitFor(`!!document.querySelector('[data-testid="text-editor-area"]')`, 'the text editor', 3000);
        const src = body.join('\n') + '\n';
        await setValue('[data-testid="text-editor-area"]', src);
        await sleep(500);
        const red = await evaluate(`[...document.querySelectorAll('[data-testid="text-editor"] [data-line-status="red"]')].map((e) => [Number(e.dataset.line) + 1, (e.getAttribute('title') ?? e.dataset.tip ?? '').slice(0, 80)])`);
        if (red.length) note('text', `\`while\` program ${name}: red lines ${JSON.stringify(red)}`);
        await capture(`new-while-${name}-text`);
        if (await evaluate(`!document.querySelector('[data-testid="text-editor-apply"]')?.disabled`)) await click('[data-testid="text-editor-apply"]', 'Apply');
        await click('[data-testid="mode-blocks"]', 'Blocks mode');
        await sleep(400);
        await capture(`new-while-${name}-blocks`);
        await click('[data-testid="mode-text"]', 'Text mode');
        await waitFor(`!!document.querySelector('[data-testid="text-editor-area"]')`, 'the text editor', 3000);
        const back = await evaluate(`document.querySelector('[data-testid="text-editor-area"]').value`);
        if (norm(back) !== norm(src)) note('text', `\`while\` program ${name} changed through Blocks and back: ${JSON.stringify(back).slice(0, 200)}`);
        await key('Escape', 'Escape');
      }
    });

    // (329) Program variables (328): numbers typed oddly into the panel take (no raw JSON
    // notice), a program with a header line and its variables reads with no red line, the
    // first switch to Blocks mode is quick (the font warm-up), the text survives Blocks and back.
    // 341: program rows keep their height through their status (334, 340's ruling), in
    // Blocks and the right column: build lines flip "have N" / "needs …" as credits and
    // circuits come and go, each row's height sampled every 250 ms for 8 s at 3x.
    await step('rows', 90_000, async () => {
      if (!(await exists('[data-testid="calendar-year"]'))) await toAct2();
      await clear();
      await panel('programs');
      if (!(await exists('[data-testid="text-editor"]'))) await click('[data-testid="mode-text"]', 'Text mode');
      await waitFor(`!!document.querySelector('[data-testid="text-editor-area"]')`, 'the text editor', 3000);
      await setValue('[data-testid="text-editor-area"]', ['build solar panel', 'buy power', 'load pads all', 'launch pads all', 'build data center', 'nonsense line', 'sell cloud compute'].join('\n') + '\n');
      await sleep(400);
      if (await evaluate(`!document.querySelector('[data-testid="text-editor-apply"]')?.disabled`)) await click('[data-testid="text-editor-apply"]', 'Apply');
      await click('[data-testid="mode-blocks"]', 'Blocks mode');
      await sleep(300);
      const sample = async (list) => {
        await evaluate(`(() => { window.__rows = {}; window.__ri = setInterval(() => {
          for (const li of document.querySelectorAll(${JSON.stringify(list)} + ' li[data-line]')) {
            const h = Math.round(li.getBoundingClientRect().height); if (!h) continue;
            const s = (li.querySelector('.line-status')?.textContent ?? '').trim();
            ((window.__rows[li.dataset.line] ??= {})[h] ??= []).push(s); } }, 250); })()`);
        await speed(3);
        for (let i = 0; i < 4; i++) {
          await sleep(2000);
          await evaluate(`window.hhDebug.cheat({ kind: 'grant', resource: ${JSON.stringify(['credits', 'circuits'])}[${i % 2}], amount: '400' })`);
        }
        await speed(0);
        const rows = await evaluate(`(() => { clearInterval(window.__ri); return Object.entries(window.__rows).map(([k, r]) => [Number(k) + 1, Object.entries(r).map(([h, s]) => h + ' px "' + [...new Set(s)].join('", "') + '"')]); })()`);
        for (const [line, hs] of rows) if (hs.length > 1) note('overflow', `program line ${line} (${list === '.block-lines' ? 'Blocks' : 'the right column'}) changes height with its status: ${hs.join(' / ')}`);
      };
      await sample('.block-lines');
      await capture('new-rows-blocks');
      await key('Escape', 'Escape');
      await sample('.lines:not(.block-lines)');
      await capture('new-rows-right');
    });

    await step('variables', 90_000, async () => {
      if (!(await exists('[data-testid="calendar-year"]'))) await toAct2();
      await clear();
      await panel('programs');
      if (!(await exists('[data-testid="variables-panel"]'))) return note('input', 'HH_NEW variables: no Variables panel with Cheats on');
      for (const [name, value] of [['HALF', '.5'], ['KILO', '1e3']]) {
        await setValue('.variable-new-name', name);
        await setValue('.variable-new-value', value);
        await click('[data-testid="variable-add"]', 'Add variable');
        await sleep(250);
        const notice = flat(await text('#notice'));
        if (/JSON|not a decimal/.test(notice)) note('text', `the Variables panel: "${value}" typed gave the notice "${notice.slice(0, 120)}"`);
        if (!(await exists(`[data-variable="${name}"]`))) note('input', `the Variables panel: ${name} = ${value} wasn't added`);
      }
      if (!(await exists('[data-testid="text-editor"]'))) await click('[data-testid="mode-text"]', 'Text mode');
      await waitFor(`!!document.querySelector('[data-testid="text-editor-area"]')`, 'the text editor', 3000);
      const src = ['RESERVE = 3000', '', 'while credits < RESERVE', '  if science > HALF', '    sell cloud compute', 'SET RESERVE = RESERVE + KILO', 'build solar panel'].join('\n') + '\n';
      await setValue('[data-testid="text-editor-area"]', src);
      await sleep(500);
      const red = await evaluate(`[...document.querySelectorAll('[data-testid="text-editor"] [data-line-status="red"]')].map((e) => Number(e.dataset.line) + 1)`);
      if (red.length) note('text', `a program with variables: red lines ${JSON.stringify(red)}`);
      await click('[data-testid="text-editor-apply"]', 'Apply');
      await sleep(300);
      await capture('new-variables-text');
      const ms = await evaluate(`new Promise((res) => { const t0 = performance.now(); document.querySelector('[data-testid="mode-blocks"]').click();
        requestAnimationFrame(() => requestAnimationFrame(() => res(Math.round(performance.now() - t0)))); })`);
      if (ms > 250) note('frame', `the first switch to Blocks mode took ${ms} ms`);
      await resetFrames();
      await capture('new-variables-blocks');
      await click('[data-testid="mode-text"]', 'Text mode');
      await waitFor(`!!document.querySelector('[data-testid="text-editor-area"]')`, 'the text editor', 3000);
      // The header is regenerated from the table: it lists every variable the body names (HALF and
      // KILO, added in the panel, come back in it), so only the body must survive unchanged.
      const norm = (s) => s.split('\n').map((l) => l.replace(/\s+$/, '')).filter((l) => l && !/^[A-Z][A-Z0-9_]* = /.test(l)).join('\n');
      const back = await evaluate(`document.querySelector('[data-testid="text-editor-area"]').value`);
      if (!/^RESERVE = 3000$/m.test(back)) note('text', `a program with variables lost its header line "RESERVE = 3000" through Blocks and back`);
      if (norm(back) !== norm(src)) note('text', `a program with variables changed through Blocks and back: ${JSON.stringify(back).slice(0, 200)}`);
      await key('Escape', 'Escape');
    });

    // (329) A fall with no fleet: the status bar behind the battle reads the arrival's year
    // (322: the day before, "2199, day 365"), and the timeline summary's wave line counts in words.
    await step('fall', 240_000, async () => {
      await toAct2();
      if (!(await evaluate(`window.hhDebug.cheat({ kind: 'to_arrival' })`))) note('input', 'HH_NEW fall: the to-arrival cheat refused');
      const open = () => exists('[data-testid="arrival-battle"]');
      for (let i = 0; i < 8 && !(await open()); i++) {
        await clear({ until: open });
        if (!(await open())) await jump(1);
      }
      if (!(await open())) return note('input', 'HH_NEW fall: the arrival battle never showed');
      const head = flat(await text('[data-testid="arrival-battle"]'));
      const year = /(\d{4}): the swarm arrives/.exec(head)?.[1];
      const date = flat(await text('#day'));
      if (year && !date.startsWith(year)) note('text', `behind the fall the status bar reads "${date}" under "${year}: the swarm arrives"`);
      await clear({
        arrivalMs: 150000,
        on: async (kind, d) => {
          if (kind === 'timeline-summary') {
            const line = flat(await text('[data-testid="timeline-summary-wave-bonus"]'));
            if (/\b0 arrival waves|\(0 waves\)/.test(line)) note('text', `the timeline summary's wave line: "${line.slice(0, 160)}"`);
            await capture('new-fall-summary');
          } else await onModal(kind, d);
        },
      });
    });

    await step('battle', 360_000, async () => {
      await toAct2();
      if (!(await evaluate(`window.hhDebug.cheat({ kind: 'warships', count: 30 })`))) note('input', 'HH_NEW battle: the warships cheat refused');
      if (!(await evaluate(`window.hhDebug.cheat({ kind: 'to_arrival' })`))) note('input', 'HH_NEW battle: the to-arrival cheat refused');
      const open = () => exists('[data-testid="arrival-battle"]');
      for (let i = 0; i < 8 && !(await open()); i++) {
        await clear({ until: open });
        if (await open()) break;
        await jump(1);
        if (i >= 3 && !(await open())) {
          await speed(1);
          for (let k = 0; k < 25 && !(await open()); k++) await sleep(100);
        }
      }
      const t0 = Date.now();
      if (!(await open())) return note('input', 'HH_NEW battle: the arrival battle never showed (warships, to_arrival, 8 held days)');
      // Its first 500 ms (one ~300 ms frame at the open, 322): read apart, tagged known.
      await sleep(Math.max(0, t0 + 500 - Date.now()));
      const opening = await evaluate(`(() => { const g = window.__qaFrames; const w = g ? g.worst : 0; if (g) g.worst = 0; return w; })()`);
      if (opening > FRAME_MS) note('frame', `a ${Math.round(opening)} ms frame gap as the arrival battle opens`, 'the battle opening, 322');
      // Frame gaps over ~5 s of the fight, from requestAnimationFrame; with them (341) the
      // follow camera's framing every 200 ms (`hhDebug.flock()`: craft outside the canvas).
      const gaps = async (ms) => {
        await evaluate(`(() => { window.__nf = []; window.__nfOn = true; let last = 0; window.__nfOut = 0;
          const f = (t) => { if (!window.__nfOn) return; if (last) window.__nf.push(t - last); last = t; requestAnimationFrame(f); };
          requestAnimationFrame(f);
          window.__nfI = setInterval(() => { const x = window.hhDebug.flock?.(); if (x && x.craft) window.__nfOut = Math.max(window.__nfOut, x.outside / x.craft); }, 200); })()`);
        await sleep(ms);
        const g = await evaluate(`(() => { window.__nfOn = false; clearInterval(window.__nfI); return { g: window.__nf, out: window.__nfOut }; })()`);
        return { n: g.g.length, max: Math.max(0, ...g.g), over: g.g.filter((x) => x > FRAME_MS).length, out: g.out };
      };
      const f1 = await gaps(5000);
      if (f1.over) note('frame', `the arrival battle: ${f1.over} frame gaps over ${FRAME_MS} ms in 5 s (worst ${Math.round(f1.max)} ms, ${f1.n} frames)`);
      if (f1.n < 50) note('frame', `the arrival battle: ${f1.n} frames in 5 s`);
      if (f1.out > 0.02) note('hidden', `the arrival battle: the follow camera left ${Math.round(f1.out * 100)}% of the craft off the canvas`);
      // A timeline's last wave holds the clock: its line beside Skip says the base waits (341).
      const alone = await evaluate(`document.querySelector('[data-testid="battle-fights-alone"]')?.textContent ?? ''`);
      const ending = await evaluate(`window.hhDebug.screens().fall !== null`);
      if (ending && !/waits/.test(alone)) note('text', `a fall's battle says "${alone}" while the clock is held`);
      await resetFrames();
      await capture('new-battle-5s');
      // The other width mid-fight and back (captureAt drops the resize's own gap).
      const other = widths.find((w) => w !== width) ?? (width >= 1920 ? 1280 : 1920);
      await captureAt({ width: other, dir, shots }, `${String(moment).padStart(3, '0')}-new-battle-at-${other}.png`, `new-battle-at-${other}`);
      const f2 = await gaps(2000);
      if (f2.over) note('frame', `the arrival battle after a resize to ${other} and back: worst ${Math.round(f2.max)} ms`);
      if (f2.out > 0.02) note('hidden', `the arrival battle after a resize: the follow camera left ${Math.round(f2.out * 100)}% of the craft off the canvas`);
      await resetFrames();
      await capture('new-battle-resized-back');
      // Its end by Skip (338: a wave plays at one watchable speed), the summary shot, every
      // screen after it cleared (each later wave skipped too).
      const fastest = () => evaluate(`document.querySelector('[data-testid="battle-skip"]')?.click()`);
      await fastest();
      // Skip plays the rest of the wave in one step (338's skip_to: ~0.3 s): its frame is
      // read apart, tagged known (docs/qa-wont-fix.md, 341).
      await sleep(800);
      const skipped = await evaluate(`(() => { const g = window.__qaFrames; const w = g ? g.worst : 0; if (g) g.worst = 0; return w; })()`);
      if (skipped > FRAME_MS) note('frame', `a ${Math.round(skipped)} ms frame gap as Skip ends the arrival battle`, "Skip's one step, 341");
      await clear({
        arrivalMs: 150000,
        on: async (kind, d) => {
          if (kind === 'arrival') await fastest();
          else if (kind === 'arrival-ended') {
            if (d.ms > 5000) note('input', `the arrival battle (30 warships, skipped) took ${Math.round(d.ms / 1000)} s to let Continue`);
            await capture('new-battle-ended');
          } else await onModal(kind, d);
        },
      });
    });
    try {
      await page.setCheats(false);
    } catch {}
  };

  try {
    if (ACT2_ONLY || NEW_ONLY) {
      await load();
      await page.readStory();
      // The pass's theme (252: HH_ACT2=only shot every pass light).
      if (theme !== 'light') {
        await panel('options');
        await click(`#theme [data-theme-pick="${theme}"]`, `theme ${theme}`);
      }
      if (ACT2_ONLY) await act2Probe();
      if (NEW) await newProbe();
      ended = true;
    } else {
    // A fresh browser: first visit, then a new game on the pass's seed from the debug menu.
    await load();
    await capture('first-visit');
    await page.readStory();
    await panel('options');
    // The pass's theme, picked from Options as a player would.
    if (theme !== 'light') await click(`#theme [data-theme-pick="${theme}"]`, `theme ${theme}`);
    if ((await evaluate('document.documentElement.dataset.theme')) !== theme) note('input', `the Options theme toggle did not switch to ${theme}`);
    // Cheats off before the new game (381): on by default, they own every programming unlock
    // from day 0 (293), and run 1's loop, which ends once the Programs tile shows, ended on
    // day 0 with nothing played.
    await page.setCheats(false);
    if (!(await exists('#seed'))) await click('[data-testid="debug"] .fold-head', 'debug fold');
    await setValue('#seed', seed);
    await click('#new-game', 'new game');
    await capture('new-game');
    // Act 1's scene (172) stands before 1.1's objective modal: read through its slides.
    for (let i = 0; i < 10 && (await exists('[data-testid="scene"]')); i++) await click('[data-testid="scene"]', 'scene slide');
    // The modal takes the focus a frame after the last slide goes (204: read at once, its
    // button "didn't have the keyboard"; with real keys it does, 204's probe.mjs).
    await sleep(300);
    if (await exists('[data-testid="story-modal"]')) await introProbe();
    if ((await page.readStory()).length === 0 && !introRead) note('text', 'a new game opened no story modal for its first quest');

    // Run 1, Act 1's one run (288: no retirement, no boredom cap), played from the screen:
    // buildings in a fixed order, a program that sells compute or buys what the next
    // building lacks, loads and launches. e2e.mjs's playOpening is the other copy, kept apart
    // on purpose: it stops at Full Load and checks the story on the way (its own ORDER, a
    // full 20 / 100 cargo before a launch), where this one plays on to look at screens (a
    // longer ORDER, a launch at 10 cargo, but a full pad during Full Load; Programming goes
    // on sale only as Friends in High Places starts, bought then, which ends the played part).
    const ORDER = [
      ['solar_panel', 2], ['excavator', 1], ['smelter', 1], ['solar_panel', 3], ['excavator', 2],
      ['storage_depot', 1], ['solar_panel', 4], ['launch_pad', 1], ['solar_panel', 5], ['refinery', 1],
      ['excavator', 3], ['refinery', 2], ['solar_panel', 7], ['fabricator', 1], ['research_lab', 1], ['data_center', 2],
    ];
    const look = () =>
      evaluate(`(() => {
        const res = {};
        for (const tr of document.querySelectorAll('tr[data-res]')) res[tr.dataset.res] = Number(tr.dataset.amount);
        return { res, quest: document.querySelector('[data-testid="quest"]')?.dataset.quest ?? null,
          lines: [...document.querySelectorAll('.lines li')].map((li) => li.dataset.command),
          summary: !!document.querySelector('[data-testid="summary"]'),
          nav: [...document.querySelectorAll('.nav-tile')].map((t) => t.dataset.nav) };
      })()`);
    const seenNav = new Set();
    /** Blueprints research already done (or never offered) this pass. */
    const doneResearch = new Set();
    let quest = null;
    let story = null;
    /** Scenes read in moments() (each first slide captured once). */
    const scenesRead = new Set();
    /** Screens worth a look as they come: a new tile, a story text, a new quest. */
    const moments = async (s) => {
      // A full-screen scene (ATLAS's in scenario cortex, which starts past his notice land)
      // stands over every screen until read: its first slide captured, then read through.
      for (let i = 0; i < 12 && (await exists('[data-testid="scene"]')); i++) {
        const k = ((await evaluate(`document.querySelector('[data-testid="scene"]')?.textContent ?? ''`)) ?? '').slice(0, 40);
        if (i === 0 && !scenesRead.has(k)) {
          scenesRead.add(k);
          await capture(`scene-${scenesRead.size}`);
        }
        await click('[data-testid="scene"]', 'scene slide');
        await sleep(150);
      }
      // The main-story modal: each page read, the first of each quest's captured.
      for (let i = 0; i < 40 && (await exists('[data-testid="story-modal"]')); i++) {
        const id = await evaluate(`document.querySelector('[data-testid="story-modal"]').dataset.quest`);
        if (id !== story) {
          story = id;
          // A main-story transition only: a one-off event's popup (112) comes on its own day.
          if (i === 0 && content.quests.has(id)) await transitionDayProbe();
          await capture(`story-${story}`);
          if (i === 0 && !heldEnterDone) {
            await heldEnterProbe();
            continue;
          }
        }
        await click('[data-testid="story-next"]', 'story next');
      }
      if (s.quest !== quest) {
        quest = s.quest;
        // A progress line per quest, so a stalled run 1 shows where it stopped.
        console.log(`  ${tag} ${elapsed()} day ${lastDay}, quest ${quest}, credits ${s.res.credits ?? '-'}`);
        await capture(`quest-${quest}`);
      }
      for (const id of s.nav)
        if (!seenNav.has(id)) {
          seenNav.add(id);
          await panel(id);
          await capture(`panel-${id}`);
        }
    };
    await speed(3);
    await sleep(1500);
    await speed(RUN1_SPEED);
    const started = Date.now();
    let retireTileNoted = false;
    // Act 1 never ends on its own before the Telescope: the played part ends once
    // Programming is bought, or after RUN1_MS (the autopilot plays the rest).
    while (Date.now() - started < RUN1_MS) {
      const s = await look();
      if (s.summary) {
        note('input', `Act 1's run 1 ended in a run summary on day ${await day()} (quest ${s.quest}): Act 1 has no retirement`);
        break;
      }
      await moments(s);
      if (s.nav.includes('retirement') && !retireTileNoted) {
        retireTileNoted = true;
        note('input', `Act 1 shows the Retirement tile (quest ${s.quest}): it opens only at Act 1's end`);
      }
      if (s.nav.includes('programs')) break;
      await panel('buildings');
      const bs = await page.buildings();
      const goal = ORDER.find(([id, n]) => bs[id] && bs[id].owned < n);
      if (goal && bs[goal[0]].buyable) {
        // The run may end (a forced retirement's summary) between the read and the click.
        if (await exists(`[data-testid="buy-${goal[0]}"]`)) await click(`[data-testid="buy-${goal[0]}"]`, `buy ${goal[0]}`);
        continue;
      }
      const credits = s.res.credits ?? 0;
      let cmd = 'cloud_compute';
      // Blueprints research (the Smelter's, then the Refinery's) and Programming (on sale from Friends in High Places),
      // bought with Buy Science (Programming opens the Programs view the pass looks at).
      const want = ['basic_blueprints', 'advanced_blueprints', 'programming'].find(
        (r) => s.nav.includes('research') && !doneResearch.has(r) && (r !== 'programming' || (!s.nav.includes('programs') && !!s.quest && !BEFORE_PROGRAMMING.includes(s.quest))),
      );
      if (want) {
        await panel('research');
        const r = await evaluate(`(() => { const c = document.querySelector('[data-testid="research-${want}"]'); return c ? { done: c.classList.contains('done'), can: c.classList.contains('can-buy') } : null; })()`);
        // Not on sale yet (no card: Advanced Blueprints before First Shipment completes) is not done.
        if (r?.done) doneResearch.add(want);
        else if (!r) {
          // fall through to the rest of the look
        } else if (r.can) {
          await click(`[data-testid="research-${want}"]`, `research ${want}`);
          continue;
        } else if (credits >= 10 && !(goal && bs[goal[0]].buyable)) {
          await page.runOnly('buy_science', s.lines, { skipDisabled: true });
          await sleep(60);
          continue;
        }
      }
      if ((bs.launch_pad?.owned ?? 0) > 0) {
        await panel('launch_pads');
        // A new pad has No cargo: pick Helium-3, or Titanium while First Shipment allows only that.
        if ((await evaluate(`document.querySelector('[data-pad="0"] select')?.value ?? null`)) === '') {
          await setValue('[data-pad="0"] select', await evaluate(padGood(0)));
          continue;
        }
        // Full Load wants a full pad of Helium-3: point the pad at it (First Shipment left it
        // on Titanium; a switch returns what is loaded) and hold the launch until the pad is
        // full and fueled (Ready); First Shipment at 20 titanium
        // (its goal: 20+ in one shipment); otherwise launch at 10.
        const fullLoad = s.quest === 'qfull_load';
        const firstLoad = s.quest === 'qfirst_shipment' ? 20 : 10;
        if (fullLoad && (await evaluate(`document.querySelector('[data-pad="0"] select')?.value ?? 'he3'`)) !== 'he3' && (await evaluate(padGood(0))) === 'he3') {
          await setValue('[data-pad="0"] select', 'he3');
          continue;
        }
        const cargo = Number(await evaluate(`document.querySelector('[data-pad="0"]')?.dataset.cargo ?? 0`));
        const full = (await evaluate(`document.querySelector('[data-pad="0"]')?.dataset.padState ?? ''`)) !== 'loading';
        const launchAt = fullLoad ? (await evaluate(`document.querySelector('[data-pad="0"]')?.dataset.ready === 'true'`)) : cargo >= firstLoad;
        if (launchAt && (await evaluate(`!document.querySelector('[data-testid="launch-0"]')?.disabled`))) {
          await click('[data-testid="launch-0"]', 'launch');
          await capture('launched');
          continue;
        }
        // (A forced retirement since the read takes the pad with it.)
        const good = await evaluate(`document.querySelector('[data-pad="0"] select')?.value ?? null`);
        if (good === null) continue;
        if ((s.res.propellant ?? 0) < 20 && credits >= 12) cmd = 'buy_propellant';
        else if ((s.res[good] ?? 0) >= 5 && (fullLoad ? !full : cargo < firstLoad)) cmd = 'load_pads';
      } else if (goal) cmd = shortCommand(bs[goal[0]].short, credits) ?? cmd;
      await page.runOnly(cmd, s.lines, { skipDisabled: true });
      await sleep(60);
    }
    phase("run 1's end");
    // The program panel's frame at a person's speed and the span coloring above 10x.
    if (!(await exists('[data-testid="summary"]'))) {
      await frameProbe(3, 'run1');
      if (!(await exists('[data-testid="summary"]'))) await frameProbe(FAST, 'run1');
      await speed(RUN1_SPEED);
    }
    // Every panel once at the end of run 1, and the Events folds open.
    for (const id of (await look()).nav) {
      await moments(await look());
      await panel(id);
      await capture(`run1-${id}`);
    }
    await capture('run1-events-open');
    if (!(await exists('[data-testid="summary"]'))) {
      await breakdownProbe('run1');
      await padProbe('run1');
    }
    // Programming (on sale from Friends in High Places' start) opens the Programs view, which
    // the scenarios' probes use: if the played part did not buy it, the debug autopilot's
    // quest step (window.hhDebug) plays on to Friends in High Places (it never buys
    // Programming), and the debug grant's science buys it.
    if (!(await exists('.nav-tile[data-nav="programs"]'))) {
      await autopilotTo(pastProgramming, 'run1');
      await page.grant('science', '1000');
      await panel('research');
      if (await exists('[data-testid="research-programming"]')) await click('[data-testid="research-programming"]', 'research programming');
      if (!(await exists('.nav-tile[data-nav="programs"]'))) note('input', 'run 1: Programming could not be bought (the autopilot never reached Friends in High Places?)');
      await capture('programming-bought');
    }
    await programsProbe();
    phase("Act 1's end");
    // The Telescope ends Act 1's one run at once (288): the autopilot's quest steps finish
    // it, the run retires with no choice into Act 2 (2120, run 2), its scene in place of a
    // run summary.
    const inAct2 = () => exists('[data-testid="calendar-year"]');
    await autopilotTo(inAct2, 'act1-end');
    await page.clearModals({
      on: async (kind) => {
        if (kind === 'summary') note('text', "Act 1's end showed a run summary: the Telescope's scene stands in for it (288)");
        await capture(`act1-end-${kind}`);
      },
    });
    await speed(0);
    if (!(await inAct2())) {
      note('input', `the Telescope never took the career into Act 2 (quest ${await pinnedQuest()}, run ${await run()})`);
      // Act 1 has no Retire: Act 2 by the debug route, so the pass goes on.
      await page.toAct2({ quest: 'qexperiments_service', onLoad: () => evaluate(FRAMES) });
    } else if ((await page.year()) !== 2120 || (await run()) !== 2) note('input', `Act 2 began in ${await page.year()}, run ${await run()} (2120, run 2 expected)`);
    // (The autopilot reads its own popups, Act 2's scene among them: nothing is left to see.)
    await capture('act2-start');
    // The first retirement's unlocks (the Retirement tile) land at the new run's first day's end.
    await page.heldJump(1);
    await page.clearModals();
    await speed(0);
    phase('retirement');
    // A voluntary Retire in Act 2's first run (Act 1 has none), the summary, the next run.
    const runRetired = await run();
    await panel('retirement');
    await click('[data-testid="retire"]', 'retire');
    await capture('retire-confirm');
    await click('[data-testid="retire-confirm"]', 'retire confirm');
    await waitFor(`!!document.querySelector('[data-testid="summary"]')`, 'the run summary', 3000);
    await capture('run-summary');
    // Keys while the summary is up must not start the clock.
    const d0 = await day();
    await evaluate(`document.body.dispatchEvent(new KeyboardEvent('keydown', { key: ' ', bubbles: true }))`);
    await evaluate(`document.body.dispatchEvent(new KeyboardEvent('keydown', { key: '3', bubbles: true }))`);
    await sleep(800);
    if ((await day()) !== d0) note('input', 'keys during the run summary started the clock');
    // A reload with the summary up: it is still up, the clock still stopped.
    // (Behind a reloaded summary the ended run's last day still shows, as before it: 124.)
    await load();
    const r0 = await day();
    await sleep(800);
    if (!(await exists('[data-testid="summary"]')) || (await day()) !== r0) note('input', `reload during the run summary: summary ${await exists('[data-testid="summary"]')}, day ${r0} -> ${await day()}`);
    await capture('run-summary-reloaded');
    await page.clearModals();
    if ((await run()) !== runRetired + 1) note('input', `after Continue the run is ${await run()}, not ${runRetired + 1}`);
    await capture('run2-start');
    // Odd input: mash a Buy and the speed keys, resize narrow and back; nothing may throw.
    await panel('buildings');
    await evaluate(`(() => { const b = document.querySelector('[data-testid="buy-solar_panel"]'); for (let i = 0; i < 25; i++) b?.click(); })()`);
    await evaluate(`(() => { for (const k of '1234512345 5 ') document.body.dispatchEvent(new KeyboardEvent('keydown', { key: k, bubbles: true })); })()`);
    await send('Emulation.setDeviceMetricsOverride', { width: 1024, height: 700, deviceScaleFactor: 1, mobile: false });
    await sleep(300);
    await send('Emulation.setDeviceMetricsOverride', { width, height: HEIGHT, deviceScaleFactor: 1, mobile: false });
    await sleep(300);
    await capture('after-mashing');
    // Run 3 since 288 (its captures keep the `run2-` names).
    phase('run 3');
    // Run 3 at 10x, then a reload: the save must come back.
    await speed(FAST);
    const d2 = await day();
    const t2 = Date.now();
    while ((await day()) < d2 + RUN2_DAYS && Date.now() - t2 < 60_000) {
      const s = await look();
      if (s.summary) {
        await capture('run2-summary');
        await click('[data-testid="continue"]', 'continue');
      }
      await moments(s);
      await sleep(200);
    }
    await cardProbe('run2');
    for (const id of ['buildings', 'stats', 'story', 'achievements', 'retirement']) {
      if (!(await exists(`.nav-tile[data-nav="${id}"]`))) continue;
      await panel(id);
      await capture(`run2-${id}`);
    }
    await speed(0);
    const savedDay = await day();
    const savedRun = await run();
    await load();
    if ((await day()) !== savedDay || (await run()) !== savedRun) note('input', `reload: day ${savedDay} run ${savedRun} came back as day ${await day()} run ${await run()}`);
    await capture('reloaded');
    // The replay check over the whole career, from the debug menu.
    await panel('options');
    if (!(await exists('#check-replay'))) await click('[data-testid="debug"] .fold-head', 'debug fold');
    await click('#check-replay', 'check replay');
    const n = await evaluate(`document.getElementById('notice')?.textContent ?? ''`);
    if (!/^Replay ok/.test(n)) note('console', `replay check: ${n}`);
    await capture('replay-check');
    phase('the late panels, cheats');
    // With cheats, on this career (in Act 2, retired once): the late panels
    // with science to spend.
    await page.cheats();
    // Grants fill to the caps, so each buy is followed by a refill (a Storage Depot first,
    // to raise the caps a Data Center's price needs), up to a Research Lab: the late
    // panels (Research, and what research opens) get audited too.
    const grant = async () => {
      for (const [res, amt] of [['credits', '1000000'], ['science', '100000'], ['regolith', '500'], ['circuits', '200'], ['titanium', '200']]) {
        await page.grant(res, amt);
      }
    };
    await grant();
    // The Lab needs Advanced Blueprints (research is wiped at a retirement).
    for (const id of ['basic_blueprints', 'advanced_blueprints']) {
      await panel('research');
      if (await exists(`[data-testid="research-${id}"].can-buy`)) await click(`[data-testid="research-${id}"]`, `research ${id}`);
    }
    for (const id of ['storage_depot', 'storage_depot', 'data_center', 'research_lab']) {
      await panel('buildings');
      if (await exists(`[data-testid="buy-${id}"].can-buy`)) await click(`[data-testid="buy-${id}"]`, `buy ${id}`);
      await grant();
    }
    // In Act 2 by now, so past Friends in High Places already: this ends at once unless a
    // career short of it got here, which the debug autopilot's quest step plays on, a step
    // at a time; each step must finish and move the quest.
    await autopilotTo(pastProgramming, 'late');
    if (!(await exists('.nav-tile[data-nav="research"]'))) note('input', 'the late phase never opened Research: its panels went unaudited');
    for (let round = 0; round < 4; round++) {
      await speed(10);
      await sleep(800);
      await speed(0);
      await moments(await look());
      if (!(await exists('.nav-tile[data-nav="research"]'))) continue;
      await panel('research');
      const buyable = await evaluate(`[...document.querySelectorAll('.card.research[aria-disabled="false"]')].map((b) => b.dataset.testid)`);
      for (const t of buyable) await click(`[data-testid="${t}"]`, t);
    }
    for (const id of (await look()).nav) {
      await panel(id);
      await capture(`late-${id}`);
    }
    await cardProbe('late');
    // The other theme from Options: the late screens again in it.
    const other = theme === 'dark' ? 'light' : 'dark';
    await panel('options');
    await click(`#theme [data-theme-pick="${other}"]`, `theme ${other}`);
    for (const id of ['buildings', 'commands', 'launch_pads', 'research', 'projects', 'ideologies', 'stats']) {
      if (!(await exists(`.nav-tile[data-nav="${id}"]`))) continue;
      await panel(id);
      await capture(`other-theme-${other}-${id}`);
    }
    await panel('options');
    await click(`#theme [data-theme-pick="${theme}"]`, `theme ${theme}`);
    // A forced retirement at 10x: boredom set just under its cap, the clock run.
    await panel('options');
    // At the cap the Resources row shows ("229 / 1,200"; a tunable), not just under it: a
    // career with Cheat Fountains loses boredom by the day and would never get there.
    const boredomCap = await evaluate(`Number((document.querySelector('[data-res="boredom"]')?.closest('tr')?.textContent.match(/\\/\\s*([\\d,]+)/)?.[1] ?? '1000').replace(/,/g, ''))`);
    await page.setBoredom(boredomCap);
    // The summary comes up over Buildings: a double-click on Continue must not let its
    // second click land on whatever the summary covered (a card buys on a click).
    await panel('buildings');
    const runBefore = await run();
    await speed(FAST);
    try {
      await waitFor(`!!document.querySelector('[data-testid="summary"]')`, 'the forced retirement', 15000);
      const said = await evaluate(`document.querySelector('[data-testid="summary"]').textContent`);
      if (!/overwhelms you.*new facility/.test(said)) note('text', `forced retirement summary: ${said.slice(0, 80)}`);
      const d = await day();
      await sleep(700);
      // The ended run's last day stays behind the summary until Continue (104).
      if ((await day()) !== d || !(await exists('[data-testid="summary"]'))) note('input', `forced retirement: day ${d} -> ${await day()} under the summary`);
      // Its "ended on" date is the one the status bar shows behind it (134: a day later).
      const dates = await evaluate(`[(document.querySelector('[data-testid="summary"] h2')?.textContent ?? '').replace(/^.*ended on /, ''), document.getElementById('day')?.textContent ?? '']`);
      // Only the same form is compared: 252 found the summary dating Act 2 by the run ("Year 1,
      // day 180") and the status bar by the calendar; 297 put Act 2's dates on the calendar
      // everywhere, so the guard now only skips a mixed pair should one come back.
      const sameForm = /^Year \d/.test(dates[0]) === /^Year \d/.test(dates[1]);
      if (sameForm && dates[0] !== dates[1]) note('text', `forced retirement: the summary says it ended on ${dates[0]}, the status bar behind it ${dates[1]}`);
      await capture('forced-summary');
      // The cards behind the summary are the ended run's (104): count the save's Buy actions.
      const owned = `JSON.parse(localStorage.getItem('hh.save')).actions.filter((a) => a.action.type === 'buy').length`;
      const o0 = await evaluate(owned);
      const p = await evaluate(`(() => { const r = document.querySelector('[data-testid="continue"]').getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()`);
      await mouse(p.x, p.y, { clicks: 2 });
      const under = await evaluate(`(() => { const e = document.elementFromPoint(${p.x}, ${p.y}); return e ? (e.closest('.card, button')?.className ?? e.tagName) : ''; })()`);
      const hint = await evaluate(`[...document.querySelectorAll('.buy-hint.short')].map((h) => h.textContent).join(' ')`);
      if ((await evaluate(owned)) !== o0 || hint) note('input', `a double-click on Continue: its second click landed on ${under} (Buy actions ${o0} -> ${await evaluate(owned)}${hint ? `, hint "${hint}"` : ''})`);
      // Nor selects what it landed on (165: the whole panel under it highlighted).
      if (await selection()) note('input', `a double-click on Continue selected text under it: "${(await selection()).slice(0, 40)}"`);
      await evaluate('getSelection().removeAllRanges()');
      await sleep(500);
      if ((await run()) !== runBefore + 1) note('input', `forced retirement: after Continue the run is ${await run()}, not ${runBefore + 1}`);
      if ((await evaluate(`document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed`)) !== '1') note('input', 'Continue after a forced retirement did not start the new run at 1x');
      await speed(0);
    } catch (e) {
      note('input', `forced retirement: ${String(e).slice(0, 120)}`);
    }
    // The save's size (localStorage holds about 5 MB).
    const saveKb = await evaluate(`(localStorage.getItem('hh.save') ?? '').length / 1024`);
    if (saveKb > 2048) note('memory', `the save is ${Math.round(saveKb)} KB`);
    // The play log on disk replays to the logged fingerprint (`hh-sim playlog`).
    await panel('options');
    if (!(await exists('[data-testid="playlog-status"]'))) await click('[data-testid="debug"] .fold-head', 'debug fold');
    const career = await evaluate(`document.querySelector('[data-testid="playlog-status"]')?.dataset.career ?? ''`);
    const logDir = await evaluate(`fetch('/__playlog?career=' + encodeURIComponent(${q(career)})).then((r) => r.ok ? r.json() : {}).then((j) => j.dir ?? '').catch(() => '')`);
    const exe = process.platform === 'win32' ? '.exe' : '';
    const given = process.env.HH_SIM;
    // HH_SIM may name the binary without Windows' .exe (as the default path does not).
    // Absolute: it runs from the repo root (204: a relative HH_SIM failed to spawn there and
    // the null output stopped the pass).
    const sim = resolve(given ? (existsSync(given) || !existsSync(given + exe) ? given : given + exe) : resolve(here, '../../target/release/hh-sim' + exe));
    if (career && logDir && existsSync(sim)) {
      await sleep(3000); // the page sends its log every 2 s
      const file = resolve(logDir, `${career}.jsonl`);
      const r = spawnSync(sim, ['playlog', file], { encoding: 'utf-8', cwd: resolve(here, '../..') });
      // Reproduced, or not checkable yet (no checkpoint at the last tick so far): fine.
      if (!/final state reproduced|no fingerprint at its last tick/.test(r.stdout ?? '')) note('console', `hh-sim playlog ${file}: ${`${r.error ?? ''}${r.stdout ?? ''}${r.stderr ?? ''}`.slice(0, 300)}`);
    } else note('console', `play log not checked (career ${career || '-'}, dir ${logDir || '-'}, ${existsSync(sim) ? 'hh-sim found' : `no ${sim}`})`);
    /** The notice line's text ('' when none). */
    const noticeText = () => evaluate(`document.getElementById('notice')?.textContent ?? ''`);
    /** The live autoplayer (158; cheats on): its toolbar in the bottom bar, every option of
     * every select in Options' Autoplayer section (249) taken without a refusal, On at 10x playing days, a jump ahead with it on
     * playing every day asked (165: it stopped at the first popup), Off saving a checkpoint
     * that lists with Load on, and Load reloading the page to that checkpoint's day. */
    const autoplayProbe = async () => {
      phase('the autoplayer');
      try {
        await page.cheats();
        await waitFor(`!!document.getElementById('autoplay-toggle')`, 'the autoplayer toolbar', 3000);
        await capture('autoplay-toolbar');
        await evaluate(`document.querySelector('.nav-tile[data-nav="options"]')?.click()`);
        await waitFor(`!!document.querySelector('[data-testid="autoplayer"] select')`, "Options' Autoplayer section", 3000).catch(() => {});
        const selects = await evaluate(`[...document.querySelectorAll('[data-testid="autoplayer"] select')].map((s) => ({ id: s.id, value: s.value, options: [...s.options].map((o) => o.value) }))`);
        if (!selects.length) note('input', "Options' Autoplayer section has no parameter selects");
        for (const s of selects) {
          for (const o of s.options) {
            await setValue(`#${s.id}`, o);
            const said = await noticeText();
            if (/Autoplayer:/.test(said)) note('input', `autoplayer ${s.id} = ${o} refused: ${said.slice(0, 120)}`);
          }
          await setValue(`#${s.id}`, s.value);
        }
        await click('#autoplay-toggle', 'autoplay on');
        if ((await evaluate(`document.getElementById('autoplay')?.dataset.on`)) !== '1') note('input', `autoplay On did not take: ${(await noticeText()).slice(0, 120)}`);
        const d0 = await day();
        await speed(FAST);
        await sleep(3000);
        await speed(0);
        await moments(await look());
        if (await exists('[data-testid="summary"]')) await click('[data-testid="continue"]', 'continue');
        const d1 = await day();
        if (d1 === d0) note('input', `the autoplayer at ${FAST}x played no day in 3 s (day ${d0})`);
        // A jump ahead with it on plays every day asked, unless a retirement ends the run.
        const r0 = await run();
        await page.jump(60);
        await sleep(300);
        const d2 = await day();
        if ((await run()) === r0 && !(await exists('[data-testid="summary"]')) && d2 !== d1 + 60) note('input', `a 60-day jump with the autoplayer on went day ${d1} -> ${d2}`);
        await moments(await look());
        if (await exists('[data-testid="summary"]')) await click('[data-testid="continue"]', 'continue');
        await capture('autoplay-on');
        await page.cheats();
        await click('#autoplay-toggle', 'autoplay off');
        const said = await noticeText();
        const name = (said.match(/saved checkpoint "([^"]+)"/) ?? [])[1];
        if (!name) note('input', `autoplay Off saved no checkpoint: "${said.slice(0, 120)}"`);
        await page.debugMenu();
        const rows = await evaluate(`[...document.querySelectorAll('[data-testid="checkpoints"] .checkpoint')].map((p) => ({ text: p.textContent, off: p.querySelector('.checkpoint-load')?.disabled ?? true }))`);
        await capture('autoplay-checkpoints');
        const row = rows.find((r) => name && r.text.includes(name));
        if (name && !row) note('input', `checkpoint "${name}" not listed in Options`);
        else if (row?.off) note('input', `checkpoint "${name}" listed with its Load off`);
        if (row && !row.off) {
          const want = await day();
          await click('[data-testid="checkpoints"] .checkpoint .checkpoint-load', 'load checkpoint');
          await sleep(1500);
          await waitFor(READY, 'the page after a checkpoint load', 30000);
          await evaluate(FRAMES);
          await moments(await look());
          if ((await day()) !== want) note('input', `a checkpoint loaded to day ${await day()}, saved on day ${want}`);
        }
      } catch (e) {
        note('input', `autoplayer probe: ${String(e).slice(0, 160)}`);
      }
      try {
        await page.setCheats(false);
      } catch {}
    };
    /** Scenario speculator_crowd (162): five speculators, played on to their first burst
     * (10-day jumps): the Recent Activity line names the target and the splash, the card's
     * count, the tracker's and the burst's pools agree, each market's pool reads the same
     * on the card and in Launch Pads' Markets (with Market Awareness), and no pool reads 0
     * while above 0 (165: "<0.1"). */
    const speculatorProbe = async (when) => {
      const burst = `!!document.querySelector('[data-testid="events-activity"] li[data-kind="speculator_burst"]')`;
      try {
        // Recent Activity unfolded: a folded section renders no lines to find the burst in.
        if (await evaluate(`document.querySelector('[data-testid="events-activity"] .fold-head')?.getAttribute('aria-expanded') === 'false'`)) await click('[data-testid="events-activity"] .fold-head', 'activity fold');
        // One good a pad, as the scenario says: four pads on Helium-3 never fill from its stock,
        // so nothing launches and no burst comes.
        await panel('launch_pads');
        const goods = ['he3', 'titanium', 'circuits', 'propellant'];
        for (let i = 0; i < goods.length; i++) if (await exists(`.card.pad[data-pad="${i}"] select`)) await setValue(`.card.pad[data-pad="${i}"] select`, goods[i]);
        for (let i = 0; i < 45 && !(await evaluate(burst)); i++) {
          await page.jump(10);
          await sleep(150);
          await page.readStory();
          if (await exists('[data-testid="summary"]')) break;
        }
        if (!(await evaluate(burst))) return note('input', `${when}: no speculator burst by day ${await day()}`);
        const line = await evaluate(`document.querySelector('[data-testid="events-activity"] li[data-kind="speculator_burst"]').textContent`);
        // After its date; the chip's SVG title repeats the good's name in the text, unseen.
        if (!/^Year \d+, day \d+: Speculator burst: [\d.,KM]+ speculators target .+, [\d.,KM]+ more spill onto the other markets$/.test(line.trim())) note('text', `${when}: the burst line reads "${line}"`);
        await panel('adversaries');
        await capture(`scenario-${when}-burst`);
        const card = await evaluate(`(() => {
          const c = document.querySelector('[data-testid="adversary-speculators"]');
          const pools = Object.fromEntries([...document.querySelectorAll('[data-testid="speculator-pools"] tr')].map((tr) => [tr.children[0].textContent.trim(), tr.children[1].textContent.trim()]));
          return { count: c?.dataset.count ?? null, name: c?.querySelector('[data-testid="adversary-count-speculators"]')?.textContent ?? '',
            tracker: document.querySelector('[data-testid="adversary-tracker"] [data-adversary="speculators"] .adv-row-count')?.textContent ?? null, pools };
        })()`);
        if (card.name !== `Speculators: ${card.count}`) note('text', `${when}: the card reads "${card.name}" with ${card.count} speculators`);
        if (card.tracker !== null && card.tracker !== card.count) note('text', `${when}: the tracker reads ${card.tracker}, the card ${card.count}`);
        const pools = Object.entries(card.pools);
        if (!pools.length) note('text', `${when}: no speculator pools on the card after a burst`);
        for (const [good, t] of pools) if (!/^Speculators: (<0\.1|[\d.,KM]+)$/.test(t) || t === 'Speculators: 0') note('text', `${when}: ${good}'s pool reads "${t}"`);
        await panel('launch_pads');
        const markets = await evaluate(`(() => {
          const t = document.querySelector('[data-panel="launch_pads"] .grid-table');
          const heads = [...(t?.querySelectorAll('thead th') ?? [])].map((th) => th.textContent.trim());
          const col = heads.indexOf('Speculators');
          return col < 0 ? null : Object.fromEntries([...t.querySelectorAll('tbody tr')].map((tr) => [tr.children[0].textContent.trim(), tr.children[col].textContent.trim()]));
        })()`);
        if (markets) for (const [good, t] of pools) if (markets[good] !== undefined && `Speculators: ${markets[good]}` !== t) note('text', `${when}: ${good}'s pool reads "${t}" on the card, "${markets[good]}" in Markets`);
        await capture(`scenario-${when}-markets`);
      } catch (e) {
        note('input', `${when}: speculator probe: ${String(e).slice(0, 160)}`);
      }
    };
    /** The saved debug checkpoints (193; 204, first pass only, ~25 s): each Act 1 one
     * through Set current quest, and each named one through Start from, lands on its
     * index row's quest, run and day, paused, with no popup from an earlier quest and no
     * scene; then a quest with no checkpoint (the chain's last): while its scout plays,
     * a speed and Autoplay On are refused, and Stop ends it, said so. */
    const savedCheckpointProbe = async () => {
      phase('the saved checkpoints');
      const where = () =>
        evaluate(`({ quest: document.querySelector('[data-testid="quest"]')?.dataset.quest ?? null, day: Number(document.getElementById('day')?.dataset.day),
          run: document.getElementById('run')?.textContent ?? '', speed: document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed ?? null,
          popup: document.querySelector('[data-testid="story-modal"]')?.dataset.quest ?? null, scene: !!document.querySelector('[data-testid="scene"]') })`);
      const reloaded = async (go, what) => {
        await evaluate('window.__stale = true');
        await go();
        await waitFor('!window.__stale', `the reload to ${what}`, 15000);
        await waitFor(READY, `the page at ${what}`, 15000);
        await sleep(600);
        await evaluate(FRAMES);
      };
      try {
        await page.cheats();
        const index = await evaluate(`fetch('checkpoints/index.json').then((r) => r.json())`);
        for (const c of index) {
          await page.debugMenu();
          if (c.named) await reloaded(() => click(`.saved-checkpoint[data-checkpoint="${c.id}"]`, `start from ${c.id}`), c.id);
          else {
            const label = await evaluate(`[...document.querySelectorAll('#set-quest option')].find((o) => o.value === ${q(c.quest)})?.textContent ?? ''`);
            if (!/checkpoint/.test(label) || /stale/.test(label)) note('input', `Set current quest's ${c.quest} reads "${label}" (a checkpoint, not stale, expected)`);
            // The driver's checkpoint: the reload, or a failed load's notice thrown.
            await page.checkpoint(c.quest, { ms: 15000 });
            await sleep(100);
            await evaluate(FRAMES);
          }
          const w = await where();
          await capture(`checkpoint-${c.id}`);
          if ((!c.named && w.quest !== c.quest) || w.day !== c.day || !w.run.includes(String(c.run)))
            note('input', `checkpoint ${c.id} loaded at ${w.quest} run "${w.run}" day ${w.day} (its index: ${c.quest}, run ${c.run}, day ${c.day})`);
          if (w.speed !== '0') note('input', `checkpoint ${c.id} loaded unpaused (${w.speed})`);
          if ((w.popup && w.popup !== c.quest) || w.scene) note('text', `checkpoint ${c.id} loaded under ${w.scene ? 'a scene' : `${w.popup}'s popup`}`);
          await page.readStory();
          await page.cheats();
        }
        await page.debugMenu();
        const last = await evaluate(`[...document.querySelectorAll('#set-quest option')].filter((o) => o.value && !/checkpoint/.test(o.textContent)).at(-1)?.value ?? null`);
        if (last) {
          await setValue('#set-quest', last);
          await sleep(300);
          if ((await evaluate(`document.getElementById('pilot-status')?.dataset.running`)) === '1') {
            await evaluate(`document.querySelector('#speeds button[data-speed="10"]').click(); document.getElementById('autoplay-toggle')?.click()`);
            await sleep(300);
            const w = await where();
            const on = await evaluate(`document.getElementById('autoplay')?.dataset.on`);
            if (w.speed !== '0' || on !== '0') note('input', `Set current quest's scout (${last}) let a speed or Autoplay On through (speed ${w.speed}, autoplay ${on})`);
            await click('#pilot-stop', 'stop the scout');
            await waitFor(`document.getElementById('pilot-status')?.dataset.running === '0'`, 'the scout stopped', 10000);
            if (!/stopped/.test(await noticeText())) note('input', `Stop during Set current quest's scout: "${(await noticeText()).slice(0, 120)}"`);
          } else note('input', `Set current quest (${last}): no scout showed running`);
        }
      } catch (e) {
        note('input', `saved checkpoints probe: ${String(e).slice(0, 160)}`);
      }
      try {
        await page.setCheats(false);
      } catch {}
    };
    await autoplayProbe();
    if (seed === seeds[0]) await savedCheckpointProbe();
    await act2Probe();
    if (NEW) await newProbe();
    phase('the debug scenarios');
    // Every debug-menu scenario, every panel it shows, a few days played. The list is in
    // the Debug fold, closed again once Options remounts: open it before reading.
    await panel('options');
    if (!(await exists('#scenario'))) await click('[data-testid="debug"] .fold-head', 'debug fold');
    // story_acts first: the autopilot's Everything below plays on from the last one, and
    // story_acts' chain quests are marked done with no game behind them (no ending in
    // three minutes; 082).
    const scenarios = (await evaluate(`[...document.querySelectorAll('#scenario option')].map((o) => o.value)`)).sort(
      (a, b) => (b === 'story_acts') - (a === 'story_acts'),
    );
    if (!scenarios.length) note('input', 'the debug menu listed no scenarios: none audited');
    for (const sc of scenarios) {
      await panel('options');
      if (!(await exists('#scenario'))) await click('[data-testid="debug"] .fold-head', 'debug fold');
      await setValue('#scenario', sc);
      await click('#start-scenario', `start ${sc}`);
      await sleep(300);
      await knownFrame(`the debug scenario ${sc}'s start`);
      // A day-0 scenario is a new game: Act 1's scene plays first (Skip intro is off under
      // the harness). Read through it, or it holds the clock: no day played, no breakdown,
      // and the autopilot's Everything refused (204).
      await capture(`scenario-${sc}-start`);
      for (let i = 0; i < 10 && (await exists('[data-testid="scene"]')); i++) await click('[data-testid="scene"]', 'scene slide');
      await moments(await look());
      // A scenario's pads start with No cargo: point each at Helium-3 so they load.
      if (await exists('.nav-tile[data-nav="launch_pads"]')) {
        await panel('launch_pads');
        const empty = await evaluate(`[...document.querySelectorAll('.card.pad select')].map((x, i) => (x.value === '' ? i : -1)).filter((i) => i >= 0)`);
        for (const i of empty) await setValue(`.card.pad[data-pad="${i}"] select`, await evaluate(padGood(i)));
      }
      await speed(10);
      await sleep(1500);
      await speed(0);
      // A popup that came meanwhile (late_unlocks' Burnout at day 300) refuses every action
      // until read (112): read it before the probes.
      await moments(await look());
      for (const id of (await look()).nav) {
        await panel(id);
        await capture(`scenario-${sc}-${id}`);
      }
      // Every scenario's breakdowns (at_cap's lost-to-cap rows, rich's spending); the late
      // panels' scenario also switches cargo on its loaded pads and reads unread counts.
      await breakdownProbe(sc);
      if (sc === 'everything') {
        // Its career holds Accelerated Scheduling's flag: the program frame above 10x.
        await frameProbe(200, sc);
        await takeoverProbe(sc);
        await projectProbe(sc);
      }
      if (sc === 'cortex') await cortexProbe(sc);
      if (sc === 'speculator_crowd') await speculatorProbe(sc);
      if (sc === 'late_unlocks') {
        await padProbe(sc);
        await unreadProbe(sc);
        await popupProbe(sc);
      }
    }
    phase("the autopilot's Everything");
    // The later acts (the Saga draft): the debug autopilot's "Everything" plays this game
    // to the ending, then every panel it opened is audited (16 tiles and the calendar in
    // the left column).
    try {
      heapBeforeEnd = heap.length;
      const t0 = Date.now();
      await page.autopilot('end');
      // The autopilot's fleets don't reach half of wave 1's strength (258): 2.4 Earth's Armada is the
      // wall the autopilot plays against until its budget (~8 minutes of falls in the page;
      // 227). Reaching it is the game's end for now: the autopilot is stopped there.
      const WALL = 'qearths_armada';
      const atWall = `document.querySelector('[data-testid="quest"]')?.dataset.quest === ${q(WALL)}`;
      await waitFor(`!window.hhDebug.pilot.running || ${atWall}`, 'the autopilot to the end', 180000);
      const walled = await evaluate(atWall);
      if (walled) {
        await evaluate('window.hhDebug.stop()');
        await waitFor(`!window.hhDebug.pilot.running`, 'the autopilot stopped', 30000);
        await sleep(500);
        while (await exists('[data-testid="arrival-continue"], [data-testid="timeline-summary"], [data-testid="scene"], [data-testid="story-modal"], [data-testid="summary"]')) {
          if (await exists('[data-testid="arrival-continue"]')) {
            await evaluate(`document.querySelector('[data-testid="battle-skip"]')?.click()`);
            await waitFor(`!document.querySelector('[data-testid="arrival-continue"]').disabled`, 'the battle ends', 120000);
            await click('[data-testid="arrival-continue"]', 'the arrival Continue');
          } else if (await exists('[data-testid="timeline-summary"]')) await click('[data-testid="continue-timeline"]', 'the timeline summary Continue');
          else if (await exists('[data-testid="summary"]')) await click('[data-testid="continue"]', 'the run summary Continue');
          else await page.readStory();
          await sleep(300);
        }
      }
      if (Date.now() - t0 > 60000) note('frame', `the autopilot's Everything took ${Math.round((Date.now() - t0) / 1000)} s`);
      // The outcome shows in the Dyson panel once won (no Ending modal since 170: Matt, 165).
      if ((await look()).nav.includes('dyson')) await panel('dyson');
      if (walled) ended = 'wall';
      else if (!(await exists('[data-testid="ending"]'))) note('input', `the autopilot's Everything ended without the ending: ${(await page.pilotText()).slice(0, 120)}`);
      else ended = true;
      await knownFrame("the debug autopilot's ending");
      // The outcome is the Epilogue's story, not Saga.tsx's stand-in (165: Overload's setup, then the stand-in).
      const endText = await evaluate(`document.querySelector('[data-testid="ending"]')?.textContent ?? ''`);
      const epilogue = JSON.parse(readFileSync(resolve(here, '../../content/events.json'), 'utf-8')).find((e) => e.id === 'qepilogue')?.story ?? '';
      if (ended === true && !endText.startsWith(epilogue.split('\n')[0].trim())) note('text', `the Ending reads "${endText.slice(0, 80)}", not the Epilogue's outcome`);
      await capture('ending');
      await sleep(300);
      await moments(await look());
      for (const id of (await look()).nav) {
        await panel(id);
        await capture(`saga-${id}`);
      }
    } catch (e) {
      note('input', `the autopilot to the end: ${String(e).slice(0, 160)}`);
    }
    // A second tab on the same save: the first stands down with a notice.
    if (seed === seeds[0] && width === widths[0]) {
      const t = await send('Target.createTarget', { url });
      // The new tab must load and save before this one hears of it: up to 10 s on a
      // loaded box.
      let told = '';
      for (let i = 0; i < 20 && !/another tab/.test(told); i++) {
        await sleep(500);
        told = await evaluate(`document.getElementById('notice')?.textContent ?? ''`);
      }
      if (!/another tab/.test(told)) note('input', `a second tab on the same game: the first was not told (${told})`);
      // Close it first: a headless background tab never paints, so no screenshot.
      await send('Target.closeTarget', { targetId: t.result?.targetId });
      await sleep(500);
      // It sat behind the other tab meanwhile (headless keeps it "visible"): no frames is no gap.
      await evaluate(`window.__qaFrames && (window.__qaFrames.worst = 0)`);
      await capture('second-tab');
    }
    // Site data blocked (every localStorage touch throws): the game still loads and plays,
    // and says nothing is being kept. First pass only.
    if (seed === seeds[0] && width === widths[0]) {
      const s = await send('Page.addScriptToEvaluateOnNewDocument', {
        source: `Object.defineProperty(window, 'localStorage', { get() { throw new DOMException('blocked', 'SecurityError'); } });`,
      });
      try {
        await evaluate('window.__stale = true');
        await send('Page.navigate', { url });
        await waitFor('!window.__stale', 'the navigation');
        await waitFor(READY, 'the page with storage blocked', 15000);
        await speed(10);
        await sleep(1200);
        await speed(0);
        const said = await evaluate(`document.getElementById('notice')?.textContent ?? ''`);
        if (!/Autosave failed/.test(said)) note('text', `storage blocked: no autosave notice (notice "${said.slice(0, 80)}")`);
        await capture('storage-blocked');
      } catch (e) {
        note('console', `storage blocked: ${String(e).slice(0, 160)}`);
      }
      await send('Page.removeScriptToEvaluateOnNewDocument', { identifier: s.result?.identifier });
      while (b.errors.length) b.errors.shift(); // the blocked page's own warnings are expected
      await load(); // storage back: the steps below write to it
    }
    phase("every building's card");
    // Every building's card (`?all-cards`), in both themes, screen by screen: the pictures
    // all load at 96 px and nothing on a card overflows or sits under its picture.
    const allUrl = url + (url.includes('?') ? '&' : '?') + 'all-cards';
    for (const t of [theme, theme === 'dark' ? 'light' : 'dark']) {
      await evaluate(`localStorage.setItem('hh.theme', ${q(t)})`);
      await evaluate('window.__stale = true');
      await send('Page.navigate', { url: allUrl });
      await waitFor('!window.__stale', 'the navigation');
      await waitFor(READY, 'the page', 30000);
      await speed(0);
      await panel('buildings');
      await waitFor(`[...document.images].every((i) => i.complete)`, 'the card pictures');
      const screens = await evaluate(`Math.ceil(document.querySelector('.col-mid').scrollHeight / document.querySelector('.col-mid').clientHeight)`);
      for (let i = 0; i < screens; i++) {
        await evaluate(`document.querySelector('.col-mid').scrollTop = ${i} * document.querySelector('.col-mid').clientHeight`);
        await sleep(150);
        await capture(`all-cards-${t}-${i + 1}`);
      }
      const missing = artIds.filter((id) => !artSeen.has(id));
      if (missing.length) note('assets', `card pictures never shown loaded (${t}): ${missing.join(', ')}`);
    }
    await evaluate(`localStorage.setItem('hh.theme', ${q(theme)})`);
    }
  } catch (e) {
    note('console', `the pass stopped: ${String(e).slice(0, 300)}`);
    await capture('failure').catch(() => {});
  }
  // The heap's floor late in the pass over its floor early (341): a leak lifts the floor,
  // the collector's sawtooth only the peaks (seed 13 ran 3.6 to 44 MB and back to ~15).
  const before = heap.slice(0, heapBeforeEnd);
  const span = Math.max(1, Math.min(20, Math.floor(before.length / 4)));
  const grown = (Math.min(...before.slice(-span)) - Math.min(...before.slice(0, span))) / 1e6;
  if (grown > HEAP_GROWTH_MB) note('memory', `JS heap grew ${grown.toFixed(1)} MB over the pass`);
  const grownEnded = (Math.max(...heap) - heap[0]) / 1e6;
  if (grownEnded > HEAP_ENDED_MB) note('memory', `JS heap grew ${grownEnded.toFixed(1)} MB with the finished career`);
  // A pass that never reached the ending is its own kind: 071-082 stalled unnoticed.
  if (!ended) note('ending', `the pass never reached the ending (last moment ${shots.at(-1)?.name ?? 'none'})`);
  // A contact sheet per width: its screenshots on one page, captured whole.
  for (const v of [{ dir, tag, shots }, ...views]) {
    const sheet = resolve(v.dir, 'contact.html');
    writeFileSync(
      sheet,
      `<!doctype html><style>body{margin:0;font:12px sans-serif;display:grid;grid-template-columns:repeat(4,1fr);gap:4px;width:2400px}figure{margin:0}img{width:100%;border:1px solid #888}</style>` +
        v.shots.map((s) => `<figure><img src="${s.file}"><figcaption>${s.file} (day ${s.day})</figcaption></figure>`).join(''),
      { encoding: 'utf-8' },
    );
    try {
      await send('Emulation.setDeviceMetricsOverride', { width: 2400, height: 1200, deviceScaleFactor: 1, mobile: false });
      await send('Page.navigate', { url: pathToFileURL(sheet).href });
      await sleep(1500);
      const r = await send('Page.captureScreenshot', { format: 'png', captureBeyondViewport: true });
      writeFileSync(resolve(outDir, `contact-${v.tag}.png`), Buffer.from(r.result.data, 'base64'));
    } catch {}
  }
  b.close();
  const heapMb = heap.map((h) => Math.round(h / 1e5) / 10);
  const art = artIds.filter((id) => artSeen.has(id));
  const also = views.map((v) => ({ width: v.width, theme: v.theme, moments: v.shots.length }));
  report.passes.push({ seed, width, theme, also, ended, moments: shots.length, heapMb, art: art.length, findings, seconds: Math.round((Date.now() - passStarted) / 1000) });
  // Known won't-fix rows print but don't fail the run.
  const counted = findings.filter((f) => !f.known).length;
  failures += counted;
  console.log(`${tag}${also.map((a) => ` (+${a.width} ${a.theme})`).join('')}: ${elapsed()} (captures ${Math.round(captureMs / 1000)} s${views.length ? `, at the other widths ${Math.round(otherMs / 1000)} s` : ''}), ${ended === 'wall' ? 'reached 2.3 Earth\'s Armada (the fleet short of it)' : ended ? 'reached the ending' : 'NEVER REACHED THE ENDING'}, ${shots.length} moments, heap ${heapMb[0]}..${Math.max(...heapMb)} MB, card art ${art.length}/${artIds.length} seen, ${counted} findings${findings.length > counted ? ` (+${findings.length - counted} known)` : ''}`);
  for (const f of findings) console.log(`  ${f.kind.padEnd(8)} m${f.moment} d${f.day} ${f.what}${f.known ? ` [known: ${f.known}]` : ''}`);
}

/** HH_PACE=<seconds>: a first visit left at 1x for that long, untouched but for a story
 * page turned every 10 s, a screenshot every 15 s and the day each time: what a new
 * player sees while reading, at real speed. */
async function pace(seconds) {
  const dir = resolve(outDir, 'pace');
  mkdirSync(dir, { recursive: true });
  const b = await launch(widths[0]);
  await b.send('Page.navigate', { url });
  const t0 = Date.now();
  const days = [];
  // The opening's story modal holds the clock (074): a page turned every 10 s, as a reader
  // would, so the clock gets to run (before 090 it sat at Day 0 throughout).
  let lastTurn = Date.now();
  for (let i = 0; Date.now() - t0 < seconds * 1000; i++) {
    while (Date.now() - t0 < i * 15_000) {
      await sleep(1000);
      if (Date.now() - lastTurn >= 10_000) {
        lastTurn = Date.now();
        await b.evaluate(`document.querySelector('[data-testid="story-next"]')?.click()`).catch(() => {});
      }
    }
    const d = await b.evaluate(`document.getElementById('day')?.textContent ?? ''`).catch(() => '');
    days.push(`${Math.round((Date.now() - t0) / 1000)} s: ${d}`);
    const r = await b.send('Page.captureScreenshot', { format: 'png' });
    writeFileSync(resolve(dir, `${String(i).padStart(2, '0')}.png`), Buffer.from(r.result.data, 'base64'));
  }
  const errs = b.errors.splice(0);
  b.close();
  console.log(`pace: ${days.join(', ')}${errs.length ? `; errors: ${errs.join(' | ')}` : ''}`);
  failures += errs.length;
  report.pace = { days, errors: errs };
}

/** HH_LONG=<minutes>: one career played that long at 10x (Sell Cloud Compute in Program
 * 1, every summary continued, a reload every 2 minutes, the theme flipped every 3): each
 * minute the JS heap, the DOM size, the save's size and the worst frame gap; a finding
 * on heap or DOM growth past the first minute's, a frame gap, a save over 2 MB or an error. */
async function longRun(minutes) {
  const dir = resolve(outDir, 'long');
  mkdirSync(dir, { recursive: true });
  const b = await launch(widths[0]);
  const { evaluate, send } = b;
  const findings = [];
  const rows = [];
  const until = async (expr, ms = 30000) => {
    for (const end = Date.now() + ms; Date.now() < end; await sleep(100)) if (await evaluate(expr)) return true;
    return false;
  };
  const js = (s) => evaluate(`(() => { ${s} })()`);
  const open = async () => {
    await evaluate('window.__stale = true');
    await send('Page.navigate', { url });
    await until('!window.__stale');
    await until(READY);
    await evaluate(FRAMES);
  };
  await open();
  await js(`for (let i = 0; i < 40; i++) document.querySelector('[data-testid="story-next"]')?.click()`);
  if (AUTOPLAY) {
    // Cheats on (the toolbar's gate), the player picked; the loop below keeps it On.
    await js(`document.querySelector('.nav-tile[data-nav="options"]').click()`);
    await sleep(200);
    await js(`document.querySelector('[data-testid="debug"] .fold-head')?.click()`);
    await sleep(200);
    await js(`const c = document.getElementById('cheats-toggle'); if (c && !c.checked) c.click();`);
    await sleep(200);
    await js(`const s = document.getElementById('autoplay-player'); if (s) { s.value = ${q(AUTOPLAY)}; s.dispatchEvent(new Event('change', { bubbles: true })); }`);
  } else {
    await js(`document.querySelector('.nav-tile[data-nav="commands"]').click()`);
    await sleep(200);
    await js(`document.querySelector('[data-testid="add-cloud_compute"]')?.click()`);
  }
  await js(`document.querySelector('#speeds button[data-speed="${FAST}"]').click()`);
  const t0 = Date.now();
  let lastReload = t0;
  let lastTheme = t0;
  let minute = 0;
  while (Date.now() - t0 < minutes * 60_000) {
    await sleep(2000);
    // Story texts, summaries and an empty program after a new run: as a player would.
    await js(`for (let i = 0; i < 40; i++) document.querySelector('[data-testid="story-next"]')?.click();
      document.querySelector('[data-testid="continue"]')?.click();
      if (${!AUTOPLAY}) {
        if (!document.querySelector('.lines li') && document.querySelector('[data-panel="commands"]')) document.querySelector('[data-testid="add-cloud_compute"]')?.click();
        if (!document.querySelector('[data-panel="commands"]')) document.querySelector('.nav-tile[data-nav="commands"]')?.click();
      } else if (document.getElementById('autoplay')?.dataset.on === '0') document.getElementById('autoplay-toggle')?.click();
      if (document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed !== '${FAST}') document.querySelector('#speeds button[data-speed="${FAST}"]').click();`);
    if (Date.now() - lastTheme > 180_000) {
      lastTheme = Date.now();
      await js(`localStorage.setItem('hh.theme', document.documentElement.dataset.theme === 'dark' ? 'light' : 'dark'); document.documentElement.dataset.theme = localStorage.getItem('hh.theme')`);
      // The autoplayer Off (a checkpoint saved) and the loop's next pass On again.
      if (AUTOPLAY) await js(`document.getElementById('autoplay-toggle')?.click()`);
    }
    if (Date.now() - lastReload > 120_000) {
      lastReload = Date.now();
      await open();
    }
    if (Date.now() - t0 < (minute + 1) * 60_000) continue;
    minute++;
    await send('HeapProfiler.collectGarbage').catch(() => {});
    const heap = (await send('Runtime.getHeapUsage')).result?.usedSize ?? 0;
    const row = await evaluate(`(() => { const g = window.__qaFrames; const w = g ? g.worst : 0; if (g) g.worst = 0;
      return { day: document.getElementById('day').textContent, run: document.getElementById('run').textContent,
        nodes: document.getElementsByTagName('*').length, saveKb: Math.round((localStorage.getItem('hh.save') ?? '').length / 1024),
        checkpointsKb: Math.round((localStorage.getItem('hh.checkpoints') ?? '').length / 1024), autoplay: document.getElementById('autoplay')?.dataset.on ?? '-',
        notice: (document.getElementById('notice')?.textContent ?? '').slice(0, 80), worstFrame: Math.round(w) }; })()`);
    rows.push({ minute, heapMb: Math.round(heap / 1e5) / 10, ...row });
    const r = await send('Page.captureScreenshot', { format: 'png' });
    writeFileSync(resolve(dir, `${String(minute).padStart(2, '0')}.png`), Buffer.from(r.result.data, 'base64'));
    console.log(`long: ${JSON.stringify(rows.at(-1))}`);
  }
  const errs = b.errors.splice(0);
  b.close();
  const first = rows[0];
  const last = rows.at(-1);
  if (first && last) {
    if (last.heapMb - first.heapMb > HEAP_GROWTH_MB / 2) findings.push(`heap grew ${first.heapMb} -> ${last.heapMb} MB`);
    if (last.nodes > first.nodes * 2 + 200) findings.push(`DOM grew ${first.nodes} -> ${last.nodes} elements`);
    if (last.saveKb > 2048) findings.push(`the save is ${last.saveKb} KB`);
    // localStorage holds about 5 MB (UTF-16: ~2.5 M characters on some browsers).
    for (const r of rows) if (r.saveKb + r.checkpointsKb > 4096) findings.push(`minute ${r.minute}: the save and checkpoints hold ${r.saveKb + r.checkpointsKb} KB`);
    for (const r of rows) if (/could not|failed/i.test(r.notice)) findings.push(`minute ${r.minute}: notice "${r.notice}"`);
    if (AUTOPLAY && rows.every((r) => r.day === first.day && r.run === first.run)) findings.push('the autoplayer never moved the day');
    for (const r of rows) if (r.worstFrame > FRAME_MS) findings.push(`minute ${r.minute}: a ${r.worstFrame} ms frame gap`);
  }
  for (const e of errs) findings.push(`console: ${e}`);
  report.long = { rows, findings };
  failures += findings.length;
  for (const f of findings) console.log(`  long: ${f}`);
}

if (process.env.HH_PACE) await pace(Number(process.env.HH_PACE));
else if (process.env.HH_LONG) await longRun(Number(process.env.HH_LONG));
else {
  // One career per seed (126), each moment audited and shot at every width in the seed's
  // theme. The played width j and the theme cycle so that, with the defaults, the probes
  // meet every width and every width meets each theme: 11 at 1280 light, 12 at 1920 light,
  // 13 at 1920 dark (a pass's late screens again in the other theme, as before).
  for (const [i, seed] of seeds.entries()) {
    const j = (i + Math.floor(i / widths.length)) % widths.length;
    await pass(seed, widths[j], themes[(i + j) % themes.length], widths.filter((_, k) => k !== j));
  }
}
writeFileSync(resolve(outDir, 'report.json'), JSON.stringify(report, null, 1), { encoding: 'utf-8' });
const short = report.passes.filter((p) => !p.ended).length;
if (short) console.log(`qa: ${short} of ${report.passes.length} passes NEVER REACHED THE ENDING`);
console.log(`qa: ${failures} findings over ${report.passes.length} passes; ${outDir}`);
process.exit(failures ? 1 : 0);
