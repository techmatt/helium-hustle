// The DevTools-protocol harness shared by e2e.mjs, qa.mjs and
// the items' own scripts under experiments/results/: headless Edge or Chrome, no packages.
//   pageUrl(script)  HH_URL, required (a `vite preview` of a static build; exits if unset)
//   launch(opts)     a browser with one page: { send, evaluate, errors, close }; `opts.profileRoot`
//                    (a scratch folder under out/) is required; `opts.splash`: the page opens as a player's does,
//                    on the splash screen (632; by default it goes straight into the game, a new one at first)
//   capture(b, file) a screenshot of the page to a file
//   driver(b, opts)  page helpers on it (no `evaluate` or `send`: those are `launch()`'s; `load`
//                    opens `opts.url` as given, so pass `pageUrl()`'s for `?dev`): waitFor, load, click, panel (a panel or a takeover:
//                    TAKEOVER_TILES), debugMenu, cheats, setCheats, grant, ownKept (the program language and fast speeds, free)...,
//                    startScenario, readScene, noticeText, padNumbers (a launch's fuel, a Load, a pad's capacity), view (the engine's view), closeTakeover, the Programs view's openText, programTab, writeProgram and
//                    saveProgram, a real click, pointer and keys: clickAt, hover (a hover card), press and type, typeInto (a field), clickTalent (the Cortex),
//                    and the Act 2 routes: clearModals, checkpoint (a quest id:
//                    `qpower_boot_sequence`), namedCheckpoint (the id of an index.json row with `named: true`:
//                    `act2_start`, `mid_act2`, `act3_start`), toAct2, toAct2Plain (Cheats off), toFirstContact, toArrival,
//                    retire (to the run summary), endRun (either act, to the next run)
//                    and the saved game's state changed: editSave (a function's source), setIdeology (ranks), own (buildings),
//                    or a whole state of your own opened: serveState (one built with engine.mjs)
//                    (a checkpoint the engine can't read any more, as after a config param is removed (524), loads
//                    only once `hh-sim checkpoints make` has run and `npm run build` has copied them into `dist/`)
//                    (526: a later Act 2 quest: namedCheckpoint('act2_start'), then editSave adding the quests
//                    before it, content.mjs's mainBefore, to career.completed_quests; the Space tile also needs career.flags' scouts_seen)
//   shortCommand     the buy for a building's short resource (both first-shipment loops)
//   HH_BROWSER       a browser off the usual paths
// A check, in the usual order (more: CHECK-SCRIPTS.md; experiments/results/549_programs_stay_across_runs/check.mjs is a short one):
//   const b = await launch({ width: 1600, height: 950, emulate: true, profileRoot });
//   const d = driver(b, { url: pageUrl('check') });
//   await d.load();
//   await d.namedCheckpoint('mid_act2');   // or checkpoint(quest), startScenario(id)
//   await d.autoStory(); await d.clearModals(); await d.speed(0);
//   await d.openText(); await d.writeProgram(...); await d.jump(days); await d.endRun();
//   read b.evaluate('window.hhDebug.view()'), print b.errors, b.close()
// A program's rows are drawn twice, the game screen's right column behind the Programs view: select
// the view's own inside `.block-lines`. For a check of the Programs view (461): a line's shortfall shows only on the day it ran, so
// jump a day at a time until `programs[i].outcomes[k]` is 'failed'; `load ... into this` is
// skipped while the tab has unsaved edits, so save it to the Library first (saveProgram). A new run
// keeps its tabs, less what the startup program loads over (549): over several runs, save it and mark it
// (`loadout-menu-N`, then `loadout-startup-N`).
import { spawn, spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { content } from './content.mjs';

/** The research kept for good (the program language, the fast speeds): content's rows that set a career flag. */
const KEPT = content('research.json')
  .filter((r) => r.effect?.type === 'career_flag')
  .map((r) => r.id);
/** Each building's id, and the processors one working copy grants. */
const PROCESSORS = Object.fromEntries(
  content('buildings.json').map((x) => [x.id, x.effects.filter((e) => e.type === 'grant' && e.resource === 'processors').reduce((n, e) => n + Number(e.amount), 0)]),
);

export const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
/** A value quoted for an evaluated expression. */
export const q = (s) => JSON.stringify(s);
/** "Loading…" until the engine has rendered once. */
// The status bar's year: "Year N" in Act 1, the calendar's "2134" from Act 2 (234; 445: no day).
export const READY = `/^(Year \\d|\\d{4}$)/.test(document.getElementById('day')?.textContent ?? '') && !!document.querySelector('.nav-tile')`;
/** `windowsVirtualKeyCode` of the named keys `driver`'s press sends. */
const KEY_CODES = { Tab: 9, Escape: 27, Enter: 13, Backspace: 8, Delete: 46, End: 35, Home: 36, ArrowLeft: 37, ArrowUp: 38, ArrowRight: 39, ArrowDown: 40 };
/** Nav tiles that open a takeover (`[data-takeover]`), not a `data-panel`: Programs (071),
 * Earth Tech (224), Chorus Tech (664), Space (225), the Timeline (243) and the Cortex (290). driver's
 * panel(id) opens either kind. The Variables and Library panels live only in the
 * Programs takeover: panel('programs') first. */
export const TAKEOVER_TILES = ['programs', 'timeline', 'earth_lab', 'chorus', 'space', 'cortex'];

/** The page under test: HH_URL, with no default (the dev server's watcher reloads the
 * page on any crates/ edit, so checks run against `vite preview`), opened with the developer
 * switch `?dev` (372, src/dev.ts) so the Menu's Developer section (Settings tab) is there for the checks. */
export function pageUrl(script, run = `npm run ${script}`) {
  const url = process.env.HH_URL;
  if (url) {
    const u = new URL(url);
    u.searchParams.set('dev', '');
    return u.href;
  }
  console.error(`error: ${script}: set HH_URL to a served static build, e.g.
  npm run build && npx vite preview --port 55267 --strictPort
  HH_URL=http://localhost:55267/ ${run}`);
  process.exit(2);
}

const BROWSERS = [
  process.env.HH_BROWSER,
  'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe',
  'C:/Program Files/Google/Chrome/Application/chrome.exe',
  '/usr/bin/google-chrome',
  '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
].filter(Boolean);

/**
 * A headless browser with one page, driven over CDP.
 *   width, height  the window (and, with `emulate`, the page's metrics override)
 *   profileRoot    a fresh profile goes in <profileRoot>/<port> (wiped first): Windows can
 *                  hold a just-closed one a while. Made absolute: given a relative one,
 *                  Edge hands the URL to a running Edge and exits.
 *   portBase       debugging port: portBase + 0..499
 *   args           extra browser flags
 *   log            also collect Log.entryAdded errors (failed loads and the like)
 *   afterRetirement  Settings' "Speed after retirement" where the page has none stored
 *                  ('1' by default; null: the page's own default, Pause)
 *   splash         a visit opens on the splash screen, as a player's does (632). Without it the page
 *                  goes straight into the active slot's game, or into a new one with none
 *                  (`window.hhStraight`, store.ts `scripted`)
 * Every call has a 30 s deadline: a hung page fails the caller instead of hanging it.
 * `errors` collects uncaught page errors and console.error calls.
 */
export async function launch({ width, height, emulate = false, profileRoot, portBase = 9300, args = [], log = false, afterRetirement = '1', splash = false }) {
  const exe = BROWSERS.find((b) => existsSync(b));
  if (!exe) throw new Error('no browser found: set HH_BROWSER');
  const port = portBase + Math.floor(Math.random() * 500);
  const profile = resolve(profileRoot, String(port));
  try {
    rmSync(profile, { recursive: true, force: true });
  } catch {}
  mkdirSync(profile, { recursive: true });
  const proc = spawn(exe, [
    '--headless=new', `--remote-debugging-port=${port}`, `--user-data-dir=${profile}`,
    // --enable-automation sets navigator.webdriver: the page files its play logs as a bot's.
    '--enable-automation', `--window-size=${width},${height}`, '--no-first-run', '--no-default-browser-check',
    ...args, 'about:blank',
  ], { stdio: 'ignore' });
  // The browser's child processes outlive a plain kill on Windows (and hold the profile).
  const kill = () => {
    if (process.platform === 'win32') spawnSync('taskkill', ['/T', '/F', '/PID', String(proc.pid)], { stdio: 'ignore' });
    else proc.kill();
  };
  let page;
  for (let i = 0; i < 150 && !page; i++) {
    await sleep(200);
    const targets = await fetch(`http://127.0.0.1:${port}/json/list`).then((r) => r.json()).catch(() => []);
    page = targets.find((t) => t.type === 'page');
  }
  if (!page) {
    kill();
    throw new Error(`${exe} exposed no page on port ${port} within 30 s`);
  }
  const ws = new WebSocket(page.webSocketDebuggerUrl);
  await new Promise((r) => ws.addEventListener('open', r, { once: true }));
  let nextId = 1;
  const pending = new Map();
  const errors = [];
  ws.addEventListener('message', (ev) => {
    const msg = JSON.parse(ev.data);
    if (msg.id && pending.has(msg.id)) {
      pending.get(msg.id)(msg);
      pending.delete(msg.id);
    } else if (msg.method === 'Runtime.exceptionThrown') {
      errors.push(msg.params.exceptionDetails?.exception?.description ?? msg.params.exceptionDetails?.text);
    } else if (msg.method === 'Runtime.consoleAPICalled' && msg.params.type === 'error') {
      errors.push(msg.params.args.map((a) => a.value ?? a.description).join(' '));
    } else if (msg.method === 'Log.entryAdded' && msg.params.entry.level === 'error') {
      errors.push(`${msg.params.entry.source}: ${msg.params.entry.text} ${msg.params.entry.url ?? ''}`);
    }
  });
  const send = (method, params = {}) =>
    new Promise((r, reject) => {
      const id = nextId++;
      const timer = setTimeout(() => {
        pending.delete(id);
        reject(new Error(`${method}: no answer in 30 s`));
      }, 30_000);
      pending.set(id, (msg) => {
        clearTimeout(timer);
        r(msg);
      });
      ws.send(JSON.stringify({ id, method, params }));
    });
  const evaluate = async (expr) => {
    const r = await send('Runtime.evaluate', { expression: expr, awaitPromise: true, returnByValue: true });
    if (r.result?.exceptionDetails) throw new Error(`${expr.slice(0, 200)}: ${JSON.stringify(r.result.exceptionDetails).slice(0, 400)}`);
    return r.result?.result?.value;
  };
  const close = () => {
    ws.close();
    kill();
  };
  try {
    await send('Page.enable');
    // 435: Settings' "Speed after retirement" (the page's default: Pause) is 1x under every
    // browser lane unless a script sets it: their runs play on after a summary's Continue,
    // as they did before the setting. `afterRetirement: null` leaves the page's default.
    if (afterRetirement !== null) {
      await send('Page.addScriptToEvaluateOnNewDocument', {
        source: `try { if (localStorage.getItem('hh-speed-after-retirement') === null) localStorage.setItem('hh-speed-after-retirement', ${JSON.stringify(String(afterRetirement))}); } catch {}`,
      });
    }
    if (!splash) await send('Page.addScriptToEvaluateOnNewDocument', { source: 'window.hhStraight = true;' });
    await send('Runtime.enable');
    if (log) await send('Log.enable');
    if (emulate) await send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false });
  } catch (e) {
    close();
    throw e;
  }
  return { send, evaluate, errors, close };
}

/** The buy command a first-shipment loop runs for a building it can't afford yet: its
 * `short` resources (a card's `data-short`) and the credits in hand pick Buy Titanium,
 * then Buy Regolith, then Buy Ice; null when none applies. Pure: e2e's and qa's loops share it. */
export function shortCommand(short, credits) {
  if (short.includes('titanium') && credits >= 25) return 'buy_titanium';
  if (short.includes('regolith') && credits >= 12) return 'buy_regolith';
  if (short.includes('ice') && credits >= 12) return 'buy_ice';
  return null;
}

/** Saves a viewport PNG (or `clip`'s box) to `file`. */
export async function capture(b, file, params = {}) {
  const r = await b.send('Page.captureScreenshot', { format: 'png', ...params });
  writeFileSync(file, Buffer.from(r.result.data, 'base64'));
}

/**
 * The page helpers every script shares, on a launched browser `b`.
 *   url     what load() opens by default
 *   poll    waitFor's interval in ms
 *   settle  load()'s pause after the first render (a dev server just after an edit may
 *           reload the page once more), before checking it is still ready
 *   readyMs load()'s wait for the first render
 *   click   a replacement click(sel, what) (qa times each one); speed, panel and the
 *           debug helpers go through it
 */
export function driver(b, { url, poll = 100, settle = 500, readyMs = 10000, click: clickWith } = {}) {
  const { evaluate, send } = b;
  const waitFor = async (expr, what, ms = 10000) => {
    for (const end = Date.now() + ms; Date.now() < end; await sleep(poll)) if (await evaluate(expr)) return;
    throw new Error(`timed out waiting for ${what}`);
  };
  const exists = (sel) => evaluate(`!!document.querySelector(${q(sel)})`);
  const plainClick = async (sel) => {
    const ok = await evaluate(`(() => { const b = document.querySelector(${q(sel)}); if (!b) return false; b.click(); return true; })()`);
    if (!ok) throw new Error(`nothing to click at ${sel}`);
  };
  const click = clickWith ?? plainClick;
  // Sets a field and fires `input` (a select: `change`). A NumberField commits on `change`, so it never
  // takes this value: dispatch a `change` on it after.
  const setValue = (sel, value) =>
    evaluate(`(() => {
      const el = document.querySelector(${q(sel)});
      el.value = ${q(value)};
      el.dispatchEvent(new Event(el.tagName === 'SELECT' ? 'change' : 'input', { bubbles: true }));
    })()`);
  const load = async (u = url) => {
    // Mark the old document, so the wait below can't pass on it before the new one commits.
    await evaluate('window.__stale = true');
    await send('Page.navigate', { url: u });
    await waitFor('!window.__stale', 'the navigation');
    await waitFor(READY, 'the page', readyMs).catch(async (e) => {
      // The browser's own error page: no server there (or not up yet).
      if (await evaluate(`location.protocol === 'chrome-error:'`)) throw new Error(`nothing answers at ${u}: is the preview server up?`);
      throw e;
    });
    await sleep(settle);
    await waitFor(READY, 'the page (settled)', readyMs);
  };
  /** Changes the game in play and reloads the page to it, paused. `edit`: a function's source,
   * given the parsed state (`(g) => { g.run.research.push('...') }`; research is a sorted list).
   * The changed game no longer replays from its seed. Throws if the page came back to another
   * game: it starts a new one, without a word, from a save it can't read (a field missing or unknown). */
  const editSave = async (edit) => {
    await speed(0);
    await sleep(1500); // The save is written at most once a second.
    // The storage event makes the page stand down as for another tab, so leaving it can't save over this.
    const tick = await evaluate(`(() => {
      const save = JSON.parse(localStorage.getItem('hh.save'));
      const g = JSON.parse(save.state);
      (${edit})(g);
      save.state = JSON.stringify(g);
      localStorage.setItem('hh.save', JSON.stringify(save));
      window.dispatchEvent(new StorageEvent('storage', { key: 'hh.save' }));
      return g.tick;
    })()`);
    await load();
    const now = await view('v.tick');
    if (now !== tick) throw new Error(`the edited save didn't load: tick ${now}, not ${tick}`);
    await clearModals();
    await speed(0);
  };
  /** Sets ideology scores (`{ humanist: 510 }`; which score gives which rank: docs/tables/ideology.md). */
  const setIdeology = (scores) =>
    editSave(`(g) => { for (const [axis, x] of Object.entries(${q(scores)})) g.run.ideology[axis] = x.toFixed(6); }`);
  /** Owns exactly these counts (`{ solar_panel: 60, battery: 10 }`), all active and taking no land; other
   * buildings stay as they are. Processors follow the data centers, and each new Launch Pad has its pad
   * (No cargo, empty). Stocks are the caller's: `grant` after, once the storage is there. */
  const own = async (counts) => {
    // The engine loads an unknown id without a word.
    for (const id of Object.keys(counts)) if (!(id in PROCESSORS)) throw new Error(`own: no building ${id}`);
    await editSave(`(g) => {
      const grants = ${q(PROCESSORS)};
      for (const [id, n] of Object.entries(${q(counts)})) {
        const had = g.run.buildings[id];
        const working = had ? had.active - had.unpaid : 0;
        g.run.buildings[id] = { owned: n, active: n, bonus: 0, free: n, unpaid: 0 };
        g.run.resources.processors = (Number(g.run.resources.processors) + grants[id] * (n - working)).toFixed(6);
        if (id === 'launch_pad') g.run.pads = Array.from({ length: n }, (_, i) => g.run.pads[i] ?? { good: null, paused: false, cargo: '0.000000', cooldown: 0 });
      }
    }`);
  };
  /** The Buildings panel's cards as the player reads them: owned, short of what, buyable. */
  const buildings = () =>
    evaluate(`(() => {
      const out = {};
      for (const c of document.querySelectorAll('.card.building')) {
        out[c.dataset.id] = { owned: Number(c.dataset.owned), short: (c.dataset.short ?? '').split(' ').filter(Boolean), buyable: c.classList.contains('can-buy') };
      }
      return out;
    })()`);
  /** The run's number. */
  const run = () => number('run');
  const number = async (id) => Number((await evaluate(`document.getElementById('${id}').textContent`)).replace(/\D/g, ''));
  /** Opens a nav tile's screen: its panel, or its takeover (TAKEOVER_TILES; left as it is
   * when already open). */
  const panel = async (id) => {
    if (TAKEOVER_TILES.includes(id)) {
      if (!(await exists(`[data-takeover="${id}"]`))) await click(`.nav-tile[data-nav="${id}"]`, `open ${id}`);
      await waitFor(`!!document.querySelector('[data-takeover="${id}"]')`, `the ${id} view`, 3000);
      return;
    }
    await click(`.nav-tile[data-nav="${id}"]`, `panel ${id}`);
    await waitFor(`!!document.querySelector('[data-panel="${id}"]')`, `the ${id} panel`, 3000);
    // The Menu (396) opens on the tab last open: the checks' controls (theme, Cheats, the
    // Developer section) are its Settings tab's; `menuTab('saves')` for the Saves tab.
    if (id === 'menu') await menuTab('settings');
  };
  /** The Menu's tab `tab` (saves, settings, about), the Menu open. */
  const menuTab = async (tab) => {
    if (!(await exists('[data-panel="menu"]'))) await click('.nav-tile[data-nav="menu"]', 'panel menu');
    if (!(await exists(`[data-panel="menu"][data-menu-tab="${tab}"]`))) await click(`[data-testid="menu-tab-${tab}"]`, `menu tab ${tab}`);
    await waitFor(`!!document.querySelector('[data-panel="menu"][data-menu-tab="${tab}"]')`, `the Menu's ${tab} tab`, 3000);
  };
  /** Opens the debug section of the Menu's Settings tab (it starts folded). */
  const debugMenu = async () => {
    await panel('menu');
    if (!(await exists('#scenario'))) await click('[data-testid="debug"] .fold-head', 'debug fold');
  };
  /** The debug menu with its cheats section open. */
  const cheats = async () => {
    await debugMenu();
    if (!(await exists('[data-testid="cheats"]'))) await click('#cheats-toggle', 'cheats');
  };
  /** Cheats on or off (the debug menu's toggle). On by default since 289; they own nothing by
   * themselves (563: see `ownKept`). To load with them off, set localStorage `hh.cheats` to '0'
   * through `Page.addScriptToEvaluateOnNewDocument` before the first load. */
  const setCheats = async (on) => {
    await debugMenu();
    if ((await evaluate(`!!document.getElementById('cheats-toggle')?.checked`)) !== on) await click('#cheats-toggle', `cheats ${on ? 'on' : 'off'}`);
  };
  /** A cheat action through the page's debug hook (src/debugHook.ts: the Cheats menu has
   * no controls for grant, set boredom, complete all research or jump ahead since 213),
   * then a moment for the page to redraw. */
  const cheat = async (c) => {
    const ok = await evaluate(`window.hhDebug.cheat(${q(c)})`);
    await sleep(settle / 5);
    return ok;
  };
  /** Grants `amount` of `res`. */
  const grant = (res, amount) => cheat({ kind: 'grant', resource: res, amount: String(amount) });
  /** Owns the program language and both fast speeds for good, free, as the saved Act 2 starts
   * do (563): for a check of program lines or of 50x and 200x in any other game. */
  const ownKept = async () => {
    for (const research of KEPT)
      if (!(await cheat({ kind: 'kept_research', research }))) throw new Error(`the kept_research cheat refused ${research}`);
  };
  /** Sets boredom to `amount`. */
  const setBoredom = (amount) => cheat({ kind: 'set_boredom', amount: String(amount) });
  /** Completes all research. */
  const completeResearch = () => cheat({ kind: 'complete_research' });
  /** Jumps ahead `days` days. For an exact calendar day, set it instead: editSave `g.saga.timeline.day` (609). */
  const jump = async (days) => {
    await evaluate(`window.hhDebug.jump(${Number(days)})`);
    await sleep(settle / 5);
  };
  /** Starts the autopilot toward `target` (`milestone`, `quest`, `end`);
   * `window.hhDebug.pilot.running` reads whether it (or Set current quest) still plays. */
  const autopilot = (target) => evaluate(`window.hhDebug.autopilot(${q(target)})`);
  const pilotText = () => evaluate(`window.hhDebug.pilot.text ?? ''`);
  /** A per-target command (Buy, Promote, Fund, Overclock) shares its verb's card: pick it
   * in the card's target dropdown so its Add button shows. */
  const pickCommand = (cmd) =>
    evaluate(`(() => {
      const o = document.querySelector('.panel[data-panel="commands"] select option[value="${cmd}"]');
      if (o && o.parentElement.value !== '${cmd}') {
        o.parentElement.value = '${cmd}';
        o.parentElement.dispatchEvent(new Event('change', { bubbles: true }));
      }
    })()`);
  /** Program 1 runs just `cmd`: Reset, then add it from the Commands panel. `lines` is the
   * program's commands now (nothing to do when it is just `cmd`). With `skipDisabled`, a
   * disabled Add button is left alone instead of failing the click. */
  const runOnly = async (cmd, lines, { skipDisabled = false } = {}) => {
    if (lines.length === 1 && lines[0] === cmd) return;
    await click('.prog-tabs button[data-program="0"]', 'program 1 tab');
    if (lines.length) await click('.prog-procs button[data-tip="Clear this program"]', 'clear program');
    await panel('commands');
    await pickCommand(cmd);
    if (skipDisabled && !(await exists(`[data-testid="add-${cmd}"]:not([disabled])`))) return;
    await click(`[data-testid="add-${cmd}"]`, `add ${cmd}`);
  };
  /** Reads the main-story modal through, page by page (it pauses the game; actions and
   * speeds are refused while it is open). Returns the pages read: quest, kind, text, task,
   * whether the clock was paused on it. `onPage(page)` runs on each before its button. An
   * act scene's slides (`[data-testid="scene"]`) are clicked through, not returned. */
  const readStory = async (onPage = async () => {}) => {
    const pages = [];
    for (let i = 0; i < 60 && (await exists('[data-testid="story-modal"], [data-testid="scene"]')); i++) {
      if (await exists('[data-testid="scene"]')) {
        await click('[data-testid="scene"]', 'scene slide');
        continue;
      }
      pages.push(
        await evaluate(`(() => {
          const m = document.querySelector('[data-testid="story-modal"]');
          return { quest: m.dataset.quest, kind: m.dataset.kind, text: m.querySelector('.story-text')?.textContent ?? '',
            task: m.querySelector('.story-task')?.textContent ?? null, button: m.querySelector('[data-testid="story-next"]').textContent,
            paused: document.querySelector('#speeds button[data-speed="0"]')?.getAttribute('aria-pressed') === 'true' };
        })()`),
      );
      await onPage(pages.at(-1));
      await click('[data-testid="story-next"]', 'story next');
    }
    return pages;
  };
  /** Sets a speed by its button. A popup that opens as the click lands refuses it, and
   * reading it (autoStory) resumes the speed from before it: so the click is repeated,
   * for up to a second, until that speed shows pressed (a summary or a modal left open
   * keeps refusing it, and the call returns anyway). */
  const speed = async (s) => {
    const sel = `#speeds button[data-speed="${s}"]`;
    await click(sel, `speed ${s}`);
    for (let i = 0; i < 10; i++) {
      if (await evaluate(`document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed === ${q(String(s))}`)) return;
      await sleep(100);
      if (!(await exists('[data-testid="story-modal"], [data-testid="scene"], [data-testid="summary"]'))) await click(sel, `speed ${s}`);
    }
  };
  /** Clicks through every story modal as it opens, from now until the page is left (a
   * section that isn't about the story; load() turns it off). */
  const autoStory = () =>
    evaluate(`(() => {
      if (window.__autoStory) return;
      const go = () => { for (let i = 0; i < 60; i++) { const b = document.querySelector('[data-testid="story-next"], [data-testid="scene"]'); if (!b) break; b.click(); } };
      window.__autoStory = new MutationObserver(go);
      window.__autoStory.observe(document.body, { childList: true, subtree: true });
      go();
    })()`);
  const text = (sel) => evaluate(`document.querySelector(${q(sel)})?.textContent ?? null`);
  /** `expr` over the engine's view `v`, as the page holds it: view('v.saga.timeline.day'). */
  const view = (expr) => evaluate(`(() => { const v = window.hhDebug.view(); return ${expr}; })()`);
  /** Act 2's calendar year (-1 before the calendar shows). */
  const year = () => evaluate(`Number(document.querySelector('[data-testid="calendar-year"]')?.textContent ?? -1)`);
  /** A jump with boredom held at 0 first (no forced retirement on the way). */
  const heldJump = async (days) => {
    await setBoredom(0);
    await jump(days);
  };
  /** Clicks away, as a player would, what stands over the game: the arrival's battle (Skip,
   * then its Continue once the result shows; 398: Continue works from the start, but a
   * capture wants the ending), the timeline summary, scene slides, story pages, the run
   * summary; until `until()` holds or none is left. `on(kind, detail)` runs before each click
   * (a script's captures): kind `arrival` (as it shows), `arrival-ended` ({ ms } from Skip to
   * the result),
   * `timeline-summary`, `scene` ({ text }), `story` ({ quest }), `summary`. */
  const clearModals = async ({ until = async () => false, on = async () => {}, max = 80, pause = 250, arrivalMs = 90000 } = {}) => {
    for (let i = 0; i < max; i++) {
      if (await until()) return;
      if (await exists('[data-testid="arrival-continue"]')) {
        await on('arrival', {});
        // A wave plays at 1x until the bar says otherwise (612): its Skip goes to the ending.
        if (await exists('[data-testid="battle-skip"]')) await click('[data-testid="battle-skip"]', 'the battle Skip');
        const t0 = Date.now();
        await waitFor(`!!document.querySelector('[data-testid="battle-ending"]') || !document.querySelector('[data-testid="battle-canvas"]')`, 'the arrival battle ends', arrivalMs);
        await on('arrival-ended', { ms: Date.now() - t0 });
        await click('[data-testid="arrival-continue"]', 'the arrival Continue');
      } else if (await exists('[data-testid="timeline-summary"]')) {
        await on('timeline-summary', {});
        await click('[data-testid="continue-timeline"]', 'the timeline summary Continue');
      } else if (await exists('[data-testid="scene"]')) {
        await on('scene', { text: (await text('[data-testid="scene"]')) ?? '' });
        await click('[data-testid="scene"]', 'scene slide');
      } else if (await exists('[data-testid="story-modal"]')) {
        await on('story', { quest: await evaluate(`document.querySelector('[data-testid="story-modal"]').dataset.quest`) });
        await click('[data-testid="story-next"]', 'story next');
      } else if (await exists('[data-testid="summary"]')) {
        await on('summary', {});
        await click('[data-testid="continue"]', 'the run summary Continue');
      } else break;
      await sleep(pause);
    }
  };
  /** The arrival's battle on screen (`[data-testid="arrival-battle"]`). */
  const atArrival = () => exists('[data-testid="arrival-battle"]');
  /** From Act 2 with cheats on (after toAct2 or a named checkpoint), to the arrival battle
   * open, unclicked: `warships` ships granted first (0: none, the fall plays at once), the
   * to-arrival cheat, then up to `days` jumps (`jump`, default `heldJump`) with what stands
   * over the game cleared between (`on` as for `clearModals`), and from the fourth a second
   * at 1x (the jump alone can miss its day). Throws when a cheat refuses; returns whether the
   * battle opened. Its Continue and Skip are the caller's, or `clearModals`'. */
  const toArrival = async ({ warships = 0, on, jump: jumpBy = heldJump, days = 8 } = {}) => {
    if (warships && !(await cheat({ kind: 'warships', count: warships }))) throw new Error('the warships cheat refused');
    if (!(await cheat({ kind: 'to_arrival' }))) throw new Error('the to-arrival cheat refused');
    for (let i = 0; i < days && !(await atArrival()); i++) {
      await clearModals({ until: atArrival, on });
      if (await atArrival()) break;
      await jumpBy(1);
      if (i >= 3 && !(await atArrival())) {
        await speed(1);
        for (let k = 0; k < 25 && !(await atArrival()); k++) await sleep(100);
      }
    }
    return atArrival();
  };
  /** What `#notice` says when a saved checkpoint can't load (src/store.ts
   * `loadSavedCheckpoint`: a stale one the engine can't read, "Regenerate: hh-sim
   * checkpoints make"). */
  const CHECKPOINT_FAILED = /does not load|can't load|could not be read|cannot read|Loading .* failed/;
  /** Loads `quest`'s saved debug checkpoint through Set current quest (cheats on; the page
   * reloads to it) and waits for the page there. `quest` is a quest id
   * (`qpower_boot_sequence`, `qexperiments_service`), never a named checkpoint's id such as
   * `mid_act2` (those are `namedCheckpoint`'s). Throws when the quest has none (its pick
   * would start a skilled player's scout instead) and on a failed load's `#notice`. */
  const checkpoint = async (quest, { ms = 30000 } = {}) => {
    await cheats();
    const label = await evaluate(`[...document.querySelectorAll('#set-quest option')].find((o) => o.value === ${q(quest)})?.textContent ?? ''`);
    if (!/checkpoint/.test(label)) throw new Error(`Set current quest's ${quest} has no saved checkpoint ("${label}")`);
    await reloadTo(() => setValue('#set-quest', quest), `${quest}'s checkpoint`, ms);
  };
  /** Loads the named checkpoint `id` (checkpoints/index.json's `named` rows: Act 2 start,
   * Mid-Act 2 (Timeline 4), ...) through the Menu's New game from… (Saves tab,
   * `[data-checkpoint=id]`) and waits for the page there, as `checkpoint`. A `dev` one draws only behind `?dev` (pageUrl adds it). */
  const namedCheckpoint = async (id, { ms = 30000 } = {}) => {
    await menuTab('saves');
    // The page fetches the list after its first draw.
    await waitFor(`!!document.querySelector('.saved-checkpoint[data-checkpoint=${q(id)}]')`, `${id} in the Saves tab`);
    await reloadTo(() => click(`.saved-checkpoint[data-checkpoint=${q(id)}]`, `start from ${id}`), `checkpoint ${id}`, ms);
  };
  /** Opens the game on `state` (the engine's JSON string, as engine.mjs builds one), paused, its popups
   * read: the page gets it in place of the named checkpoint `id`'s own, once. The page must be up (`load()`). */
  const serveState = async (state, { id = 'mid_act2' } = {}) => {
    await evaluate(`(() => {
      const real = window.fetch;
      window.fetch = async (u, o) => {
        const r = await real(u, o);
        if (!String(u).endsWith(${q(`/${id}.json`)})) return r;
        window.fetch = real;
        return new Response(JSON.stringify({ ...(await r.json()), state: ${q(state)}, actions: [] }), { headers: { 'Content-Type': 'application/json' } });
      };
    })()`);
    await namedCheckpoint(id);
    await clearModals();
    await speed(0);
  };
  /** Runs `go` (a pick that reloads the page to a saved checkpoint) and waits for the page
   * after the reload; throws on a failed load's `#notice` or after `ms`. */
  const reloadTo = async (go, what, ms) => {
    await evaluate('window.__stale = true');
    await go();
    for (const end = Date.now() + ms; ; await sleep(poll)) {
      if (Date.now() > end) throw new Error(`timed out waiting for ${what}`);
      // Mid-reload an evaluate can fail: try again.
      const s = await evaluate(`({ stale: !!window.__stale, notice: document.getElementById('notice')?.textContent ?? '', ready: ${READY} })`).catch(() => null);
      if (!s) continue;
      if (s.stale && CHECKPOINT_FAILED.test(s.notice)) throw new Error(`${what}: ${s.notice}`);
      if (!s.stale && s.ready) break;
    }
    await sleep(settle);
    await waitFor(READY, `the page at ${what}`, readyMs);
  };
  /** Into Act 2 with the calendar running, paused: `quest`'s saved checkpoint (default The
   * Lunar Frontier, 2120; an Act 1 one, such as the Telescope's `qdeep_space_telescope`,
   * has its quests completed by cheat until the Telescope's ends Act 1's run), everything over it cleared, a day jumped. `onLoad` runs once the checkpoint
   * is up; `on` and `jump` (default `heldJump`) as for `clearModals` and `toFirstContact`. */
  const toAct2 = async ({ quest = 'qexperiments_service', onLoad = async () => {}, on, jump: jumpBy = heldJump } = {}) => {
    await checkpoint(quest);
    await onLoad();
    await sleep(500);
    await clearModals({ on });
    // Act 1's status bar reads "Year N"; Act 2's the calendar's "2120".
    for (let i = 0; i < 4 && /^Year \d/.test((await text('#day')) ?? ''); i++) {
      await cheat({ kind: 'complete_quest' });
      await clearModals({ on });
      if (/^Year \d/.test((await text('#day')) ?? '')) {
        await jumpBy(1);
        await clearModals({ on });
      }
    }
    await jumpBy(1);
    await clearModals({ on });
    await speed(0);
    await waitFor(`!!document.querySelector('[data-testid="calendar-year"]')`, 'the calendar', 10000);
  };
  /** Starts the Menu's scenario `id` (scenarios/), as its Start button does; Cheats stay as
   * they are (`setCheats` first). */
  const startScenario = async (id) => {
    await debugMenu();
    await setValue('#scenario', id);
    await click('#start-scenario', `start the scenario ${id}`);
    await sleep(settle);
  };
  /** Closes takeover `id` by its nav tile, if it is open. */
  const closeTakeover = async (id) => {
    if (await exists(`[data-takeover="${id}"]`)) await click(`.nav-tile[data-nav="${id}"]`, `close ${id}`);
    await waitFor(`!document.querySelector('[data-takeover="${id}"]')`, `the ${id} view closed`, 3000);
  };
  /** Program `i`'s tab in the Programs view (open), Text or Blocks. */
  const programTab = async (i) => {
    await click(`[data-testid="text-editor-tab-${i}"], [data-testid="blocks-tab-${i}"]`, `program ${i}'s tab`);
    await sleep(200);
  };
  /** The Programs view (its nav tile, unless it is open) in Text mode, its text area up. The view
   * remembers its mode. */
  const openText = async () => {
    await panel('programs');
    if (!(await exists('[data-testid="text-editor"]'))) await click('[data-testid="mode-text"]', 'Text mode');
    await waitFor(`!!document.querySelector('[data-testid="text-editor-area"]')`, 'the text area', 3000);
  };
  /** Program `i`'s whole text replaced in Text mode, as one edit the browser's undo knows,
   * then applied: paused it applies itself, else (or held back) by the Apply button. */
  const writeProgram = async (i, program) => {
    await openText();
    await programTab(i);
    await evaluate(`(() => {
      const a = document.querySelector('[data-testid="text-editor-area"]');
      a.focus();
      a.select();
      document.execCommand(${program ? `'insertText', false, ${q(program)}` : `'delete'`});
    })()`);
    await sleep(700);
    if (await exists('[data-testid="text-editor-apply"]:not([disabled])')) await click('[data-testid="text-editor-apply"]', 'Apply');
    await sleep(300);
  };
  /** Saves the shown tab to the Library as new program `name` (the Programs view open). */
  const saveProgram = async (name) => {
    if ((await evaluate(`document.querySelector('[data-testid="library"]')?.dataset.open`)) !== 'true') await click('[data-testid="library-fold"]', 'the Library');
    await sleep(150);
    await setValue('#loadout-name', name);
    await sleep(150);
    await click('[data-testid="loadout-save-new"]', `save ${name}`);
    await sleep(300);
  };
  /** Real mouse input at a point of the page: `clicks` clicks in a row. `modifiers`: as `press`'s. */
  const clickAt = async (x, y, { modifiers = 0, clicks = 1 } = {}) => {
    await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x, y, modifiers });
    for (let n = 1; n <= clicks; n++)
      for (const type of ['mousePressed', 'mouseReleased']) await send('Input.dispatchMouseEvent', { type, x, y, button: 'left', clickCount: n, modifiers });
    await sleep(120);
  };
  /** The real pointer moved onto the center of `sel` (scrolled into view), and `ms` for its hover card
   * (`#help-card`). `sel` names the element with the `data-help` or `data-tip`, not a wider row around it. */
  const hover = async (sel, { ms = 500 } = {}) => {
    const at = await evaluate(`(() => {
      const e = document.querySelector(${q(sel)});
      if (!e) return null;
      e.scrollIntoView({ block: 'center' });
      const r = e.getBoundingClientRect();
      return { x: r.left + r.width / 2, y: r.top + r.height / 2 };
    })()`);
    if (!at) throw new Error(`nothing to hover at ${sel}`);
    // Off it first, so a second hover of the same thing enters it again.
    await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 2, y: 2 });
    await sleep(120);
    await send('Input.dispatchMouseEvent', { type: 'mouseMoved', ...at });
    await sleep(ms);
  };
  /** Takes a rank of Cortex talent `id` (the Cortex open), or gives one back with `remove`. `part`: which
   * half (0, 1) of a 'Pick one'. While paused it is a draft (376). A refused click changes nothing and
   * says nothing here: returns the talent's rank after it. */
  const clickTalent = async (id, { part = 0, remove = false } = {}) => {
    // The shape drawn in the node takes the click, the node's group the right click.
    const rank = await evaluate(`(async () => {
      const node = document.querySelector(${q(`[data-node="${id}"]`)});
      if (!node) return null;
      const at = node.querySelector(':scope > [data-part="${part}"]') ?? node.querySelector(':scope > g:not(.cx-prereq)');
      at.dispatchEvent(new MouseEvent(${q(remove ? 'contextmenu' : 'click')}, { bubbles: true, cancelable: true, button: ${remove ? 2 : 0} }));
      await new Promise((r) => setTimeout(r, ${settle / 5}));
      return Number(document.querySelector(${q(`[data-node="${id}"]`)}).dataset.rank);
    })()`);
    if (rank === null) throw new Error(`no Cortex talent ${id}`);
    return rank;
  };
  /** One real key (`Input.dispatchKeyEvent`: focus, defaults and the browser's own editing
   * as for a player's), by its `KeyboardEvent.key`. `text`: what it types ('\r' for Enter). `modifiers`: 1 Alt, 2 Ctrl, 8 Shift;
   * `commands`: the editing command a headless page needs beside it (Ctrl+Z: ['undo']; a
   * caret arrow: ['moveLeft']). */
  const press = async (key, { modifiers = 0, commands, text: typed } = {}) => {
    const p = { key, code: /^[a-z]$/i.test(key) ? `Key${key.toUpperCase()}` : /^\d$/.test(key) ? `Digit${key}` : key === ' ' ? 'Space' : key, windowsVirtualKeyCode: KEY_CODES[key] ?? key.toUpperCase().charCodeAt(0), modifiers };
    await send('Input.dispatchKeyEvent', { type: typed ? 'keyDown' : 'rawKeyDown', ...p, ...(typed ? { text: typed } : {}), ...(commands ? { commands } : {}) });
    await send('Input.dispatchKeyEvent', { type: 'keyUp', ...p });
  };
  /** A field filled as a player does: clicked (so its focus events fire, which headless a scripted `focus()`
   * doesn't do before any real input), `text` put in, and `key` pressed. */
  const typeInto = async (sel, text, { key = 'Enter' } = {}) => {
    const at = await evaluate(`(() => {
      const e = document.querySelector(${q(sel)});
      if (!e) return null;
      e.scrollIntoView({ block: 'center' });
      const r = e.getBoundingClientRect();
      return [r.x + r.width / 2, r.y + r.height / 2];
    })()`);
    if (!at) throw new Error(`no field ${sel}`);
    await clickAt(...at);
    await send('Input.insertText', { text });
    await press(key);
    await sleep(250);
  };
  /** Types `s` into the focused field, a key a character. */
  const type = async (s) => {
    for (const c of s) {
      if (c === '\n') await press('Enter', { text: '\r' });
      else {
        await send('Input.dispatchKeyEvent', { type: 'keyDown', text: c, key: c });
        await send('Input.dispatchKeyEvent', { type: 'keyUp', key: c });
      }
    }
    await sleep(60);
  };
  /** Into Act 2 with Cheats off, paused, for a check of what a player has not unlocked yet:
   * every other route starts from The Lunar Frontier's checkpoint, which owns the program language (563).
   * Starts `scenario`, runs `inAct1` once its first quest is done (Research open), then
   * completes quests through the debug hook until the calendar shows. */
  const toAct2Plain = async ({ scenario = 'rich', inAct1 = async () => {}, on } = {}) => {
    await setCheats(false);
    await startScenario(scenario);
    const quest = async () => {
      await cheat({ kind: 'complete_quest' });
      await clearModals({ on });
      await jump(1);
      await clearModals({ on });
    };
    await quest();
    await inAct1();
    for (let i = 0; i < 15 && (await year()) < 0; i++) await quest();
    await speed(0);
    await waitFor(`!!document.querySelector('[data-testid="calendar-year"]')`, 'the calendar', 10000);
  };
  /** Act 2's Retire and its confirm, up to the run summary (read it, or `clearModals()`). */
  const retire = async () => {
    await panel('retirement');
    await click('[data-testid="retire"]', 'retire');
    await click('[data-testid="retire-confirm"]', 'retire confirm');
    await waitFor(`!!document.querySelector('[data-testid="summary"]')`, 'the retirement', 8000);
  };
  /** Ends the run the way the game allows there (cheats on). In Act 1 (288: no Retire, no
   * boredom cap) the debug cheat completes the main quest through the Telescope, whose
   * completion retires the run into Act 2, as `toAct2` does; in Act 2, a Retire press. Every
   * popup after it is read; leaves the new run paused. Returns the run summary's text, if
   * one showed. */
  const endRun = async () => {
    const r0 = await run();
    let summary = '';
    const on = async (kind) => {
      if (kind === 'summary') summary = await evaluate(`document.querySelector('[data-testid="summary"]')?.textContent ?? ''`);
    };
    if (await exists('[data-testid="calendar-year"]')) {
      await retire();
    } else {
      for (let i = 0; i < 6 && (await run()) === r0; i++) {
        await cheat({ kind: 'complete_quest' });
        await clearModals({ on });
        await jump(1);
        await clearModals({ on });
      }
    }
    await clearModals({ on });
    await speed(0);
    return summary;
  };
  /** The notice line's text ('' when none). */
  const noticeText = () => evaluate(`document.getElementById('notice')?.textContent ?? ''`);
  /** Reads an act's or a beat's slides through to what follows them. */
  const readScene = async () => {
    for (let i = 0; i < 10 && (await exists('[data-testid="scene"]')); i++) await click('[data-testid="scene"]', 'scene slide');
  };
  /** What a launch burns, one Load places and a pad holds now, from the page's view. */
  const padNumbers = () =>
    view('({ fuel: Number(v.pad_math.fuel.value), load: Number(v.pad_math.load.value), capacity: Number(v.pads[0]?.capacity ?? 0) })');
  /** First Contact's scene on screen, by its id (381: its first slide's "nobody built",
   * matched here until 357 rewrote it, left qa's Act 2 phase short of First Contact). */
  const atFirstContact = () => exists('[data-testid="scene"][data-scene="scouts_first"]');
  /** From Act 2, the calendar jumped to First Contact (2160) and left on its scene: 200-day
   * jumps, then 5 from 2159, with one hand retirement from `retireAt` (2153: a run ending on
   * its own near 2160 would put the first wave in a retirement's gap, shown only after it).
   * `onRetire()` runs after the retirement's popups are cleared; `on` as for `clearModals`;
   * `jump` (default `heldJump`) is each jump. Returns whether First Contact came. */
  const toFirstContact = async ({ retireAt = 2153, onRetire = async () => {}, on, jump: jumpBy = heldJump, max = 400 } = {}) => {
    let retired = false;
    let met = false;
    for (let i = 0; i < max && !met; i++) {
      const y = await year();
      if (!retired && y >= retireAt) {
        retired = true;
        await panel('retirement');
        if (await evaluate(`!document.querySelector('[data-testid="retire"]')?.disabled`)) {
          await click('[data-testid="retire"]', 'retire');
          await sleep(250);
          await click('[data-testid="retire-confirm"]', 'retire confirm');
          await sleep(250);
          // The run back online in the gap's last years can open on First Contact (381: read
          // away here, it was never seen below): stop at it.
          await clearModals({ until: atFirstContact, on });
          met = await atFirstContact();
          if (!met) await onRetire();
        }
        continue;
      }
      await jumpBy(y < 2159 ? 200 : 5);
      met = await atFirstContact();
      if (!met) await clearModals({ until: atFirstContact, on });
      met = await atFirstContact();
    }
    return met;
  };
  return {
    waitFor,
    exists,
    text,
    year,
    click,
    setValue,
    load,
    pickCommand,
    runOnly,
    readStory,
    autoStory,
    buildings,
    editSave,
    setIdeology,
    own,
    view,
    noticeText,
    readScene,
    padNumbers,
    // The day count itself (`data-day`; the bar shows the year alone).
    day: async () => Number(await evaluate(`document.getElementById('day').dataset.day`)),
    run,
    speed,
    panel,
    debugMenu,
    menuTab,
    cheats,
    setCheats,
    cheat,
    grant,
    ownKept,
    setBoredom,
    completeResearch,
    jump,
    autopilot,
    pilotText,
    heldJump,
    clearModals,
    atArrival,
    toArrival,
    checkpoint,
    namedCheckpoint,
    serveState,
    toAct2,
    toAct2Plain,
    startScenario,
    closeTakeover,
    programTab,
    openText,
    writeProgram,
    saveProgram,
    clickAt,
    typeInto,
    hover,
    clickTalent,
    press,
    type,
    atFirstContact,
    toFirstContact,
    retire,
    endRun,
  };
}
