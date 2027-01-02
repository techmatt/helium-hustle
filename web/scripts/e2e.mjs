// Browser check: drives headless Edge or Chrome over the DevTools protocol (no
// packages) against a served page.
//   1. A fresh game through the normal UI only (no debug menu): only Solar Panel and Data
//      Center offered, the right-column program and Add to Program but no Run,
//      Programs tile or Editor link (Programming isn't bought, Cheats on or not: 563), two
//      quick adds both land, Act 1's scene, then First Light's objective modal alone,
//      then the opening through Double Duty (`qdouble_duty`; quests by id, in content's order; each
//      quest change a modal chain holding the clock; the first pad offers Titanium only;
//      Launch Pads never shown), no Retirement tile and boredom with no cap (Act 1 is
//      one run, 288), the career's play log on disk as a bot's. Then from the Telescope's
//      checkpoint the autopilot finishes it: the run retires at once into Act 2 (2120, run
//      2, a scene and no run summary, the Retirement tile open), and at Act 2's boredom cap
//      the forced retirement's summary holds the clock (a double-click on Continue buys
//      nothing under it) and Continue plays the next run at 1x (435: Settings' Speed after
//      retirement, which `launch` stores as 1x for the lanes).
//   2. Every panel: scenario late_unlocks opens Research, Projects and Ideologies (its
//      Research Lab built, past a second run); no locked project shown, a funded one; every nav tile opens; the
//      cheated mark, a jump ahead, the cheat building and Complete all research, and the
//      replay check.
//   3. Act 1's speeds (pause to 10x), a program's current-line frame at 10x and (scenario
//      everything, Accelerated Scheduling's flag set) 50x, each speed's days per second,
//      pause, click-to-buy (a green card's text buys, its Sell 1 doesn't, no −/+ without upkeep, space after
//      a click pauses and buys nothing, a gray card says why), a reload keeping the save,
//      a save from another revision loaded as it is (290), the scenarios and the replay check.
//   6. (Run before 5.) The program instructions, from scenario late_unlocks (Cheats off
//      until the readings): an `if` / `build` / `buy land`
//      / `if` program written through the editor, live values, unattended builds, verb
//      lines (Run a Smelter 0, then all), a false `if` taking its step and jumping its body,
//      then a loadout saved and loaded in the next run (the scenario is in Act 1: the
//      Telescope's completion by cheat ends its run). Shot program-logic.png.
//   5. (Run before 4.) Readability: a capped resource's positive rate (Resources, Energy's
//      green; the status bar's unmarked), Resources' two groups, an affordable card's tinted
//      header and the Land row's green, scenario pad_loading's full pad short on fuel
//      then Ready (green Launch, border, nav dot), a boredom beat that leaves the main
//      quest pinned and counts unread in a folded Events until it is open and on screen
//      for a second, and no boredom phase popup (309), Burnout alone. Shots read-*.png,
//      parked-*.png.
//   4. The theme: light by default; the Menu's Settings and debug toggles switch it with no
//      element moving, and a reload keeps it.
//   7. (Run before 5.) The program text editor, from scenario everything: a pasted
//      program with a red (junk) and an amber (locked) line, applied by itself while paused
//      (391; running, by a 3x click), green and gray dots
//      and an if's fired count; the block editor keeps every line (unparsed and locked
//      rows); the text round-trips; a tab switch saves; a loadout of it loads in the
//      next run (Act 2's first, as in 6) with every line. Shot text-editor.png.
//   8. (Run before 5.) else: an if/else typed in the text editor shows the same lines in
//      the block view and back, and at 1x each pass runs the branch its if picks. Shot
//      program-else.png.
//   9. (Run before 5.) The text editor's All instructions panel: on a fresh career with
//      Programming bought (scenario rich, Cheats off), only usable entries (nothing locked or
//      amber); one entry per shape (334), the filter finding things by name filled in;
//      clicks writing an `if ... > 0` with its body, else only where it fits, hover cards
//      beside the list; in scenario everything the same clicks Apply cleanly, the block view
//      matches and the `if` runs at 1x. Shot instructions.png.
//  10. (Run before 5.) The Programs view's Blocks mode, from scenario everything: the nav tile opens
//      it in Blocks (a new player's mode), an if/else and a 4x line built by clicks and
//      number fields only, Text shows the same lines (the count first), and at 1x the 4x
//      line's run dots fill day by day. Shots programs-blocks.png, programs-text.png,
//      programs-dots.png.
//  11. (Run before 5.) Story and Achievements: a new game played by the debug autopilot's
//      quest steps to Friends in High Places (`qa_voice`; it never buys Programming: the program shows, the Programs tile doesn't); Story shows the Act 1 band, every finished beat
//      lit, the active one glowing with its task, one "???" below and no achievements; a lit beat's click expands it (Reward line) and its Replay replays its modal; the
//      Achievements tile is absent in Act 1 (337), and from The Lunar Frontier's checkpoint shows the
//      hands-free runs' row, then row 1, and the hands-free marker (532). Shots story-qa_voice.png, achievements-act2.png,
//      side-quest-popup.png.
//  12. (Run before 5.) Blank lines, colons and indents (492), from scenario everything, with real
//      keys: single and double blank lines through Apply, the Library and a reload, none shown in
//      Blocks, a dragged line taking its own along; an if/else typed with Enter and Backspace
//      alone; the colon as the caret leaves a line, its undo, `idle:` red; a program of 600
//      lines applied, run and typed in.
// Any uncaught page error fails the run.
//   HH_URL      the page, required: a `vite preview` of a static build (TESTING.md)
//   HH_BROWSER  a browser off the usual paths
//   HH_PROFILE  browser profile dir (default ../out/e2e-profile, wiped first)
//   HH_SHOTS    <dir>: save a PNG of the page at each step worth seeing
//   HH_ONLY     <n>[,<n>...]: run only these sections, in the usual order; a skipped one's
//               leftovers that later ones need (a loaded game with story modals clicked
//               through, the cheats open, 5's notice) are set up directly
// The DevTools harness (launch, waitFor, load, panel...) is scripts/cdp.mjs.
import { existsSync, mkdirSync, readFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { TAKEOVER_TILES, capture, driver, launch, pageUrl, q, shortCommand, sleep } from './cdp.mjs';
import { act1Quests, content, storyQuests } from './content.mjs';

const here = dirname(fileURLToPath(import.meta.url));
// A first visit starts on a random seed (297): the script names its own.
const url = (() => {
  const u = new URL(pageUrl('e2e'));
  u.searchParams.set('seed', '0');
  return u.href;
})();
/** The sections in the order they run: 6 to 12 before 5, which leaves a notice for 4. (Up
 * here so HH_ONLY is checked against it before a browser starts; the functions are hoisted.) */
const SECTIONS = [
  [1, freshGame],
  [2, everyPanel],
  [3, speedsAndSaves],
  // ---- 6. program instructions (before 5): if, build, buy land ----
  [6, programLogic],
  // ---- 7. the program text editor (before 5) ----
  [7, textEditor],
  // ---- 8. else (before 5): an if/else from the text editor ----
  [8, programElse],
  // ---- 9. the All instructions panel (before 5) ----
  [9, instructionPanel],
  // ---- 10. the Programs view's Blocks mode (before 5) ----
  [10, programsBlocks],
  // ---- 11. Story's quest timeline at qa_voice and the Achievements tile (before 5) ----
  [11, storyView],
  // ---- 12. blank lines, colons and indents in Text (before 5) ----
  [12, textLayout],
  [5, readabilitySection],
  [4, themeSection],
];
/** HH_ONLY's sections, or null for all of them. */
const ONLY = process.env.HH_ONLY ? new Set(process.env.HH_ONLY.split(',').map((s) => Number(s.trim()))) : null;
if (ONLY && [...ONLY].some((n) => !SECTIONS.some(([m]) => m === n))) {
  const valid = SECTIONS.map(([m]) => m).sort((x, y) => x - y).join(', ');
  console.error(`e2e: HH_ONLY takes section numbers (${valid}), comma-separated: ${process.env.HH_ONLY}`);
  process.exit(2);
}
const b = await launch({ width: 1600, height: 900, profileRoot: process.env.HH_PROFILE ?? resolve(here, '../../out/e2e-profile') });
const { send, evaluate } = b;
const pageErrors = b.errors;
// settle: a dev server just after an edit may reload the page once more.
const { waitFor, exists, click, setValue, load: loadPage, day, run, speed, panel, debugMenu, cheats, ownKept, grant, setBoredom, completeResearch, jump, autopilot, runOnly, readStory, autoStory, buildings, checkpoint, clearModals, toAct2, openText, clickAt, press, startScenario, readScene, noticeText, padNumbers, endRun } = driver(b, { url, settle: 700 });
/** Past section 1's opening, story modals are clicked through as they open, after every load too. */
let storyAuto = false;
const load = async (u = url) => {
  await loadPage(u);
  if (storyAuto) await autoStory();
};
/** The text editor's status line. */
const editorStatus = () => evaluate(`document.querySelector('[data-testid="text-editor-status"]').textContent`);
const enabled = (sel) => evaluate(`(() => { const b = document.querySelector(${q(sel)}); return !!b && !b.disabled; })()`);
const navVisible = (id) => exists(`.nav-tile[data-nav="${id}"]`);
/** With HH_SHOTS=<dir>, saves a PNG of the page at each named moment. */
const shot = async (name) => {
  if (!process.env.HH_SHOTS) return;
  mkdirSync(process.env.HH_SHOTS, { recursive: true });
  await capture(b, resolve(process.env.HH_SHOTS, `${name}.png`));
};

const failures = [];
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures.push(what);
};
/** check() for a check that directly follows an act: on a failure, also prints #notice
 * (the engine's refusal, if it gave one). */
const checkAct = async (ok, what) => {
  check(ok, what);
  if (ok) return;
  const n = await noticeText().catch(() => '');
  if (n) console.log(`     #notice: ${n}`);
};

/** (492) Program text as the game writes it: a colon ends each line that opens a block. */
const coloned = (text) => text.replace(/^( *(?:if|else|while)\b[^\n]*[^:\n]|else)$/gim, '$1:');
/** The Programs view's Text mode text area, and its text. */
const AREA = '[data-testid="text-editor-area"]';
const area = () => evaluate(`document.querySelector(${q(AREA)}).value`);
/** A scenario (cheats on) played at 1x until program logic opens (the first day two
 * processors work), then paused. */
async function freshLogicGame(scenario = 'everything') {
  await speed(0);
  await startScenario(scenario);
  await ownKept();
  await speed(1);
  await waitFor(`window.hhDebug.logic()`, 'the instructions to unlock', 8000);
  await speed(0);
}
/** Scenario pad_loading's propellant, a little short of a launch. */
const PAD_LOADING_FUEL = Number(JSON.parse(readFileSync(resolve(here, '../../scenarios/pad_loading.json'), 'utf-8')).start.resources.propellant);

/** Every processor onto the program shown. */
const maxProcs = async () => {
  while (await enabled('[data-testid="proc-plus"]')) await click('[data-testid="proc-plus"]');
};

/** Plays at 1x and reads `read()` once on each of up to `days` new days, stopping early once
 * `until(reads)`; leaves the game paused. (430) A program lights one costed line a day, so a
 * check of what a pass does reads its days together, never one day's rows. */
async function overDays(read, days, until = () => false) {
  const seen = [];
  await speed(1);
  while (seen.length < days && !until(seen)) {
    const d = await day();
    for (let t = 0; t < 50 && (await day()) === d; t++) await sleep(100);
    seen.push(await read());
  }
  await speed(0);
  return seen;
}

/** What the player reads off the screen each look: resources, buildings, pads. */
const look = () =>
  evaluate(`(() => {
    const res = {};
    for (const tr of document.querySelectorAll('tr[data-res]')) res[tr.dataset.res] = Number(tr.dataset.amount);
    const quest = document.querySelector('[data-testid="quest"]')?.dataset.quest ?? null;
    const lines = [...document.querySelectorAll('.lines li')].map((li) => li.dataset.command);
    return { res, quest, lines, day: Number(document.getElementById('day').dataset.day) };
  })()`);

/** Program A, one processor, lines of counts 2, 1, 3: at 10x (a day a redraw) the
 * current-line frame walks the queue in order, the lines keep their order and no line's
 * name moves; at 50x (several days a redraw) no frame hops around, and the lines show
 * what ran over the span. Leaves the game paused. */
async function programOrder(fast) {
  // fast: also 50x (a career holding Accelerated Scheduling's flag).
  const queue = [['idle', 2], ['cloud_compute', 1], ['idle', 3]];
  await speed(0);
  await click('.prog-tabs button[data-program="0"]');
  if (await exists('.lines .line')) await click('.prog-procs button[data-tip="Clear this program"]');
  while (Number(await evaluate(`document.querySelector('.prog-procs span').textContent.match(/\\d+/)[0]`)) > 1) {
    await click('[data-testid="proc-minus"]');
  }
  if (!(await enabled('[data-testid="proc-minus"]'))) await click('[data-testid="proc-plus"]');
  await panel('commands');
  for (const [c] of queue) await click(`[data-testid="add-${c}"]`);
  for (const [i, [, n]] of queue.entries()) {
    for (let k = 1; k < n; k++) await click(`.lines .line[data-line="${i}"] button:nth-of-type(2)`);
  }
  const order = () => evaluate(`[...document.querySelectorAll('.lines .line')].map((l) => l.dataset.command + 'x' + l.textContent.match(/\\(x(\\d+)\\)/)[1]).join(' ')`);
  const queued = queue.map(([c, n]) => `${c}x${n}`).join(' ');
  check((await order()) === queued, `program queued in order: ${await order()}`);
  // Each day's pointer, and where each line's name starts (it must never move).
  await evaluate(`(() => { window.__ptr = []; window.__left = new Set(); window.__ob?.disconnect();
    window.__ob = new MutationObserver(() => {
      const p = [...document.querySelectorAll('.lines .line')].findIndex((l) => l.classList.contains('current'));
      const d = Number(document.getElementById('day').dataset.day);
      if (window.__ptr.at(-1)?.[0] === d) window.__ptr.pop();
      window.__ptr.push([d, p]);
      for (const n of document.querySelectorAll('.lines .line-name')) {
        const r = document.createRange();
        r.selectNodeContents(n);
        window.__left.add(Math.round(r.getBoundingClientRect().left));
      }
    });
    window.__ob.observe(document.querySelector('.lines'), { subtree: true, attributes: true, childList: true }); })()`);
  await speed(10);
  await sleep(2500);
  await speed(0);
  const ptr = await evaluate('window.__ptr');
  // Judged by days, not redraws (440): under load a redraw covers several days, and the
  // pointer is then that many days on. One pass is the queue's counts in days, so some start
  // must put every day seen on its line.
  const pass = queue.flatMap(([, n], i) => Array(n).fill(i));
  const walks = pass.some((_, from) => ptr.every(([d, p]) => p === pass[(d - ptr[0][0] + from) % pass.length]));
  check(new Set(ptr.map(([, p]) => p)).size === queue.length && walks, `10x: the pointer walks the queue in order (day:line ${ptr.map((x) => x.join(':')).join(' ')})`);
  check((await order()) === queued, `10x: lines keep their order: ${await order()}`);
  await shot('program-lines');
  const lefts = await evaluate('[...window.__left]');
  check(lefts.length === 1, `10x: no line's text moves as the pointer walks (name starts at ${lefts.join(', ')} px)`);
  if (!fast) {
    await evaluate('window.__ob.disconnect()');
    return;
  }
  await evaluate('window.__ptr = []');
  await speed(50);
  await sleep(1000);
  // Read before pausing: paused, the frame is back.
  const ptr50 = (await evaluate('window.__ptr')).map(([, p]) => p);
  const lit = await evaluate(`document.querySelectorAll('.lines .line[class*="out-"]').length`);
  const note = await exists('[data-testid="lines-span"]');
  const fastOrder = await order();
  await speed(0);
  check(
    ptr50.length > 0 && ptr50.every((p) => p === -1) && note && lit >= 2,
    `50x: no hopping pointer, lines lit by the span (pointer ${ptr50.join(',')}, ${lit} lit)`,
  );
  check(fastOrder === queued, `50x: lines keep their order: ${fastOrder}`);
  await evaluate('window.__ob.disconnect()');
}

// The Act 1 opening, as a player would: two Solar Panels (qpower_boot_sequence), an Excavator,
// Buy Science and Basic Blueprints, the Smelter (qsmelting), storage, the Launch Pad
// and its titanium shipment (qfirst_shipment, which opens the Refinery), then Refineries and a
// full pad of Helium-3 (qfull_load), a second Data Center and a second program (qdouble_duty: `doubleDuty`).
const ORDER = [
  ['solar_panel', 2], ['excavator', 1], ['smelter', 1], ['solar_panel', 3], ['excavator', 2],
  ['storage_depot', 1], ['solar_panel', 4], ['launch_pad', 1], ['solar_panel', 5],
  ['refinery', 1], ['solar_panel', 6], ['refinery', 2], ['solar_panel', 7],
];
/** Double Duty's own builds: the second Data Center takes circuits, which
 * a Fabricator makes, and it needs the regolith of more Excavators. */
const DOUBLE_ORDER = [['fabricator', 1], ['excavator', 4], ['data_center', 2]];
/** Where play stops: Double Duty (qdouble_duty) done, Supply Line active. */
const OPENING_END = 'qtrade';
/** Act 1's main quests' ids in content order (content.mjs's `act1Quests`: through the
 * Telescope): the opening's checks name quests by id, never by their numbers. */
const ACT1 = act1Quests().map((e) => e.id);

/** Double Duty (630), from the right column alone, as a new player has no Programs view: with the second
 * Data Center bought, its processor is free and a few days pass without the quest completing; then
 * Program B's tab, a command added to it from Commands, and `+` for its processor. Program A keeps its lines. */
async function doubleDuty() {
  check(!(await navVisible('programs')) && !(await exists('[data-testid="open-editor"]')), 'Double Duty comes before the Programs view: no tile, no Editor link');
  await panel('commands');
  const free = () => evaluate(`document.querySelector('[data-testid="proc-count"]').textContent`);
  const d0 = await day();
  await waitFor(`Number(document.getElementById('day').dataset.day) > ${d0} + 2`, 'two days with a second Data Center alone', 8000);
  check((await look()).quest === 'qdouble_duty', `a second Data Center alone doesn't complete Double Duty (days ${d0}-${await day()}): ${await free()}`);
  await click('.prog-tabs button[data-program="1"]', "Program B's tab");
  check(await evaluate(`document.querySelectorAll('.lines li').length === 0`), 'Program B opens empty');
  await click('[data-testid="add-cloud_compute"]', 'add a command to Program B');
  check(await evaluate(`document.querySelectorAll('.lines li').length === 1`), 'the command went to Program B');
  check(!(await evaluate(`document.querySelector('[data-testid="proc-plus"]').disabled`)), `the new Data Center's processor is free to give: ${await free()}`);
  await click('[data-testid="proc-plus"]', "Program B's processor");
  await shot('double-duty-program-b');
  await waitFor(`document.querySelector('[data-testid="quest"]')?.dataset.quest !== 'qdouble_duty'`, 'Double Duty to complete', 8000);
  await click('.prog-tabs button[data-program="0"]', "Program A's tab");
}

/** Plays the opening from the screen, reading each story modal as it opens. Returns the
 * quests reached and the transitions seen; checks as it goes that every quest change came
 * with a modal that held the clock, that the first pad offered Titanium only, and that
 * Launch Pads never showed. qa.mjs's run 1 is the other copy of this loop, kept apart
 * on purpose: it plays on past Double Duty to look at screens (a longer ORDER, a launch at 10
 * cargo), where this one stops there checking the story (a full pad before a launch). */
async function playOpening() {
  await speed(10);
  const started = Date.now();
  let lastLog = 0;
  let quest = (await look()).quest;
  const reached = [quest];
  /** The quests a modal told the start of (its last page's quest). */
  const told = new Set();
  /** The quests a modal showed the payoff of. */
  const paid = new Set();
  let modals = 0;
  let pausedAll = true;
  let pickerChecked = false;
  let he3Checked = false;
  let fullPads = false;
  while (Date.now() - started < 400_000) {
    if (await exists('[data-testid="story-modal"]')) {
      const d0 = await day();
      await sleep(300);
      const held = (await day()) === d0;
      modals++;
      if (modals === 2) {
        // The first transition's chain, one page read: a reload shows the next unread page
        // again, held (readStory checks paused below; the 10x check, the speed it resumes).
        const first = await evaluate(`(() => { const m = document.querySelector('[data-testid="story-modal"]'); return { quest: m.dataset.quest, kind: m.dataset.kind, task: !!m.querySelector('.story-task') }; })()`);
        if (first.kind === 'payoff') paid.add(first.quest);
        if (first.task) told.add(first.quest);
        await click('[data-testid="story-next"]', 'story next');
        const pageText = () => evaluate(`document.querySelector('[data-testid="story-modal"] .story-text')?.textContent ?? null`);
        const next = await pageText();
        if (next !== null) {
          await load(url);
          check((await pageText()) === next, `a reload mid-chain shows its next unread page again ("${next.slice(0, 40)}...")`);
        }
      }
      // A shot of each transition's last page (its task).
      const pages = await readStory(async (p) => {
        if (p.task) await shot(`story-modal-${modals}-${p.quest}`);
      });
      const last = pages.at(-1);
      if (!held || !pages.every((p) => p.paused)) pausedAll = false;
      if (last?.task) told.add(last.quest);
      for (const p of pages) if (p.kind === 'payoff') paid.add(p.quest);
      console.log(`     story modal (day ${d0}): ${pages.map((p) => `${p.quest}/${p.kind}`).join(', ')}; task "${last?.task ?? ''}"`);
      await sleep(100);
      // At 10x the next day can open another story modal within that wait (Full Load's, then the
      // speculators'), which holds the clock again: that the clock ran to it is the resume.
      check(await exists('#speeds button[data-speed="10"][aria-pressed="true"]')
        || (await exists('[data-testid="story-modal"]') && (await day()) > d0), `the modal's last page resumes 10x (${last?.quest})`);
      continue;
    }
    const s = await look();
    if (s.quest !== quest) {
      // The wake that moved the quest may have opened its modal after the check above:
      // read it first (the modal holds the clock, so if it isn't open now it never opened).
      if (await exists('[data-testid="story-modal"]')) continue;
      check(told.has(s.quest) && paid.has(quest), `${quest} -> ${s.quest} opened ${quest}'s completion modal, then ${s.quest}'s intro ending on its task`);
      quest = s.quest;
      reached.push(quest);
    }
    if (quest === OPENING_END) break;
    if (await exists('[data-testid="summary"]')) {
      check(false, `no run summary in Act 1's opening (quest ${quest}): Act 1 has no retirement`);
      break;
    }
    if (Date.now() - lastLog > 5000) {
      lastLog = Date.now();
      const pad = await evaluate(`(() => { const p = document.querySelector('[data-pad="0"]'); return p ? p.querySelector('select').value + ' ' + p.dataset.cargo + ' ' + p.dataset.padState : '-'; })()`);
      console.log(`     day ${s.day}, quest ${s.quest}, credits ${s.res.credits}, science ${s.res.science ?? '-'}, titanium ${s.res.titanium ?? '-'}, he3 ${s.res.he3 ?? '-'}, propellant ${s.res.propellant ?? '-'}, pad ${pad}, program ${s.lines.join(',')}`);
    }
    // One read of the page (383): Full Load can complete between `look()` and here, its wake
    // showing Launch Pads with qdouble_duty's modal; only a sighting while the same render still
    // shows this quest, no modal open, is too early.
    const early = await evaluate(`(() => !!document.querySelector('[data-panel="commands"] [data-id="launch_pads"], [data-testid="add-launch_pads"], [data-panel="commands"] option[value="launch_pads"]')
      && document.querySelector('[data-testid="quest"]')?.dataset.quest === ${q(quest)}
      && !document.querySelector('[data-testid="story-modal"]'))()`);
    if (early && quest !== 'qdouble_duty') fullPads = true;
    // Research: Basic Blueprints for the Smelter and the pad (Full Load's Refinery too, 544), Advanced
    // Blueprints for Double Duty's Fabricator.
    const want = quest === 'qsmelting' || quest === 'qfirst_shipment' ? 'basic_blueprints' : quest === 'qdouble_duty' ? 'advanced_blueprints' : null;
    let science = false;
    if (want && (await navVisible('research'))) {
      await panel('research');
      const r = await evaluate(`(() => { const c = document.querySelector('[data-testid="research-${want}"]'); return c ? { done: c.classList.contains('done'), can: c.classList.contains('can-buy') } : null; })()`);
      if (r && !r.done && r.can) {
        await click(`[data-testid="research-${want}"]`);
        continue;
      }
      science = !!r && !r.done;
    }
    await panel('buildings');
    const b = await buildings();
    const double = quest === 'qdouble_duty';
    if (double && b.data_center.owned >= 2) {
      await doubleDuty();
      continue;
    }
    const goal = (double ? DOUBLE_ORDER : ORDER).find(([id, n]) => b[id] && b[id].owned < n);
    if (goal && b[goal[0]].buyable) {
      await click(`[data-testid="buy-${goal[0]}"]`);
      continue;
    }
    const credits = s.res.credits ?? 0;
    let cmd = 'cloud_compute';
    if (science) cmd = credits >= 15 ? 'buy_science' : 'cloud_compute';
    else if (!double && (b.launch_pad?.owned ?? 0) > 0) {
      await panel('launch_pads');
      const pad = await evaluate(`(() => { const p = document.querySelector('[data-pad="0"]'); return p && { good: p.querySelector('select').value,
        offered: [...p.querySelectorAll('select option')].map((o) => o.value), cargo: Number(p.dataset.cargo),
        full: Number(p.querySelector('[data-testid="capacity-0"]').textContent.split('/')[1]), launch: !p.querySelector('[data-testid="launch-0"]').disabled }; })()`);
      if (!pickerChecked && quest === 'qfirst_shipment') {
        pickerChecked = true;
        check(pad.offered.join(',') === ',titanium', `while First Shipment is active the first pad offers Titanium only: ${JSON.stringify(pad.offered)}`);
        await evaluate(`document.querySelector('.col-mid').scrollTop = 1e6`);
        // A closed select draws one option: list them for the shot.
        await evaluate(`document.querySelector('[data-pad="0"] select').size = 2`);
        await shot('pad-titanium-only');
        await evaluate(`document.querySelector('[data-pad="0"] select').removeAttribute('size')`);
      }
      // First Shipment ships titanium; Full Load a full pad of Helium-3 (a switch returns what is loaded).
      const good = quest === 'qfirst_shipment' ? 'titanium' : 'he3';
      if (pad.good !== good && pad.offered.includes(good)) {
        if (good === 'he3' && !he3Checked) {
          he3Checked = true;
          check(pad.offered.length > 2, `after First Shipment a pad can carry every good: ${JSON.stringify(pad.offered)}`);
        }
        await setValue('[data-pad="0"] select', good);
        continue;
      }
      const need = good === 'titanium' ? 20 : pad.full;
      const pads = await padNumbers();
      if (pad.good === good && pad.cargo >= need && pad.launch) {
        await click('[data-testid="launch-0"]');
        continue;
      }
      if (pad.good === good && pad.cargo < need) {
        if ((s.res[good] ?? 0) >= pads.load) cmd = 'load_pads';
        else if (good === 'titanium' && credits >= 25) cmd = 'buy_titanium';
      } else if (pad.good === good && (s.res.propellant ?? 0) < pads.fuel && credits >= 12) cmd = 'buy_propellant';
    } else if (goal) cmd = shortCommand(b[goal[0]].short, credits) ?? cmd;
    await runOnly(cmd, s.lines);
    await sleep(60);
  }
  check(pausedAll, 'every story modal held the clock (paused, no day passed)');
  check(!fullPads, 'Launch Pads stays hidden through the opening (it opens when Full Load completes)');
  return reached;
}

/** Section 6, from scenario late_unlocks (two processors): the instructions unlock after a day, a program of the shape `if` / `build` / `buy land` / `if` is
 * written through the editor, shows live values and builds unattended; verb lines;
 * a done line costs its step and a false `if` takes one and jumps its body. Shot `program-logic.png`. */
async function programLogic() {
  await speed(0);
  // Programming alone; late_unlocks owns Conditional Logic, which opens these lines itself (452).
  await setValue('#scenario', 'rich');
  await click('#start-scenario');
  await panel('commands');
  check(!(await exists('[data-testid="command-build"]')) && !(await exists('[data-testid="commands-logic-hint"]')), 'before the unlock no Build card, and no hint says how it unlocks');
  await debugMenu();
  await setValue('#scenario', 'late_unlocks');
  await click('#start-scenario');
  await panel('commands');
  await speed(1);
  await waitFor(`!!document.querySelector('[data-testid="command-build"]')`, 'the instructions to unlock', 8000);
  await speed(0);
  // 348: the panel has no Add row; Build is a Commands card, Buy Land is not.
  const noAddRow = () => evaluate(`![...document.querySelectorAll('[data-testid="programs"] .muted')].some((e) => e.textContent.trim() === 'Add:')`);
  check((await noAddRow()) && (await exists('[data-testid="commands-logic-hint"]')), 'no Add row in the program panel; the Commands hint shows');
  check(!(await evaluate(`[...document.querySelectorAll('[data-panel="commands"] .card h3')].some((h) => /buy land/i.test(h.textContent))`)), 'no Buy Land card on Commands');
  await click('.prog-tabs button[data-program="0"]');
  await click('.prog-procs button[data-tip="Clear this program"]');
  const line = (i) => `.lines li[data-line="${i}"]`;
  /** The program's lines: each line's op (a command line its command), `>` when indented. */
  const shapeOf = () => evaluate(`[...document.querySelectorAll('.lines li')].map((l) => (l.dataset.op ?? l.dataset.command) + (l.classList.contains('indented') ? '>' : '')).join(' ')`);
  // 348: Build from its Commands card (the real path); the panel's Add row is gone and this
  // scenario has no Programs view, so If, Buy Land and verbs append through hhDebug.addLine
  // at the top level, as the row did.
  const add = async (text) => {
    if (text === 'Build') {
      await panel('commands');
      await click('[data-testid="add-build"]');
    } else {
      const kind = { If: 'if', 'Buy Land': 'buy_land', Verb: 'verb' }[text];
      if (!kind || !(await evaluate(`window.hhDebug.addLine(0, ${q(kind)})`))) throw new Error(`no line added: ${text}`);
    }
    await sleep(60);
  };
  /** Picks a dropdown's option by its text (display names), or types a number. */
  const pick = async (sel, text) => {
    const ok = await evaluate(`(() => {
      const el = document.querySelector(${q(sel)});
      if (!el) return false;
      if (el.tagName === 'SELECT') {
        const o = [...el.options].find((o) => o.textContent.trim() === ${q(text)});
        if (!o) return false;
        el.value = o.value;
      } else el.value = ${q(text)};
      el.dispatchEvent(new Event('change', { bubbles: true }));
      return true;
    })()`);
    if (!ok) throw new Error(`nothing to pick at ${sel}: ${text}`);
    await sleep(60);
  };
  const clause = (i, n) => `${line(i)} .line-logic > span.clause:nth-of-type(${n})`;
  const setClause = async (i, n, reading, cmp, value) => {
    await pick(`${clause(i, n)} select[aria-label="Reading"]`, reading);
    await pick(`${clause(i, n)} select[aria-label="Comparison"]`, cmp);
    await pick(`${clause(i, n)} input`, value);
  };
  const indent = async (i) => {
    await click(`${line(i)} button[data-testid="line-indent"]`);
    await sleep(60);
  };
  await add('Build');
  await pick(`${line(0)} select[aria-label="Building"]`, 'Battery');
  await pick(`${line(0)} input[aria-label="Up to"]`, '1');
  await add('If');
  await setClause(1, 1, 'Energy', '<', '50');
  const unit = await evaluate(`document.querySelector(${q(`${clause(1, 1)} [data-unit-toggle]`)})?.textContent ?? ''`);
  check(unit === '%', `a fill reading's number shows its unit, a toggle: "${unit}"`);
  // The unit toggle: the same entry read as an amount, then back to a percent.
  await click(`${clause(1, 1)} [data-unit-toggle]`);
  await sleep(60);
  const asAmount = await evaluate(`[document.querySelector(${q(`${clause(1, 1)} [data-unit-toggle]`)}).textContent, document.querySelector(${q(line(1))}).dataset.tip.split('. ')[0]]`);
  check(asAmount[0] === 'amt' && asAmount[1] === 'If Energy < 50', `the toggle reads an amount: ${asAmount.join(', ')}`);
  await click(`${clause(1, 1)} [data-unit-toggle]`);
  await sleep(60);
  const asPercent = await evaluate(`document.querySelector(${q(line(1))}).dataset.tip.split('. ')[0]`);
  check(asPercent === 'If Energy < 50%', `and back to a percent: ${asPercent}`);
  // With the whole language owned, the gauges are offered in Act 1 too. Their locks are
  // checked in hh-core's tests.
  await ownKept();
  await sleep(100);
  const readingOptions = () => evaluate(`[...document.querySelectorAll(${q(`${clause(1, 1)} select[aria-label="Reading"] option`)})].map((o) => o.textContent.trim())`);
  const offered = await readingOptions();
  check(offered.includes('Daily rate') && offered.includes('Buildings owned') && !offered.includes('Days since a purchase'), `the language owned: the gauges are offered, and no Days since a purchase (431) (${offered.length} entries)`);
  // 295: a per-thing gauge is one entry with a dropdown of the thing.
  await pick(`${clause(1, 1)} select[aria-label="Reading"]`, 'Daily rate');
  await sleep(60);
  const things = await evaluate(`[...document.querySelectorAll(${q(`${clause(1, 1)} select[aria-label="Daily rate"] option`)})].map((o) => o.textContent.trim())`);
  const asRate = await evaluate(`document.querySelector(${q(line(1))}).dataset.tip.split('. ')[0]`);
  check(things.includes('Energy') && things.includes('Credits') && /per day/.test(asRate), `the Daily rate entry's dropdown names the resources: ${things.join(', ')}; ${asRate}`);
  await pick(`${clause(1, 1)} select[aria-label="Reading"]`, 'Energy');
  await sleep(60);
  await debugMenu();
  await add('Build');
  await pick(`${line(2)} select[aria-label="Building"]`, 'Solar Panel');
  await indent(2);
  await add('If');
  await setClause(3, 1, 'Free land', '<', '1');
  await pick(`${line(3)} select[aria-label="Join"]`, 'and');
  await setClause(3, 2, 'Credits', '>', '500');
  check(!(await exists(`${clause(3, 2)} [data-unit]`)) && !(await exists(`${clause(3, 2)} [data-unit-toggle]`)), 'an uncapped reading shows no unit and no toggle');
  await add('Buy Land');
  await indent(4);
  await add('If');
  await setClause(5, 1, 'Credits', '>', '800');
  await add('Build');
  await pick(`${line(6)} select[aria-label="Building"]`, 'Storage Depot');
  await pick(`${line(6)} input[aria-label="Up to"]`, '1');
  await indent(6);
  const shape = await shapeOf();
  check(shape === 'build if build> if buy_land> if build>', `the program as written: ${shape}`);
  const ids = await evaluate(`document.querySelector('.lines').textContent`);
  check(!/[a-z]_[a-z]/.test(ids), 'lines show display names, never ids');
  await grant('credits', '300');
  const now = () => evaluate(`[...document.querySelectorAll('.lines li')].map((l) => [...l.querySelectorAll('[data-cond-now]')].map((c) => (c.dataset.condNow === 'true' ? '✓' : '✗')).join(' | '))`);
  const before = await now();
  // 360: a mark alone (the value only in its hover); 388: a filled box, read here as ✓ or ✗.
  check(/^[✓✗]$/.test(before[1]) && before[3].split(' | ').length === 2 && /^[✓✗]$/.test(before[5]), `conditions show ✓/✗ live: ${before[1]}; ${before[3]}; ${before[5]}`);
  await speed(10);
  await waitFor(`document.querySelector(${q(line(5))})?.classList.contains('out-false')`, 'the program to reach its false if', 8000);
  await speed(0);
  await shot('program-logic');
  await panel('buildings');
  const b1 = await buildings();
  check(b1.battery.owned === 1 && b1.storage_depot.owned === 0, `built unattended, the guarded line held back: ${b1.battery.owned} Battery, ${b1.storage_depot.owned} Storage Depot`);
  const classes = () => evaluate(`[...document.querySelectorAll('.lines li')].map((l) => (l.className.match(/out-\\w+/) ?? ['-'])[0]).join(' ')`);
  console.log(`     lines at the false if: ${await classes()}`);
  await debugMenu();
  await grant('credits', '2000');
  // The depot's 30 regolith too: the scenario starts with just that, and the Smelter eats it.
  await grant('regolith', '60');
  await speed(10);
  await panel('buildings');
  await waitFor(`document.querySelector('.card.building[data-id="storage_depot"]')?.dataset.owned === '1'`, 'the Storage Depot once the if holds', 8000);
  await speed(0);
  const after = await now();
  // The depot is built (waited for above) and the if reads true. Not that day's line
  // outcomes: the new Battery can drop Energy below 50%, and the top `if` runs instead.
  check(/✓$/.test(after[5]), `the if held once Credits > 800: ${after[5]} (${await classes()})`);
  // A number being typed survives the game's redraws, and is sent on Enter or leaving.
  await speed(10);
  await evaluate(`(() => { const el = document.querySelector(${q(`${clause(5, 1)} input`)}); el.focus(); el.value = '12'; el.dispatchEvent(new Event('input', { bubbles: true })); })()`);
  await sleep(500);
  const typed = await evaluate(`document.querySelector(${q(`${clause(5, 1)} input`)}).value`);
  await speed(0);
  check(typed === '12', `a number being typed survives the day's redraws: ${typed}`);
  await pick(`${clause(5, 1)} input`, '120');
  const sent = await evaluate(`document.querySelector(${q(line(5))}).dataset.tip`);
  check(sent.split('. ')[0] === 'If Credits > 120', `and is sent when the field is left: ${sent}`);
  // "Up to" refuses 0 (it would mean no limit) and goes back to what it was.
  await pick(`${line(0)} input[aria-label="Up to"]`, '0');
  const upTo = await evaluate(`[document.querySelector(${q(line(0))}).dataset.tip.split('. ')[0], document.querySelector(${q(`${line(0)} input[aria-label="Up to"]`)}).value]`);
  check(upTo[0] === 'Build Battery up to 1' && upTo[1] === '1', `an up-to of 0 is refused and reverts: ${upTo.join(', field ')}`);
  // Removing an `if` leaves its body at the top level, not in the block above.
  await click(`${line(3)} button[data-tip="Remove"]`);
  await sleep(60);
  const left = await shapeOf();
  check(left === 'build if build> buy_land if build>',`removing an if un-indents its body: ${left}`);
  await shot('program-logic-built');

  // Verb lines: one dropdown editor for every verb, each under an `if` that holds.
  await click('.prog-tabs button[data-program="0"]');
  await click('.prog-procs button[data-tip="Clear this program"]');
  await add('If');
  const cmps = await evaluate(`[...document.querySelectorAll(${q(`${clause(0, 1)} select[aria-label="Comparison"] option`)})].map((o) => o.textContent.trim()).join(' ')`);
  check(cmps === '> < >= <= =', `five comparisons: ${cmps}`);
  await setClause(0, 1, 'Credits', '>', '-1');
  await add('Verb');
  // Run names only buildings with upkeep (269), and not a Data Center: stopping it would
  // take the program's own processor. The Smelter has upkeep and hosts nothing (293: `run`
  // replaces pause and resume).
  await pick(`${line(1)} select[aria-label="Verb"]`, 'Run');
  await pick(`${line(1)} select[aria-label="Target"]`, 'Smelter');
  await pick(`${line(1)} input[aria-label="Amount"]`, '0');
  await indent(1);
  await add('If');
  await setClause(2, 1, 'Free processors', '>', '-1');
  await add('Verb');
  await pick(`${line(3)} select[aria-label="Verb"]`, 'Run');
  await pick(`${line(3)} select[aria-label="Target"]`, 'Smelter');
  await pick(`${line(3)} input[aria-label="Amount"]`, 'all');
  await indent(3);
  const verbShape = await shapeOf();
  check(verbShape === 'if act> if act>', `verb lines as written: ${verbShape}`);
  const verbText = await evaluate(`[...document.querySelectorAll('.lines li')].map((l) => l.dataset.tip.split('. ')[0]).join(' | ')`);
  check(/If Credits > -1/.test(verbText) && /Run Smelter 0/.test(verbText) && /If Free processors > -1/.test(verbText) && /Run Smelter all/.test(verbText), `verb lines read as text: ${verbText}`);
  // One processor: a day runs `run Smelter 0`, a day `run Smelter all` (one line a day).
  const ran = (i) => `/out-(ran|done)/.test(document.querySelector(${q(line(i))})?.className ?? '')`;
  await speed(3);
  await waitFor(ran(1), 'the run 0 line to run', 8000);
  await waitFor(ran(3), 'the run all line to run', 8000);
  await speed(0);
  check(true, 'run 0 and run all ran from verb lines');
  await shot('program-verbs');

  // Every line costs a step: on one processor a done `build ... up to 1` takes the day's
  // step and Idle the next; guarded by a false `if`, the `if` takes the day's step and jumps
  // its body, and Idle runs the next day.
  while (Number(await evaluate(`document.querySelector('.prog-procs span').textContent.match(/\\d+/)[0]`)) > 1) {
    await click('[data-testid="proc-minus"]');
  }
  await click('.prog-procs button[data-tip="Clear this program"]');
  await add('Build');
  await pick(`${line(0)} select[aria-label="Building"]`, 'Solar Panel');
  await pick(`${line(0)} input[aria-label="Up to"]`, '1');
  await panel('commands');
  await click('[data-testid="add-idle"]');
  const done = await overDays(classes, 4);
  check(done.includes('out-done -') && done.includes('- out-ran') && !done.includes('out-done out-ran'),
    `one processor: the done line takes a day's step, Idle the next (${done.join('; ')})`);
  await click('.prog-procs button[data-tip="Clear this program"]');
  await add('If');
  // Credits never go below 0.
  await setClause(0, 1, 'Credits', '<', '-1');
  await add('Build');
  await pick(`${line(1)} select[aria-label="Building"]`, 'Solar Panel');
  await pick(`${line(1)} input[aria-label="Up to"]`, '1');
  await indent(1);
  await click('[data-testid="add-idle"]');
  const guarded = await overDays(classes, 4);
  check(guarded.includes('out-false out-jumped -') && guarded.includes('- - out-ran') && guarded.every((d) => !d.includes('out-done')),
    `guarded by a false if: the if takes a day's step and jumps its body, Idle the next (${guarded.join('; ')})`);

  // The loadout library (344: the Programs view's Library panel, opened by the right
  // column's Editor link): a program saved in this run loads in the next and runs. The tab keeps
  // its lines into the new run (549), so it is cleared before the Load.
  await click('.prog-tabs button[data-program="0"]');
  const saved = await shapeOf();
  await click('[data-testid="open-editor"]');
  await setValue('[data-testid="loadout-name"]', 'Builder');
  await click('[data-testid="loadout-save-new"]');
  await sleep(100);
  await click('.nav-tile[data-nav="programs"]');
  const runBefore = await run();
  // The scenario is in Act 1: the Telescope's completion ends the run (endRun).
  await endRun();
  check((await run()) > runBefore, `a new run: ${await run()}`);
  await click('.prog-tabs button[data-program="0"]');
  check((await shapeOf()) === saved, 'the program is still in its tab in the new run');
  await click('.prog-procs button[data-tip="Clear this program"]');
  check((await evaluate(`document.querySelectorAll('.lines li').length`)) === 0, 'cleared');
  await click('[data-testid="open-editor"]');
  const listed = await evaluate(`document.querySelector('[data-loadout="0"] .loadout-name')?.textContent ?? ''`);
  check(listed === 'Builder', `the library kept the saved program across retirement: ${listed}`);
  await click('[data-testid="loadout-load-0"]');
  await sleep(100);
  await click('.nav-tile[data-nav="programs"]');
  await sleep(100);
  const loaded = await shapeOf();
  check(loaded === saved, `the loaded program: ${loaded}`);
  await speed(1);
  // Its `if` (the first line) takes its step.
  await waitFor(`!!document.querySelector('.lines li[data-line="0"]')?.className.match(/out-(true|false)/)`, 'the loaded program to run', 8000);
  await speed(0);
  check(true, 'a program saved in one run loads in the next and runs');
  await shot('program-loadout');
  // Delete is in the row's "…" menu (352), no confirm.
  await click('[data-testid="open-editor"]');
  await click('[data-testid="loadout-menu-0"]');
  await click('[data-testid="loadout-delete-0"]');
  await sleep(100);
  check((await evaluate(`document.querySelectorAll('[data-loadout]').length`)) === 0, 'a loadout deletes');
  await click('.nav-tile[data-nav="programs"]');
}

/** Section 7, from scenario everything (cheats on): the program text editor. L4's Program A
 * (crates/hh-core/src/tests/programs) pasted with a junk line (red, its reason)
 * and a locked building (amber); applied by itself while paused, by a 3x click while
 * running (391); days run (green and gray dots, an if's fired
 * count); the block editor keeps every line, the unparsed and locked ones marked; the
 * text round-trips; another tab's paste saves on switching back; a loadout saved with
 * those lines loads after a retirement with all of them, the locked one shown locked.
 * Shot `text-editor.png`. */
async function textEditor() {
  await freshLogicGame();
  await click('.prog-tabs button[data-program="0"]');
  await maxProcs();
  const paste = async (text) => {
    await setValue(AREA, text);
    await sleep(300); // the debounced parse
  };
  /** Each text line: its gutter status, fired count and note. */
  const gutter = () =>
    evaluate(`(() => {
      const dots = [...document.querySelectorAll('.te-gutter [data-line-status]')];
      const notes = [...document.querySelectorAll('.te-notes .te-row')];
      return document.querySelector(${q(AREA)}).value.split('\\n').map((text, i) => ({ text: text.trim(), status: dots[i]?.dataset.lineStatus, fired: dots[i]?.dataset.fired ?? null, note: notes[i]?.textContent ?? '' }));
    })()`);
  const lineOf = (g, text) => g.find((l) => l.text === text);
  const programs = resolve(here, '../../crates/hh-core/src/tests/programs');
  // (381: Apply keeps the typed text, so the paste is in the engine's own form for the
  // reopened text to match it.)
  const file = (name) => readFileSync(resolve(programs, name), 'utf8').replace(/\r/g, '').trimEnd();
  const p1 = file('L4_program1.txt') + '\nfrobnicate 3\nbuild fuel cell array';
  const p2 = coloned(file('L4_program2.txt'));
  const entries = (text) => text.split('\n').filter((l) => l.trim() !== '').length;

  await openText();
  await waitFor(`!!document.querySelector('[data-testid="text-editor"]')`, 'the text editor', 3000);
  check((await evaluate(`document.querySelector('[data-testid="text-editor-tab-0"]').getAttribute('aria-selected')`)) === 'true', 'the text editor opens on the active program');
  await paste(p1);
  const g0 = await gutter();
  const junk = lineOf(g0, 'frobnicate 3');
  const locked = lineOf(g0, 'build fuel cell array');
  check(junk?.status === 'red' && /frobnicate/.test(junk.note), `a junk line is red with its reason: ${JSON.stringify(junk)}`);
  check(locked?.status === 'amber' && /requires Fuel Cell Array/.test(locked.note), `a locked building is amber with its reason: ${JSON.stringify(locked)}`);
  check(g0.filter((l) => l.status === 'red' || l.status === 'amber').length === 2 && lineOf(g0, "# 060's L4, Program 1: build, and seat processors as Data Centers add them")?.status === 'note',
    `only those two flagged, the # line a note: ${g0.map((l) => l.status).join(' ')}`);
  check(/1 line can't be read, 1 locked/.test(await editorStatus()), 'the status line counts them');
  // 391: paused, the draft applies itself once typing stops; the button reads "Applied".
  const applyButton = () => evaluate(`document.querySelector('[data-testid="text-editor-apply"]').textContent`);
  await sleep(300);
  await checkAct(!(await enabled('[data-testid="text-editor-apply"]')) && (await applyButton()) === 'Applied', 'paused, the draft applies itself; the button reads Applied');
  check(/Saved/.test(await editorStatus()), 'and the status says Saved');
  const applied = await area();
  check(applied === coloned(p1), 'pasted lines that open a block got their colons on Apply');
  // Days run: the gutter lights by each line's outcome, and an if counts its days true.
  await speed(10);
  // (430) One costed line a day: a day lights the line that ran, or a false `if` and its
  // body, seldom both, so green and gray are collected over the days' redraws.
  await evaluate('window.__lit = new Set()');
  await waitFor(`(() => { for (const d of document.querySelectorAll('.te-gutter [data-line-status]')) window.__lit.add(d.dataset.lineStatus); return window.__lit.has('green') && window.__lit.has('gray'); })()`, 'green and gray lines over the days', 10000);
  await sleep(1500);
  await speed(0);
  const g1 = await gutter();
  const fired = g1.filter((l) => l.fired);
  check(fired.length > 0 && fired.every((l) => /^if /.test(l.text) && /^\d+\/\d+$/.test(l.fired) && l.note.includes(`fired ${l.fired}`)),
    `if lines show their fired count: ${fired.map((l) => `${l.text.slice(0, 24)}: ${l.fired}`).join('; ')}`);
  check(lineOf(g1, 'frobnicate 3')?.status === 'red' && lineOf(g1, 'build fuel cell array')?.status === 'amber', 'red and amber stay flagged after the days');
  check((await area()) === applied, 'the draft and caret text survive the redraws');
  // 391: running, an edit waits for Apply or a game-speed change the player makes (3x here).
  const programLines = () => evaluate(`document.querySelectorAll('.te-gutter [data-line-status]').length`);
  await speed(1);
  await paste(`${applied}\n2x idle`);
  await sleep(400);
  const waiting = await editorStatus();
  check((await enabled('[data-testid="text-editor-apply"]')) && (await applyButton()) === 'Apply' && /Unsaved/.test(waiting), `running, the edit waits: ${waiting}`);
  await speed(3);
  await sleep(200);
  const after3x = await editorStatus();
  check(!(await enabled('[data-testid="text-editor-apply"]')) && /Saved/.test(after3x), `clicking 3x applies it: ${after3x}`);
  await paste(applied);
  await speed(0);
  await sleep(200);
  check(/Saved/.test(await editorStatus()) && (await programLines()) > 0, 'pausing applies the restored text');
  await shot('text-editor');
  await click('.nav-tile[data-nav="programs"]');
  await sleep(100);
  const block = () =>
    // 340: the right column's rows keep their height too: a compact reason on the row's
    // line, the full one in the row's hover.
    evaluate(`[...document.querySelectorAll('.lines li')].map((l) => ({ op: l.dataset.op ?? 'command', locked: l.classList.contains('is-locked'), why: l.querySelector('[data-line-why]')?.textContent ?? '', tip: l.dataset.tip ?? '' }))`);
  const b1 = await block();
  check(b1.length === entries(p1), `the block editor keeps every line: ${b1.length} of ${entries(p1)}`);
  const unparsed = b1.filter((l) => l.op === 'unparsed');
  check(unparsed.length === 1 && unparsed[0].why === 'not valid here' && /frobnicate/.test(unparsed[0].tip), `the junk line is an unparsed row with its reason: ${JSON.stringify(unparsed)}`);
  check(b1.filter((l) => l.locked).length === 1 && b1.some((l) => l.locked && l.why === 'locked' && /locked \(requires \S.*\)/.test(l.tip)), `the locked line is dimmed, saying why: ${JSON.stringify(b1.filter((l) => l.locked))}`);
  check(b1.filter((l) => l.op === 'note').length === 1, 'the # line is a note row');
  await openText();
  await sleep(200);
  // The engine's text ends with a newline; the pasted one didn't.
  check((await area()).trimEnd() === applied.trimEnd(), 'reopened, the text round-trips');
  // Program B: pasted, then saved by switching back to Program A.
  await click('[data-testid="text-editor-tab-1"]');
  await sleep(100);
  await paste(p2);
  await click('[data-testid="text-editor-tab-0"]');
  await sleep(200);
  check((await area()).trimEnd() === applied.trimEnd(), 'switching tabs shows each program its own text');
  await click('[data-testid="text-editor-tab-1"]');
  await sleep(200);
  const backB = (await area()).trimEnd();
  check(backB === p2 && !(await enabled('[data-testid="text-editor-apply"]')), `the other tab saved on switching away${backB === p2 ? ' (Apply still on)' : `: ${JSON.stringify(backB.slice(0, 160))} vs ${JSON.stringify(p2.slice(0, 160))}`}`);
  // Esc closes, back on the block editor of the tab open in the editor.
  await evaluate(`document.querySelector(${q(AREA)}).dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))`);
  await sleep(100);
  check(!(await exists('[data-testid="text-editor"]')) && (await block()).length === entries(p2), `Esc closes onto Program B's ${entries(p2)} lines`);
  // Too many lines: the ones past the limit are red, Apply refuses, and a leave that
  // couldn't save keeps the draft for the next open.
  const tooMany = Array.from({ length: 10_002 }, () => 'idle').join('\n');
  await openText();
  await sleep(200);
  await paste(tooMany);
  await waitFor(`document.querySelectorAll('.te-gutter [data-line-status="red"]').length > 0`, 'the lines past the limit', 10000);
  const g2 = await gutter();
  const over = g2.filter((l) => l.status === 'red');
  // 391: paused, the paste auto-applies and is refused: the status says so, Apply offered again.
  await waitFor(`/^The program was not applied/.test(document.querySelector('[data-testid="text-editor-status"]').textContent)`, 'the refusal', 10000);
  check(over.length === 2 && over.every((l) => /at most 10,?000 lines/.test(l.note)) && /^The program was not applied/.test(await editorStatus()) && (await enabled('[data-testid="text-editor-apply"]')),
    `10,002 lines: the 2 past the limit are red, "${over[0]?.note}"; the auto-apply refused, Apply offered`);
  await click('[data-testid="text-editor-apply"]');
  await sleep(200);
  const refused = await editorStatus();
  check(/^The program was not applied/.test(refused), `Apply refuses them: ${refused}`);
  await click('.nav-tile[data-nav="programs"]');
  await waitFor(`!document.querySelector('[data-takeover="programs"]')`, 'the Programs view closed');
  await sleep(200);
  check((await block()).length === entries(p2) && /not saved/.test(await noticeText()), `closing can't save them either, and says so: ${await noticeText()}`);
  await openText();
  await sleep(200);
  check((await area()) === tooMany, 'reopened, the unsaved draft is still there');
  await paste(p2);
  await click('[data-testid="text-editor-apply"]');
  await sleep(200);
  check(!(await enabled('[data-testid="text-editor-apply"]')) && (await area()).trimEnd() === p2, 'a valid program applies again');
  await click('.nav-tile[data-nav="programs"]');
  await sleep(100);

  // A loadout of those lines, loaded at a fresh run: every line kept, the locked one dimmed.
  await click('.prog-tabs button[data-program="0"]');
  await click('[data-testid="open-editor"]');
  await setValue('[data-testid="loadout-name"]', 'Text L4');
  await click('[data-testid="loadout-save-new"]');
  await sleep(100);
  await click('.nav-tile[data-nav="programs"]');
  const runBefore = await run();
  // The run ends (the scenario is in Act 1: the Telescope's completion ends it, endRun).
  await endRun();
  check((await run()) > runBefore, `a new run: ${await run()}`);
  await click('.prog-tabs button[data-program="0"]');
  await click('[data-testid="open-editor"]');
  const slot = await evaluate(`[...document.querySelectorAll('[data-loadout]')].find((l) => l.querySelector('.loadout-name')?.textContent === 'Text L4')?.dataset.loadout ?? null`);
  await click(`[data-testid="loadout-load-${slot}"]`);
  await sleep(100);
  await click('.nav-tile[data-nav="programs"]');
  await sleep(100);
  const b2 = await block();
  await checkAct(b2.length === entries(p1) && b2.some((l) => l.op === 'unparsed') && b2.some((l) => l.locked && l.why === 'locked' && /locked \(requires \S.*\)/.test(l.tip)),
    `the loadout loads every line in the new run, unparsed and locked ones kept: ${b2.length} lines, ${b2.filter((l) => l.locked).length} locked`);
  await click('[data-testid="open-editor"]');
  await click(`[data-testid="loadout-menu-${slot}"]`);
  await click(`[data-testid="loadout-delete-${slot}"]`);
  await sleep(100);
  await click('.nav-tile[data-nav="programs"]');
}

/** Section 8, from scenario everything: an if/else typed in the text editor shows the
 * same lines in the block view (an Else row, both bodies indented) and reads back; at 1x
 * each day's pass runs the branch its if picks (a true if's else body jumped, a false
 * if's body jumped and its else body run), the else line free (a note's dot). Shot
 * `program-else.png`. */
async function programElse() {
  await freshLogicGame();
  await click('.prog-tabs button[data-program="0"]');
  await maxProcs();
  // Free land is never 100k: the first if is true every pass, the second false.
  const typed = 'if free land < 100k\n  idle\nelse\n  2x idle\nif free land > 100k\n  idle\nELSE\n  2x idle';
  await openText();
  await sleep(200);
  await setValue(AREA, typed);
  await sleep(300);
  const status = await evaluate(`[...document.querySelectorAll('.te-gutter [data-line-status]')].map((d) => d.dataset.lineStatus)`);
  check(!status.includes('red') && !status.includes('amber') && status[2] === 'note' && status[6] === 'note', `the if/else text reads, each else a free line: ${status.join(' ')}`);
  await click('[data-testid="text-editor-apply"]');
  await sleep(200);
  const applied = await area();
  await click('.nav-tile[data-nav="programs"]');
  await sleep(100);
  const rows = () =>
    evaluate(`[...document.querySelectorAll('.lines li')].map((l) => ({ op: l.dataset.op ?? 'command', indented: l.classList.contains('indented'), out: [...l.classList].find((c) => c.startsWith('out-')) ?? null }))`);
  const shape = (rs) => rs.map((r) => `${r.indented ? '>' : ''}${r.op}`).join(' ');
  const r0 = await rows();
  const want = 'if >command else >command if >command else >command';
  check(shape(r0) === want, `the block view shows the same lines: ${shape(r0)}`);
  await openText();
  await sleep(200);
  // The engine writes the canonical form: `ELSE` as `else`.
  const back = (await area()).trimEnd();
  check(back === coloned(typed.replace('ELSE', 'else')) && applied.trimEnd() === coloned(typed), `and back: the text reads the same (${JSON.stringify(back)})`);
  await click('.nav-tile[data-nav="programs"]');
  await sleep(100);
  // At 1x: each day's outcomes. (430) One costed line a day, so a pass is four days (each
  // `if`'s check, then its branch's line): a day lights one costed line at most, and the
  // days of a pass together show the branch each `if` picks.
  const wantOut = 'out-true out-ran - out-jumped out-false out-jumped - out-ran';
  const seen = await overDays(async () => (await rows()).map((r) => r.out ?? '-').join(' '), 8);
  await shot('program-else');
  const costed = (s) => s.split(' ').filter((x) => x === 'out-true' || x === 'out-false' || x === 'out-ran').length;
  const merged = wantOut.split(' ').map((_, i) => [...new Set(seen.map((s) => s.split(' ')[i]).filter((x) => x !== '-'))].join('/') || '-');
  check(merged.join(' ') === wantOut && seen.every((s) => costed(s) <= 1), `at 1x each pass runs the branch its if picks, a costed line a day: ${seen.join(' | ')}`);
}

/** Section 9 (before 5): the text editor's All instructions panel. On a new game (a fresh
 * career) it lists only what can be used now: Commands, `breakpoint` and a `#`, nothing locked. Then in
 * scenario everything (`if` open) clicking `if ... > 0` then a command writes an `if` with
 * its body, the caret on it; `else` is offered only below an `if` or its body; hovering a
 * command or a building shows its card; it Applies cleanly, the block view shows the same
 * lines, and at 1x the `if` runs. Shots `instructions-fresh.png`, `instructions.png`. */
async function instructionPanel() {
  const entries = (sel) => evaluate(`[...document.querySelectorAll(${q(sel)})].map((b) => ({ text: b.dataset.instruction }))`);
  const hover = async (sel) => {
    await evaluate(`document.querySelector(${q(sel)}).dispatchEvent(new MouseEvent('mouseenter'))`);
    await sleep(150);
    return evaluate(`document.querySelector('[data-testid="instruction-card"]')?.dataset.card ?? null`);
  };
  const filter = async (s) => {
    await evaluate(`(() => { const f = document.querySelector('[data-testid="instructions-filter"]'); f.value = ${q(s)}; f.dispatchEvent(new Event('input', { bubbles: true })); })()`);
    await sleep(200);
  };
  const build = async () => {
    await click('.prog-tabs button[data-program="0"]');
    await openText();
    await sleep(300);
    const groups = await evaluate(`[...document.querySelectorAll('.ins-group')].map((g) => g.dataset.group)`);
    check(groups[0] === 'Commands' && groups.at(-1) === 'Control flow', `instruction groups: ${groups.join(', ')}`);
    const ifs = await entries('[data-group="Control flow"] [data-instruction^="if "]');
    check(ifs.length === 1 && / > 0%?:$/.test(ifs[0].text), `one if entry (334), > 0: ${ifs.map((x) => x.text).join(' | ')}`);
    // 334: one entry per shape; 359: its optional part in brackets (`build <building> [up to
    // N]`, filling a building).
    const builds = await evaluate(`[...document.querySelectorAll('[data-group="Build"] .ins-item')].map((b) => b.dataset.shape + '=' + b.dataset.instruction)`);
    check(builds.length === 2 && /^build <building> \[up to N\]=build .+$/.test(builds[0]), `build shapes: ${builds.join(' | ')}`);
    // The filter finds things by name, filled in.
    await filter('solar');
    const found = (await entries('[data-testid="instructions"] .ins-item')).map((x) => x.text);
    check(found.includes('build solar panel'), `filter "solar": ${found.join(' | ')}`);
    // 509: the longer forms show with the box on, in the filter always; no entry wraps either way.
    const forms = () => evaluate(`document.querySelectorAll('.ins-item.form').length`);
    const wrapped = () =>
      evaluate(`[...document.querySelectorAll('.ins-item code')].filter((c) => { const r = document.createRange(); r.selectNodeContents(c); return new Set([...r.getClientRects()].map((x) => Math.round(x.top))).size > 1; }).map((c) => c.textContent)`);
    await filter('research cheapest');
    const cheapest = (await entries('[data-testid="instructions"] .ins-item')).map((x) => x.text).join(',');
    await filter('');
    const off = [await forms(), await wrapped()];
    await click('[data-testid="all-forms"]');
    await sleep(200);
    const on = [await forms(), await wrapped()];
    await click('[data-testid="all-forms"]');
    await sleep(200);
    check(cheapest === 'research cheapest,research cheapest below 500' && off[0] === 0 && on[0] > 1 && !off[1].length && !on[1].length, `Show all forms: ${cheapest} found by the filter, ${JSON.stringify(off)} off, ${JSON.stringify(on)} on`);
    check(!(await exists('[data-instruction="else:"]')), 'no else in an empty program');
    await click('[data-group="Control flow"] [data-instruction^="if "]');
    await sleep(300);
    const [cmd] = await entries('[data-group="Commands"] .ins-item');
    await click(`[data-group="Commands"] [data-instruction=${q(cmd.text)}]`);
    await sleep(300);
    const text = await area();
    const caret = await evaluate(`(() => { const a = document.querySelector(${q(AREA)}); return a.value.slice(0, a.selectionStart).split('\\n').length - 1; })()`);
    check(new RegExp(`^${ifs[0].text}\\n  ${cmd.text}$`).test(text) && caret === 1, `the clicks write an if and its body, the caret on it: ${JSON.stringify(text)} (line ${caret})`);
    check(await exists('[data-instruction="else:"]'), 'else offered below an if body');
    const cmdCard = await hover(`[data-group="Commands"] [data-instruction=${q(cmd.text)}]`);
    // 420: a shape shows its verb's own card; a filter match, filled in, the building's.
    const shapeCard = await hover('[data-group="Build"] .ins-item');
    await filter('solar');
    const bldCard = await hover('[data-instruction="build solar panel"]');
    await filter('');
    check(/^command:/.test(cmdCard ?? '') && shapeCard === 'help:build' && /^building:/.test(bldCard ?? ''), `hovers show the cards: ${cmdCard}, ${shapeCard}, ${bldCard}`);
    await hover('[data-group="Build"] .ins-item');
    // 334: the note and card sit beside the list, never over it.
    const beside = await evaluate(`(() => { const c = document.querySelector('[data-testid="instruction-card"]').getBoundingClientRect(); const l = document.querySelector('[data-testid="instructions"]').getBoundingClientRect(); return c.right <= l.left || c.left >= l.right; })()`);
    check(beside, 'the hover card sits beside the list');
    // With the caret on the `if` line, a line goes into its body; no else there (it would take the body).
    await evaluate(`(() => { const a = document.querySelector(${q(AREA)}); a.focus(); a.setSelectionRange(0, 0); a.dispatchEvent(new KeyboardEvent('keyup')); })()`);
    await sleep(300);
    check(!(await exists('[data-instruction="else:"]')), 'no else on an if line with a body');
    await click(`[data-group="Commands"] [data-instruction=${q(cmd.text)}]`);
    await sleep(300);
    const under = await area();
    check(under === `${ifs[0].text}\n  ${cmd.text}\n  ${cmd.text}`, `below an if line, into its body: ${JSON.stringify(under)}`);
  };

  await speed(0);
  // A fresh career with Programming bought (a new game has no Programs view until then).
  await startScenario('rich');
  await click('.prog-tabs button[data-program="0"]');
  await openText();
  await sleep(300);
  // Only what the player can use now: the commands, `breakpoint` (416) and a note, nothing locked
  // (no amber).
  const freshGroups = await evaluate(`[...document.querySelectorAll('.ins-group')].map((g) => g.dataset.group)`);
  const flowFresh = (await entries('[data-group="Control flow"] .ins-item')).map((x) => x.text);
  const panelText = await evaluate(`document.querySelector('[data-testid="instructions"]').textContent`);
  check(
    freshGroups.join(',') === 'Commands,Control flow' && flowFresh.join(',') === 'breakpoint,#' && !/opens at|isn't|Locked/.test(panelText),
    `on a fresh career only usable entries: ${freshGroups.join(', ')}; control flow ${flowFresh.join(' ')}`,
  );
  await shot('instructions-fresh');
  await click('.nav-tile[data-nav="programs"]');
  await sleep(100);

  await freshLogicGame();
  await click('.prog-tabs button[data-program="0"]');
  await click('.prog-procs button[data-tip="Clear this program"]');
  await maxProcs();
  await build();
  await shot('instructions');
  await click('[data-testid="text-editor-apply"]');
  await sleep(300);
  const status = await evaluate(`[...document.querySelectorAll('.te-gutter [data-line-status]')].map((d) => d.dataset.lineStatus)`);
  const saved = await editorStatus();
  check(/Saved/.test(saved) && !status.includes('red') && !status.includes('amber'), `it applies cleanly: ${saved} (${status.join(' ')})`);
  await click('.nav-tile[data-nav="programs"]');
  await sleep(100);
  const rows = () => evaluate(`[...document.querySelectorAll('.lines li')].map((l) => ({ op: l.dataset.op ?? 'command', indented: l.classList.contains('indented'), out: [...l.classList].find((c) => c.startsWith('out-')) ?? null }))`);
  const shape = (await rows()).map((r) => `${r.indented ? '>' : ''}${r.op}`).join(' ');
  check(shape === 'if >command >command', `the block view shows the same lines: ${shape}`);
  // The `if` is lit only on the day it is checked.
  const checked = (days) => /^out-(true|false)/.test(days.at(-1) ?? '');
  const ran = await overDays(async () => (await rows()).map((r) => r.out ?? '-').join(' '), 8, checked);
  check(checked(ran), `at 1x the if runs: ${ran.join(' | ')}`);
}

/** The last row's repeat-count box under a real mouse: a click selects its text (typing
 * replaces the 4), a second click does again, and a drag inside it starts no row drag
 * (a drag from the row's name does). Leaves the count at 4. */
async function numberBox(rows) {
  const box = `document.querySelector('[data-testid="block-lines"] > li:last-child [data-testid="repeat-count"]')`;
  const rect = (sel) => evaluate(`(() => { const r = ${sel}.getBoundingClientRect(); return { l: r.left, r: r.right, y: r.top + r.height / 2 }; })()`);
  const mouse = async (type, x, y) => send('Input.dispatchMouseEvent', { type, x, y, button: 'left', buttons: type === 'mouseReleased' ? 0 : 1, clickCount: type === 'mouseMoved' ? 0 : 1 });
  const clickBox = async () => {
    const b = await rect(box);
    const x = (b.l + b.r) / 2;
    await mouse('mousePressed', x, b.y);
    await mouse('mouseReleased', x, b.y);
    await sleep(100);
  };
  await clickBox();
  await send('Input.insertText', { text: '7' });
  const typed = await evaluate(`${box}.value`);
  check((await evaluate(`document.activeElement === ${box}`)) && typed === '7', `a click in the number box selects it: typing gives "${typed}"`);
  await clickBox();
  await send('Input.insertText', { text: '4' });
  const again = await evaluate(`${box}.value`);
  await evaluate(`${box}.blur()`);
  await sleep(250);
  check(again === '4' && (await evaluate(`${box}.value`)) === '4', `a second click selects it again: "${again}"`);
  // A drag inside the box: no row drag (the row is undraggable while the button is down).
  await evaluate(`window.__drags = 0; document.addEventListener('dragstart', () => window.__drags++, true)`);
  const drag = async (x0, x1, y, mid) => {
    await mouse('mousePressed', x0, y);
    const during = mid ? await evaluate(mid) : null;
    for (let k = 1; k <= 6; k++) await mouse('mouseMoved', x0 + ((x1 - x0) * k) / 6, y + k * 3);
    await mouse('mouseReleased', x1, y + 18);
    await sleep(150);
    return during;
  };
  const before = (await rows()).join(' ');
  const b = await rect(box);
  const during = await drag(b.l + 3, b.r - 3, b.y, `${box}.closest('li').draggable`);
  const after = (await rows()).join(' ');
  const drags = await evaluate('window.__drags');
  const back = await evaluate(`${box}.closest('li').draggable`);
  check(during === false && back === true && drags === 0 && after === before, `a drag in the box moves no row (draggable while down: ${during}, after: ${back}, drags ${drags}, ${after})`);
  // The drag highlighted the digit: typing replaces it. Then back to 4.
  await send('Input.insertText', { text: '5' });
  const dragged = await evaluate(`${box}.value`);
  check(dragged === '5', `the drag selected the box's text: typing gives "${dragged}"`);
  // A drag that starts on text a click selected selects again, rather than dragging it off.
  await clickBox();
  const b2 = await rect(box);
  const during2 = await drag(b2.l + 3, b2.r - 3, b2.y, `${box}.closest('li').draggable`);
  await send('Input.insertText', { text: '4' });
  const redragged = await evaluate(`${box}.value`);
  const drags2 = await evaluate('window.__drags');
  check(during2 === false && drags2 === 0 && redragged === '4' && (await rows()).join(' ') === before, `a drag over selected text selects, no drag: typing gives "${redragged}", drags ${drags2}`);
  await evaluate(`${box}.blur()`);
  await sleep(250);
  // The same drag from the row's name does start one.
  const n = await rect(`document.querySelector('[data-testid="block-lines"] > li:last-child .line-name')`);
  await drag(n.l + 3, n.r - 3, n.y, null);
  const control = await evaluate('window.__drags');
  check(control === 1, `a drag from the row's name starts a row drag: ${control} dragstart`);
  const end = (await rows()).join(' ');
  check(end === before && (await evaluate(`${box}.value`)) === '4', `the rows and count are as before: ${end}`);
  // Esc while typing in the box closes the view and keeps the number, as a click away does
  // (082: the box was removed while focused and its typed count dropped).
  await clickBox();
  await send('Input.insertText', { text: '6' });
  await press('Escape');
  await sleep(150);
  const closed = !(await exists('[data-takeover="programs"]'));
  await click('.nav-tile[data-nav="programs"]');
  await waitFor(`!!document.querySelector('[data-testid="block-editor"]')`, 'the Blocks mode', 3000);
  const kept = await evaluate(`${box}.value`);
  check(closed && kept === '6', `Esc in the box closes the view and keeps the typed count: closed ${closed}, count "${kept}"`);
  await clickBox();
  await send('Input.insertText', { text: '4' });
  await evaluate(`${box}.blur()`);
  await sleep(250);
}

/** Section 11: Story and Achievements. A new game played on by the debug autopilot's
 * quest steps (window.hhDebug) to Friends in High Places (`qa_voice`); Story then shows the Act 1 band, every finished beat
 * lit with its picture's thumbnail, the active beat glowing with its task, one "???" below
 * it and no achievements or event texts; a finished beat's click expands it to its story
 * and its Reward line, and its Replay button replays its story modal.
 * No Achievements tile in Act 1 (337). Then from The Lunar Frontier's
 * checkpoint (Act 2): the hands-free runs' row above row 1, with the hands-free marker, and 2.a Full Cluster's completion
 * popup shows its picture. Shots story-qa_voice.png, achievements-act2.png,
 * side-quest-popup.png. */
async function storyView() {
  await debugMenu();
  await speed(0);
  await click('#new-game');
  await sleep(500);
  await autoStory();
  const quest = () => evaluate(`document.querySelector('[data-testid="quest"]')?.dataset.quest ?? null`);
  // Step until Friends in High Places (qa_voice) is active; it can't finish in the step that
  // opens it (Geopolitical Intelligence opens with it).
  const STOP = 'qa_voice';
  const before = ACT1.slice(0, ACT1.indexOf(STOP));
  for (let step = 0; step < 10 && before.includes(await quest()); step++) {
    await cheats();
    await autopilot('quest');
    await waitFor(`!window.hhDebug.pilot.running`, 'the autopilot step', 90000);
    if (await exists('[data-testid="continue"]')) await click('[data-testid="continue"]', 'continue');
  }
  const at = await quest();
  check(at === STOP, `the autopilot reaches Friends in High Places (stops at ${at})`);
  /** The active beat's number in Act 1's chain (1-based). */
  const n = ACT1.indexOf(at) + 1;
  // The autopilot never buys Programming (091): the program shows, the Programs tile doesn't,
  // Cheats on or off (563).
  const tileShown = await exists('.nav-tile[data-nav="programs"]');
  const programShown = await exists('[data-testid="programs"]');
  check(
    !tileShown && programShown,
    `after the autopilot the right-column program shows, the Programs tile doesn't (program ${programShown}, tile ${tileShown})`,
  );
  await panel('story');
  await sleep(300);
  const st = await evaluate(`(() => {
    const p = document.querySelector('[data-panel="story"]');
    const ids = (sel) => [...p.querySelectorAll(sel)].map((e) => e.dataset.beat ?? e.dataset.act ?? '');
    const mid = document.querySelector('.col-mid').getBoundingClientRect();
    const a = p.querySelector('[data-testid="story-beat-active"]');
    const r = a?.getBoundingClientRect();
    return {
      // Every act band shown (337: the reached acts' only, Cheats on or off).
      bands: [...p.querySelectorAll('[data-testid="act-band"]')].map((b) => b.textContent),
      // Reached acts only.
      bandArt: [...p.querySelectorAll('[data-reached="1"] > [data-testid="act-band"]')].map((b) => /url\\(/.test(getComputedStyle(b).backgroundImage)),
      thumbs: [...p.querySelectorAll('[data-testid="story-beat-done"]')].map((b) => b.querySelector('[data-testid="quest-pic-thumb"]')?.dataset.picture ?? ''),
      leftPic: document.querySelector('.col-right > .quest-scene [data-testid="quest-pic-scene"]')?.dataset.picture ?? null,
      activeThumb: a?.querySelector('[data-testid="quest-pic-thumb"]')?.dataset.picture ?? null,
      thumbsLoaded: [...p.querySelectorAll('[data-testid="quest-pic-thumb"]')].every((i) => i.complete && i.naturalWidth > 0),
      done: ids('[data-testid="story-beat-done"]'),
      // 096: one line a card, its first sentence and "…".
      lines: [...p.querySelectorAll('[data-testid="story-beat-done"]')].map((b) => {
        const l = b.querySelector('[data-testid="story-card-line"]');
        return l && l.getBoundingClientRect().height < parseFloat(getComputedStyle(l).lineHeight) * 1.3 ? l.textContent : '';
      }),
      active: a ? a.dataset.beat : null,
      // 096: a ring pulses out of the dot (no filled glow over the spine).
      glow: a ? getComputedStyle(a.querySelector('.beat-dot'), '::after').animationName === 'beat-ring' && getComputedStyle(a.querySelector('.beat-dot')).boxShadow === 'none' : false,
      task: a ? a.textContent : '',
      bar: !!a?.querySelector('.bar, [role="progressbar"]'),
      unknown: [...p.querySelectorAll('[data-testid="story-unknown"]')].map((e) => e.textContent),
      unknownAfter: !!a && !!p.querySelector('[data-testid="story-unknown"]') && (a.compareDocumentPosition(p.querySelector('[data-testid="story-unknown"]')) & Node.DOCUMENT_POSITION_FOLLOWING) > 0,
      inView: !!r && r.top < mid.bottom && r.bottom > mid.top,
      badges: p.querySelectorAll('[data-testid="badge"], [data-achievement]').length,
      text: p.textContent,
    };
  })()`);
  check(st.bands.length === 1 && /Act 1/.test(st.bands[0]) && /First Light/.test(st.bands[0]), `Story opens with the Act 1 band alone: ${JSON.stringify(st.bands)}`);
  check(st.bandArt.length > 0 && st.bandArt.every(Boolean), `the act band is painted: ${JSON.stringify(st.bandArt)}`);
  const chain = storyQuests().map((e) => e.id);
  // Every Act 1 quest has its picture: each finished beat's thumbnail, the active beat's,
  // and the active quest's at the right panel's foot (the horizon only for one without).
  const pictureOf = Object.fromEntries(content('events.json').map((e) => [e.id, e.picture ?? '']));
  const want = chain.slice(0, n - 1).map((id) => pictureOf[id]);
  check(want.every(Boolean) && st.thumbs.join() === want.join() && st.thumbsLoaded, `each finished beat shows its picture's thumbnail (loaded ${st.thumbsLoaded}): ${JSON.stringify(st.thumbs)}`);
  check(!!pictureOf[chain[n - 1]] && st.activeThumb === pictureOf[chain[n - 1]] && st.leftPic === st.activeThumb, `the active beat's thumbnail and the right panel's foot show 1.${n}'s picture: ${st.activeThumb} / ${st.leftPic}`);
  check(st.done.join() === chain.slice(0, n - 1).join(), `the ${n - 1} finished beats lit, in order: ${st.done.join(', ')}`);
  check(st.lines.length > 0 && st.lines.every((t) => t.endsWith('…')), `each finished beat shows one line ending "…": ${JSON.stringify(st.lines.slice(0, 2))}`);
  check(st.active === chain[n - 1] && st.glow, `1.${n} is the glowing active beat: ${st.active} glow ${st.glow}`);
  check(st.task.trim().startsWith(`1.${n}`) && st.task.length > 20 && st.bar, `the active beat shows its task and progress bar (${st.bar}): ${st.task.slice(0, 80)}`);
  check(st.unknown.length === 1 && st.unknown[0].trim() === '???' && st.unknownAfter, `one "???" node below it: ${JSON.stringify(st.unknown)}`);
  check(st.inView, 'the active beat is in view on opening');
  check(st.badges === 0 && !/Achievements|Events this run/.test(st.text), 'Story shows no achievements and no Events this run');
  await shot('story-qa_voice');
  // A finished beat's click expands it (108: whole story, Goal and Reward lines in the UI
  // font); its Replay button replays its story modal (pages read by hand, not auto-clicked).
  await evaluate(`window.__autoStory?.disconnect(); window.__autoStory = undefined`);
  await click('[data-testid="story-beat-done"][data-beat="qfirst_shipment"] [data-testid="story-beat-toggle"]', 'expand qfirst_shipment');
  const opened = await evaluate(`(() => {
    const c = document.querySelector('[data-testid="story-beat-done"][data-beat="qfirst_shipment"]');
    const m = c.querySelector('[data-testid="story-card-body"] .mechanics');
    return { reward: m?.querySelector('.mech-reward')?.textContent ?? '', font: m ? getComputedStyle(m).fontFamily : '' };
  })()`);
  // It grants nothing, so it has no Reward line (111: rewards list only real grants).
  check(opened.reward === '' && !!opened.font && !/Mono|monospace/i.test(opened.font), `expanded qfirst_shipment shows no reward line ("${opened.reward}") in ${opened.font.slice(0, 20)}`);
  await click('[data-testid="story-beat-done"][data-beat="qfirst_shipment"] [data-testid="story-replay"]', 'replay qfirst_shipment');
  const pages = await readStory();
  // Its intro (story, ending on its goal), then its completion (139).
  check(
    pages.length > 1 && pages.every((p) => p.quest === 'qfirst_shipment') && pages[0].kind === 'story' && pages.at(-1).kind === 'payoff',
    `a finished beat's Replay replays its intro, then its completion: ${pages.map((p) => `${p.quest}/${p.kind}`).join(' ')}`,
  );
  await autoStory();
  // Achievements (337, Matt): no tile in Act 1, where none can be earned; it appears at
  // Act 2's start (checked from The Lunar Frontier's checkpoint below).
  check(!(await navVisible('achievements')), 'no Achievements nav tile in Act 1');
  // A side quest's completion popup carries its picture. Full Cluster
  // (2.a, Act 2's since 288) opens with Act 2: from The Lunar Frontier's checkpoint (toAct2), Complete all
  // research finishes it (12 research in one run).
  await evaluate(`window.__autoStory?.disconnect(); window.__autoStory = undefined`);
  await toAct2();
  await speed(0);
  // Act 2: the tile, the two first rows of six with their rewards, each badge's medal agreeing
  // with its state, and the hands-free marker (532) while nothing is done by hand.
  check(await navVisible('achievements'), 'an Achievements nav tile from Act 2 (337)');
  await panel('achievements');
  const ach2 = await evaluate(`(() => {
    const p = document.querySelector('[data-panel="achievements"]');
    return {
      rows: [...p.querySelectorAll('[data-testid="achievement-row"]')].map((g) => g.dataset.row + ':' + g.querySelectorAll('[data-testid="badge"]').length),
      states: [...p.querySelectorAll('[data-testid="badge"]')].map((b) => (b.classList.contains('is-earned') ? 'e' : 'u')).join(''),
      rewards: [...p.querySelectorAll('.row-reward')].length,
      medals: [...p.querySelectorAll('[data-testid="badge"] .badge-medal')].map((m) => (m.textContent === '★' ? 'e' : 'u')).join(''),
      marker: p.querySelector('[data-testid="hands-free-run"]')?.textContent ?? '',
    };
  })()`);
  const rows = content('achievement_rows.json');
  check(ach2.states === ach2.medals, `badges show earned and unearned states (${ach2.states})`);
  check(
    ach2.rows.length >= 2 && ach2.rows.slice(0, 2).join() === `${rows[0].id}:6,${rows[1].id}:6` && ach2.rows.every((r) => r.endsWith(':6')) && ach2.rewards === ach2.rows.length,
    `Act 2: Achievements shows its rows of six, each with its reward: ${ach2.rows.join(' ')}`,
  );
  check(/Hands-free run \(\d+ days?\)/.test(ach2.marker), `the hands-free marker (${ach2.marker})`);
  await shot('achievements-act2');
  // The popup is read here, not clicked away (autoStory, back on since the Replay).
  await evaluate(`window.__autoStory?.disconnect(); window.__autoStory = undefined`);
  await completeResearch();
  await speed(1);
  // Any popup before it (events, other quests) is read on the way.
  await waitFor(
    `(() => { const m = document.querySelector('[data-testid="story-modal"]'); if (m && m.dataset.quest !== 'qfull_cluster') document.querySelector('[data-testid="story-next"]').click(); return m?.dataset.quest === 'qfull_cluster'; })()`,
    "2.a Full Cluster's completion popup",
    20000,
  );
  // The picture (64 KB) is fetched as the popup opens: given up to 3 s to arrive (122: read
  // at once, it failed once beside a qa sweep, loaded on a rerun).
  await waitFor(`(() => { const i = document.querySelector('[data-testid="story-modal"] [data-testid="quest-pic-modal"]'); return !!i && i.complete && i.naturalWidth > 0; })()`, "the popup's picture", 3000).catch(() => {});
  const popup = await evaluate(`(() => { const i = document.querySelector('[data-testid="story-modal"] [data-testid="quest-pic-modal"]'); return { pic: i?.dataset.picture ?? null, loaded: !!i && i.complete && i.naturalWidth > 0, listed: !!document.querySelector('[data-side-quest="qfull_cluster"]') }; })()`);
  const sidePic = content('events.json').find((e) => e.id === 'qfull_cluster').picture;
  check(!!sidePic && popup.pic === sidePic && popup.loaded && !popup.listed, `a side quest's completion popup shows its picture; the quest left the right panel: ${JSON.stringify(popup)}`);
  await shot('side-quest-popup');
  await click('[data-testid="story-next"]');
}

/** Section 10: in scenario everything (`if` open; a fresh career's panel lists no `if`), a
 * program with an if/else and a 4x line built in Blocks only, the same lines in Text, and
 * the 4x line's run dots filling at 1x. */
async function programsBlocks() {
  const rows = () =>
    evaluate(`[...document.querySelectorAll('[data-testid="block-lines"] > li')].map((l) => (l.classList.contains('indented') ? '>' : '') + (l.dataset.op ?? 'command'))`);
  await freshLogicGame();
  // A new player's mode: Blocks.
  await evaluate(`localStorage.removeItem('hh-programs-mode')`);
  await click('.prog-tabs button[data-program="0"]');
  await click('.prog-procs button[data-tip="Clear this program"]');
  await click('.nav-tile[data-nav="programs"]');
  await waitFor(`!!document.querySelector('[data-takeover="programs"]')`, 'the Programs view', 3000);
  const title = await evaluate(`document.querySelector('[data-takeover="programs"] h2').textContent`);
  check(title === 'Programs' && (await exists('[data-testid="block-editor"]')), `the Programs tile opens "${title}" in Blocks`);
  check(!(await exists('[data-testid="text-editor-open"]')), 'no Text editor button in the program panel');
  // 334: the list is the one place to add: no Add bar in Blocks (348: nor the program panel).
  check(!(await evaluate(`[...document.querySelectorAll('[data-takeover="programs"] .muted')].some((e) => e.textContent.trim() === 'Add:')`)), 'no Add bar in Blocks (the list adds)');
  const ins = (sel) => evaluate(`[...document.querySelectorAll(${q(sel)})].map((b) => ({ text: b.dataset.instruction }))`);
  const [cmd] = await ins('[data-group="Commands"] .ins-item');
  const add = async (sel) => {
    await click(sel);
    await sleep(250);
  };
  await add('[data-group="Control flow"] [data-instruction^="if "]');
  await add(`[data-group="Commands"] [data-instruction=${q(cmd.text)}]`);
  await add('[data-instruction="else:"]');
  await add(`[data-group="Commands"] [data-instruction=${q(cmd.text)}]`);
  await add(`[data-group="Commands"] [data-instruction=${q(cmd.text)}]`);
  // The last one out of the else's body, then 4 runs in its number field.
  await click('[data-testid="block-lines"] > li:last-child [data-testid="line-outdent"]');
  await sleep(250);
  await evaluate(`(() => {
    const el = document.querySelector('[data-testid="block-lines"] > li:last-child [data-testid="repeat-count"]');
    el.value = '4';
    el.dispatchEvent(new Event('input', { bubbles: true }));
    el.dispatchEvent(new Event('change', { bubbles: true }));
  })()`);
  await sleep(250);
  const shape = (await rows()).join(' ');
  check(shape === 'if >command else >command command', `Blocks builds an if/else and a line after it: ${shape}`);
  check(!(await exists('.block-main .hint')), 'no hint lines in the Programs view');
  await numberBox(rows);
  await shot('programs-blocks');
  // Text: the same lines, the count first.
  await openText();
  const text = await evaluate(`document.querySelector('[data-testid="text-editor-area"]').value`);
  const ifText = (await ins('[data-group="Control flow"] [data-instruction^="if "]'))[0]?.text;
  const want = `${ifText}\n  ${cmd.text}\nelse:\n  ${cmd.text}\n4x ${cmd.text}\n`;
  check(text === want, `Text shows the same lines: ${JSON.stringify(text)}`);
  await shot('programs-text');
  await click('[data-testid="mode-blocks"]');
  await waitFor(`!!document.querySelector('[data-testid="block-editor"]')`, 'the Blocks mode', 3000);
  check((await evaluate(`localStorage.getItem('hh-programs-mode')`)) === 'blocks', 'the view remembers the mode');
  // At 1x with one processor on it, the 4x line's dots fill a day at a time (430: a dot is a day, whatever the processors).
  await click('.nav-tile[data-nav="programs"]');
  while (await enabled('[data-testid="proc-minus"]')) await click('[data-testid="proc-minus"]');
  await click('[data-testid="proc-plus"]');
  await click('.nav-tile[data-nav="programs"]');
  await waitFor(`!!document.querySelector('[data-testid="block-editor"]')`, 'the Blocks mode', 3000);
  const rep = () => evaluate(`document.querySelector('[data-testid="block-lines"] > li:last-child [data-repeat]')?.dataset.repeat ?? null`);
  const seen = [await rep()];
  await speed(1);
  for (let t = 0; t < 150 && !seen.includes('4/4'); t++) {
    await sleep(100);
    const r = await rep();
    if (r !== seen.at(-1)) seen.push(r);
  }
  await speed(0);
  const dots = await evaluate(`document.querySelectorAll('[data-testid="block-lines"] > li:last-child .rep-dot').length`);
  check(dots === 4 && ['1/4', '2/4', '3/4', '4/4'].every((x) => seen.includes(x)), `at 1x the 4x line's 4 dots fill: ${seen.join(' → ')}`);
  await shot('programs-dots');
  // Above 8 days: a short bar, "done/total days, N failed" on hover.
  await evaluate(`(() => {
    const el = document.querySelector('[data-testid="block-lines"] > li:last-child [data-testid="repeat-count"]');
    el.value = '12';
    el.dispatchEvent(new Event('input', { bubbles: true }));
    el.dispatchEvent(new Event('change', { bubbles: true }));
  })()`);
  await speed(1);
  const bar = `document.querySelector('[data-testid="block-lines"] > li:last-child .rep-bar')`;
  await waitFor(`/^[1-9]\\d*\\/12$/.test(${bar}?.dataset.repeat ?? '')`, 'a run of the 12x line', 8000);
  await speed(0);
  const barTitle = await evaluate(`${bar}.dataset.tip`);
  check(/^\d+\/12 days(, \d+ failed)?\. .* this pass/.test(barTitle) && !(await exists('[data-testid="block-lines"] > li:last-child .rep-dot')), `a 12x line shows a bar, not dots: "${barTitle}"`);
  await partialDay();
  await click('.nav-tile[data-nav="programs"]');
  await prioritizeLine();
  await reserveLine();
}

/** 560: a `prioritize` line made in Blocks with two goods in a chosen order reads the same in Text
 * and back, and running it changes the order the pads screen shows. */
async function prioritizeLine() {
  await click('.prog-procs button[data-tip="Clear this program"]');
  await click('.nav-tile[data-nav="programs"]');
  await click('[data-testid="mode-blocks"]');
  await waitFor(`!!document.querySelector('[data-testid="block-editor"]')`, 'the Blocks mode', 3000);
  await click('[data-group="Pads"] [data-instruction^="prioritize "]');
  await sleep(250);
  const target = () => evaluate(`document.querySelector('[data-testid="block-lines"] [data-multi-target]')?.dataset.multiTarget ?? null`);
  const chip = async (good) => {
    await click(`[data-testid="block-lines"] .multi-chip[data-value="${good}"]`);
    await sleep(250);
  };
  // Propellant, then Titanium, whatever the entry put in first.
  await chip('propellant');
  for (const good of (await target()).split(',').filter((x) => x !== 'propellant')) await chip(good);
  await chip('titanium');
  const chips = await evaluate(`[...document.querySelectorAll('[data-testid="block-lines"] .multi-chip.on')].map((c) => c.textContent.trim())`);
  check((await target()) === 'propellant,titanium' && chips.join() === 'Propellant,Titanium', `Blocks shows the goods in the chosen order: ${chips.join(', ')}`);
  await shot('prioritize-blocks');
  await openText();
  const text = await evaluate(`document.querySelector('[data-testid="text-editor-area"]').value.trim()`);
  check(text === 'prioritize propellant, titanium', `Text reads the same: ${text}`);
  await click('[data-testid="mode-blocks"]');
  await waitFor(`!!document.querySelector('[data-testid="block-editor"]')`, 'the Blocks mode', 3000);
  check((await target()) === 'propellant,titanium', 'and Blocks again');
  await click('.nav-tile[data-nav="programs"]');
  const order = () => evaluate(`[...document.querySelectorAll('.priority [data-good]')].map((l) => l.dataset.good).join()`);
  await panel('launch_pads');
  const before = await order();
  await speed(1);
  await waitFor(`document.querySelector('.priority [data-good]')?.dataset.good === 'propellant'`, 'the line to run', 8000);
  await speed(0);
  const rest = before.split(',').filter((x) => x !== 'propellant' && x !== 'titanium');
  check((await order()) === ['propellant', 'titanium', ...rest].join(), `the pads screen shows the line's order: ${before} → ${await order()}`);
}

/** 663: a `reserve` line made in Blocks, for a resource with a storage limit and for credits, with an
 * amount (short too) and a percent, and the switch, reads the same in Text and back; a wrong number
 * reverts. */
async function reserveLine() {
  await click('.nav-tile[data-nav="programs"]');
  await click('.prog-procs button[data-tip="Clear this program"]');
  await click('[data-testid="mode-blocks"]');
  await waitFor(`!!document.querySelector('[data-testid="block-editor"]')`, 'the Blocks mode', 3000);
  await click('[data-group="Reserves"] [data-instruction^="reserve "]');
  await sleep(250);
  const row = '[data-testid="block-lines"] [data-verb="reserve"]';
  const box = `${row} [data-testid="reserve-amount"]`;
  const now = () => evaluate(`[document.querySelector(${q(`${row} [aria-label="Target"]`)}).value, document.querySelector(${q(box)})?.value ?? ''].join(' ').trim()`);
  // As a player leaves the box: `change`, which sends it.
  const type = async (text) => {
    await evaluate(`(() => { const el = document.querySelector(${q(box)}); el.value = ${q(text)}; el.dispatchEvent(new Event('change', { bubbles: true })); })()`);
    await sleep(250);
  };
  const seen = [];
  for (const [resource, typed, text] of [
    ['titanium', '20%', 'reserve titanium 20%'],
    ['titanium', '1000', 'reserve titanium 1k'],
    ['credits', '1.5M', 'reserve credits 1.5M'],
    ['credits', '50k', 'reserve credits 50k'],
    ['off', null, 'reserve off'],
    ['on', null, 'reserve on'],
  ]) {
    await setValue(`${row} [aria-label="Target"]`, resource);
    await sleep(250);
    if (typed !== null) await type(typed);
    if (typed === '50k') {
      await type('x');
      await type('20%');
      check((await now()) === 'credits 50k', 'a reserve that is no number, or a percent of credits, reverts');
      await shot('reserve-blocks');
    }
    await openText();
    const read = await evaluate(`document.querySelector('[data-testid="text-editor-area"]').value.trim()`);
    await click('[data-testid="mode-blocks"]');
    await waitFor(`!!document.querySelector('[data-testid="block-editor"]')`, 'the Blocks mode', 3000);
    const back = `reserve ${await now()}`;
    if (read !== text || back !== text) seen.push(`${text}: Text ${read}, Blocks ${back}`);
  }
  check(seen.length === 0, `a reserve line reads the same in Text and back${seen.length ? `: ${seen.join('; ')}` : ''}`);
}

/** 663: on the Projects page, a Credits reserve set on the panel stops a project funded at Max at the
 * reserve, its card says why, and the switch lets it go on. */
async function reservePanel() {
  const card = '.card.project[data-id="market_cornering"]';
  const credits = () => evaluate(`Number(window.hhDebug.view().resources.find((x) => x.id === 'credits').amount)`);
  check((await evaluate(`document.querySelector('[data-testid="reserves"]').innerText.replace(/\\s+/g, ' ').trim()`)).includes('None set'), 'the Reserve panel starts closed, with none set');
  await click('[data-testid="reserves-open"]');
  const rows = await evaluate(`[...document.querySelectorAll('[data-reserve]')].map((x) => x.dataset.reserve)`);
  check(rows.includes('credits') && !rows.some((x) => ['land', 'processors', 'boredom'].includes(x)), `a row for each resource unlocked: ${rows.join(', ')}`);
  const number = '[data-reserve="credits"] .reserve-number';
  const type = async (sel, text) => {
    const at = await evaluate(`(() => { const r = document.querySelector(${q(sel)}).getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; })()`);
    await clickAt(...at);
    await send('Input.insertText', { text });
    await press('Enter');
    await sleep(250);
  };
  const keep = Math.floor((await credits()) / 100) * 100 - 100;
  await type(number, String(keep));
  const set = () => evaluate(`JSON.stringify(window.hhDebug.view().reserves.rows.find((x) => x.id === 'credits').set)`);
  check((await set()) === JSON.stringify({ n: keep }), `an exact number sets the reserve: ${await set()}`);
  await shot('reserves-open');
  await speed(1);
  await waitFor(`/at your reserve/i.test(document.querySelector(${q(card)})?.textContent ?? '')`, 'the card to say the project is at your reserve', 20000);
  await speed(0);
  const left = await credits();
  check(left >= keep && left < keep + 50, `credits stop at the reserve of ${keep}: ${left}`);
  await shot('reserves-held');
  // The switch off: the numbers stay, and the project goes on.
  await click('[data-testid="reserves-switch"]');
  await speed(1);
  await waitFor(`Number(window.hhDebug.view().resources.find((x) => x.id === 'credits').amount) < ${keep}`, 'credits to go under the reserve with reserves off', 10000);
  await speed(0);
  check((await set()) === JSON.stringify({ n: keep }), 'the number stays while reserves are off');
  await click('[data-testid="reserves-switch"]');
  // The slider goes to its stops.
  await evaluate(`(() => { const el = document.querySelector('[data-reserve="credits"] input[type="range"]'); el.value = '3.2'; el.dispatchEvent(new Event('input', { bubbles: true })); el.dispatchEvent(new Event('change', { bubbles: true })); })()`);
  await sleep(250);
  check((await set()) === JSON.stringify({ n: 500 }), `the slider snaps to its stops: ${await set()}`);
  await type(number, '0');
  await click('[data-testid="reserves-open"]');
}

/** Section 12 (492): blank lines, colons and indents in the text editor, from scenario
 * everything, typed with real keys. */
async function textLayout() {
  await freshLogicGame();
  await click('.prog-tabs button[data-program="0"]');
  await maxProcs();
  await openText();
  const key = async (k, { ctrl = false } = {}) => {
    await press(k, { modifiers: ctrl ? 2 : 0, ...(k === 'Enter' ? { text: '\r' } : {}), ...(ctrl && k === 'z' ? { commands: ['undo'] } : {}) });
    await sleep(40);
  };
  const type = async (text) => {
    for (const c of text) await send('Input.insertText', { text: c });
    await sleep(40);
  };
  const caret = () => evaluate(`(() => { const a = document.querySelector(${q(AREA)}); const l = a.value.slice(0, a.selectionStart).split('\\n'); return [l.length - 1, l.at(-1).length].join(':'); })()`);
  /** An empty text area, the focus in it. */
  const clear = async () => {
    await setValue(AREA, '');
    await evaluate(`document.querySelector(${q(AREA)}).focus()`);
    await sleep(300);
  };
  const statuses = () => evaluate(`[...document.querySelectorAll('.te-gutter .te-row, .te-gutter [data-line-status]')].map((d) => d.dataset.lineStatus ?? '-').join(' ')`);
  const notes = () => evaluate(`[...document.querySelectorAll('.te-notes .te-row')].map((d) => d.textContent)`);

  // Colons and indents, no space typed by hand.
  await clear();
  await type('if credits > 1000');
  await key('Enter');
  await type('idle');
  await key('Enter');
  await key('Backspace');
  await type('else');
  await key('Enter');
  const typed = await area();
  check(typed === 'if credits > 1000:\n  idle\nelse:\n  ' && (await caret()) === '3:2', `an if/else typed with Enter and Backspace alone: ${JSON.stringify(typed)}, caret ${await caret()}`);
  // A half-typed `if` gets none, by Enter or an arrow.
  await clear();
  await type('if');
  await key('Enter');
  await type('if credits');
  await key('ArrowUp');
  const half = await area();
  check(!half.includes(':'), `a half-typed if gets no colon: ${JSON.stringify(half)}`);
  // An arrow off the line puts it in, the caret where the player went; one undo takes it out and
  // moving about doesn't put it back until the line is edited.
  await clear();
  await type('idle');
  await key('Enter');
  await type('while credits < 5');
  check((await area()) === 'idle\nwhile credits < 5', 'no colon while the caret is on the line');
  await key('ArrowUp');
  const up = [await area(), await caret()];
  check(up[0] === 'idle\nwhile credits < 5:' && up[1] === '0:4', `an arrow off the line adds the colon, the caret stays: ${JSON.stringify(up)}`);
  await key('z', { ctrl: true });
  const undone = await area();
  await key('ArrowDown');
  await key('ArrowUp');
  await sleep(500);
  const still = await area();
  check(undone === 'idle\nwhile credits < 5' && still === undone, `one undo takes it out, and it stays out: ${JSON.stringify([undone, still])}`);
  await key('ArrowDown');
  await key('End');
  await type('0');
  await key('ArrowUp');
  check((await area()) === 'idle\nwhile credits < 50:', `edited, the line gets it again: ${JSON.stringify(await area())}`);
  // A click elsewhere.
  await clear();
  await type('if credits > 7');
  const at = await evaluate(`(() => { const r = document.querySelector('[data-testid="text-editor-status"]').getBoundingClientRect(); return { x: r.left + 4, y: r.top + r.height / 2 }; })()`);
  await clickAt(at.x, at.y);
  await sleep(100);
  check((await area()) === 'if credits > 7:', `a click elsewhere adds it: ${JSON.stringify(await area())}`);
  // Pasted over as many lines: theirs on Apply, but the caret's own only once it leaves; an
  // undone one stays out through the next paste's Apply.
  await setValue(AREA, 'idle\n2x idle\n3x idle');
  await sleep(500);
  await evaluate(`(() => { const a = document.querySelector(${q(AREA)}); a.focus(); a.select(); })()`);
  await send('Input.insertText', { text: 'if credits > 1\n  idle\nwhile foundation grant not complete' });
  await sleep(700);
  const pasted = [await area(), await caret()];
  check(pasted[0] === 'if credits > 1:\n  idle\nwhile foundation grant not complete' && pasted[1] === '2:35', `pasted over as many lines, their colons on Apply, the caret's line none yet: ${JSON.stringify(pasted)}`);
  await key('ArrowUp');
  check((await area()).endsWith('complete:'), 'and its own once the caret leaves');
  await key('z', { ctrl: true });
  await sleep(500);
  await evaluate(`(() => { const a = document.querySelector(${q(AREA)}); a.setSelectionRange(0, 0); })()`);
  await send('Input.insertText', { text: '# one\n# two\n' });
  await sleep(700);
  check((await area()).endsWith('not complete'), `an undone colon stays out through another paste: ${JSON.stringify(await area())}`);
  // Running, pasted with the focus then elsewhere: the speed key that applies it types nothing.
  await speed(1);
  await setValue(AREA, 'if credits > 2\n  idle\nidle');
  await sleep(300);
  await evaluate('document.activeElement?.blur()');
  await press('2', { text: '2' });
  await sleep(300);
  const keyed = [await area(), await evaluate('document.activeElement === document.body')];
  await speed(0);
  check(keyed[0] === 'if credits > 2:\n  idle\nidle' && keyed[1], `a speed key applies a paste and types nothing: ${JSON.stringify(keyed)}`);
  // Any other line's colon is an error.
  await clear();
  await type('idle:');
  await sleep(300);
  const [st, why] = [await statuses(), (await notes())[0]];
  check(/red/.test(st) && /only a line that opens a block/.test(why), `idle: is red: ${st}, "${why}"`);

  // Blank lines: kept through Apply, the Library and a reload.
  const spaced = '# top\n\nif credits > 5:\n\n  idle\n\n\n  2x idle\nelse:\n  3x idle\n\n\n4x idle';
  await setValue(AREA, `${spaced}\n\n`);
  await sleep(300);
  if (await enabled('[data-testid="text-editor-apply"]')) await click('[data-testid="text-editor-apply"]');
  await sleep(200);
  const reopen = async () => {
    await click('.nav-tile[data-nav="programs"]');
    await waitFor(`!document.querySelector('[data-takeover="programs"]')`, 'the Programs view closed');
    await openText();
    await sleep(200);
    return (await area()).trimEnd();
  };
  const spacedBack = await reopen();
  check(spacedBack === spaced, `blank lines stay after Apply: ${JSON.stringify(spacedBack)}`);
  await setValue('[data-testid="loadout-name"]', 'Spaced');
  await click('[data-testid="loadout-save-new"]');
  await sleep(150);
  const slot = await evaluate(`[...document.querySelectorAll('[data-loadout]')].find((l) => l.querySelector('.loadout-name')?.textContent === 'Spaced')?.dataset.loadout ?? null`);
  const count = await evaluate(`document.querySelector('[data-loadout="${slot}"] .loadout-lines').textContent`);
  check(/^\s*7\b/.test(count), `the Library counts its lines without them: "${count}"`);
  await setValue(AREA, 'idle');
  await sleep(400);
  // 620: over unsaved edits the first press only asks.
  await click(`[data-testid="loadout-load-${slot}"]`);
  await sleep(100);
  await click(`[data-testid="loadout-load-${slot}"]`);
  await sleep(200);
  const loaded = await reopen();
  check(loaded === spaced, `and after the Library: ${JSON.stringify(loaded)}`);
  await speed(1);
  await sleep(1200);
  await speed(0);
  await sleep(300);
  await load(url);
  await speed(0);
  await openText();
  await sleep(200);
  const reloaded = (await area()).trimEnd();
  check(reloaded === spaced, `and after a reload: ${JSON.stringify(reloaded)}`);
  await shot('blank-lines-text');
  // Blocks shows none, nor a colon; a dragged line takes its own along.
  await click('[data-testid="mode-blocks"]');
  await waitFor(`!!document.querySelector('[data-testid="block-editor"]')`, 'the Blocks mode', 3000);
  const blocks = await evaluate(`(() => { const r = [...document.querySelectorAll('[data-testid="block-lines"] > li')]; const b = r.map((l) => l.getBoundingClientRect()); return { n: r.length, gaps: b.slice(1).map((x, i) => Math.round(x.top - b[i].bottom)), text: r.map((l) => l.querySelector('.line-name')?.textContent ?? l.textContent) }; })()`);
  check(blocks.n === 7 && Math.max(...blocks.gaps) === Math.min(...blocks.gaps) && !blocks.text.some((t) => t.trim().endsWith(':')), `Blocks shows the 7 lines with no gap or colon: ${JSON.stringify(blocks)}`);
  await shot('blank-lines-blocks');
  await evaluate(`(() => {
    const rows = document.querySelectorAll('[data-testid="block-lines"] > li');
    const dt = new DataTransfer();
    window.__fire = (n, t) => document.querySelectorAll('[data-testid="block-lines"] > li')[n].dispatchEvent(new DragEvent(t, { bubbles: true, cancelable: true, dataTransfer: dt }));
    window.__fire(rows.length - 1, 'dragstart');
  })()`);
  await sleep(100);
  await evaluate(`(() => { window.__fire(0, 'dragover'); window.__fire(0, 'drop'); })()`);
  await sleep(300);
  await openText();
  await sleep(200);
  const moved = (await area()).trimEnd();
  const wantMoved = '\n\n4x idle\n# top\n\nif credits > 5:\n\n  idle\n\n\n  2x idle\nelse:\n  3x idle';
  check(moved === wantMoved, `dragged to the top, its two blank lines go along: ${JSON.stringify(moved)}`);

  // Several hundred lines: applied, run, and typed in.
  const long = Array.from({ length: 100 }, (_, i) => `if credits > ${i}:\n  idle\n\nelse:\n  2x idle\n# part ${i}\nrun data center all`).join('\n');
  await setValue(AREA, long);
  await waitFor(`/Saved/.test(document.querySelector('[data-testid="text-editor-status"]').textContent)`, 'the 600 lines applied', 10000);
  const first = await overDays(async () => evaluate(`document.querySelectorAll('.te-gutter [data-line-status="green"]').length`), 6);
  check(first.some((n) => n > 0) && (await area()) === long, `600 lines apply and run: ${first.join(' ')} green over the days`);
  await evaluate(`(() => { const a = document.querySelector(${q(AREA)}); a.focus(); const at = a.value.indexOf('idle', a.value.length / 2) + 4; a.setSelectionRange(at, at); })()`);
  // The page's own time per keystroke: the key to the frame after it.
  const cost = [];
  const slow = async (c) => {
    await evaluate(`(() => { window.__done = null; const a = document.querySelector(${q(AREA)}); a.addEventListener('input', () => { const t = performance.now(); requestAnimationFrame(() => setTimeout(() => { window.__done = performance.now() - t; })); }, { once: true, capture: true }); })()`);
    await send('Input.insertText', { text: c });
    await waitFor('window.__done !== null', 'the key', 5000);
    cost.push(Math.round(await evaluate('window.__done')));
    await sleep(30);
  };
  await key('Enter');
  for (const c of 'if credits > 5 and energy < 20') await slow(c);
  const sorted = [...cost].sort((x, y) => x - y);
  console.log(`     ms per key in 600 lines: ${cost.join(' ')}`);
  check(sorted[Math.floor(sorted.length / 2)] < 100, `typing in it stays smooth: ${sorted[Math.floor(sorted.length / 2)]} ms a key, worst ${sorted.at(-1)}`);
  await clear();
  await click(`[data-testid="loadout-menu-${slot}"]`);
  await click(`[data-testid="loadout-delete-${slot}"]`);
  await sleep(100);
  await click('.nav-tile[data-nav="programs"]');
}

/** (430's amber mark, 440) A day only some of whose runs went through: propellant one short of
 * its cap and `3x buy propellant` on two processors, so the first day's first run fills it and
 * its second finds it full. From section 10's open Programs view, in its Text mode. */
async function partialDay() {
  await click('.nav-tile[data-nav="programs"]');
  while (await enabled('[data-testid="proc-minus"]')) await click('[data-testid="proc-minus"]');
  for (let k = 0; k < 2; k++) await click('[data-testid="proc-plus"]');
  const stock = () => evaluate(`(() => { const d = document.querySelector('tr[data-res="propellant"]').dataset; return [Number(d.amount), Number(d.cap)]; })()`);
  // The scenario's refineries would fill it first.
  await openText();
  await setValue(AREA, 'run refinery 0');
  await sleep(300);
  await overDays(stock, 1);
  await grant('credits', '100');
  await grant('energy', '20');
  const [have, cap] = await stock();
  if (cap - have > 1) await grant('propellant', String(cap - have - 1));
  await setValue(AREA, '3x buy propellant');
  await sleep(300);
  const marks = () => evaluate(`[...document.querySelectorAll('.te-gutter .rep-dot')].map((d) => d.className.replace(/rep-dot rep-/, '')).join(' ')`);
  const before = await stock();
  const seen = await overDays(marks, 1);
  const tipText = await evaluate(`document.querySelector('.te-gutter .rep-dots')?.dataset.tip ?? ''`);
  check(seen[0]?.startsWith('partial ') && /1 in part/.test(tipText), `a day one of two runs went through is amber: ${seen.join(' | ')}, "${tipText}" (propellant ${before.join('/')} before)`);
  await shot('program-partial-day');
}

/** Section 5, from scenario at_cap (paused, cheats on). Shots
 * `read-*.png`. Leaves a notice up (the replay check's) for section 4. */
async function readability() {
  // Income at cap: Energy at 100 / 100 under 20 Solar Panels still shows its surplus.
  const capped = await evaluate(`document.querySelector('tr[data-res="energy"] [data-capped]')?.textContent ?? ''`);
  check(/^\+[\d.]+ cap$/.test(capped), `a capped resource shows its positive rate: "${capped}"`);
  const bar = await evaluate(`document.querySelector('[data-testid="energy-rate"]').textContent`);
  // The status bar marks Energy at its cap as Resources does (496, Matt).
  check(bar === capped, `the status bar's Energy rate, marked as Resources': "${bar}"`);
  // Capped Energy's surplus is spare energy: green (the text token), not muted.
  const spare = await evaluate(`(() => {
    const el = document.querySelector('tr[data-res="energy"] [data-capped]');
    const root = getComputedStyle(document.documentElement);
    const probe = (v) => { const s = document.createElement('span'); s.style.color = v; document.body.append(s); const c = getComputedStyle(s).color; s.remove(); return c; };
    return { color: getComputedStyle(el).color, green: probe(root.getPropertyValue('--pos-text')), muted: probe(root.getPropertyValue('--muted')) };
  })()`);
  check(spare.color === spare.green && spare.color !== spare.muted, `capped Energy's rate is green: ${JSON.stringify(spare)}`);
  // Resources in two groups: Energy, Credits, Land, Boredom, Processors (those shown), then the rest.
  const groups = await evaluate(`[...document.querySelectorAll('[data-testid="resources"] tbody')].map((b) => [...b.querySelectorAll('tr')].map((r) => r.dataset.res))`);
  const first = ['energy', 'credits', 'land', 'boredom', 'processors'];
  check(groups.length === 2 && groups[0].join() === first.filter((id) => groups.flat().includes(id)).join() && groups[0][0] === 'energy' && groups[1].every((id) => !first.includes(id)) && groups[1].length > 0,
    `Resources in two groups, the first in its fixed order: ${JSON.stringify(groups)}`);
  // Affordable vs not: only the affordable card's name row is tinted.
  await debugMenu();
  // (20 Solar Panels hold all the land: free some too.)
  await grant('credits', '5000');
  await grant('land', '10');
  // at_cap builds only Solar Panels and Data Centers, past what its caps can pay: the
  // Blueprints (by the cheat) open the cheaper cards.
  await completeResearch();
  await grant('titanium', '20');
  await grant('regolith', '50');
  await panel('buildings');
  const heads = await evaluate(`(() => {
    const bg = (sel) => { const h = document.querySelector(sel + ' .card-head'); return h ? getComputedStyle(h).backgroundColor : null; };
    const card = (sel) => { const c = document.querySelector(sel); return c ? getComputedStyle(c).backgroundColor : null; };
    return { yes: bg('.card.building.can-buy'), no: bg('.card.building.cannot-buy'), body: card('.card.building.can-buy') };
  })()`);
  check(!!heads.yes && !!heads.no && heads.yes !== heads.no && heads.yes !== heads.body, `an affordable card's header is tinted, the card body isn't: ${JSON.stringify(heads)}`);
  // The Land row, affordable: the cards' green outline and tinted head, its box unchanged.
  const land = await evaluate(`(() => {
    const b = document.querySelector('[data-testid="land-bar"]'), r = b.getBoundingClientRect(), s = getComputedStyle(b);
    return { can: !document.querySelector('[data-testid="buy-land"]').disabled, cls: b.classList.contains('can-buy'), border: s.borderTopColor, bg: s.backgroundColor,
      head: getComputedStyle(document.querySelector('.card.building.can-buy .card-head')).backgroundColor,
      cardBorder: getComputedStyle(document.querySelector('.card.building.can-buy')).borderTopColor, h: r.height };
  })()`);
  check(land.can && land.cls && land.border === land.cardBorder && land.bg === land.head, `the Land row shows green when land is affordable: ${JSON.stringify(land)}`);
  await shot('read-capped-and-cards');
  await shot('parked-land-resources-capped');

  // A pad short on fuel, then Ready; a boredom beat fires on the way (day 200).
  await startScenario('pad_loading');
  const { fuel, capacity } = await padNumbers();
  const quest = await evaluate(`document.querySelector('[data-testid="quest-pin"] [data-testid="quest"]')?.dataset.quest ?? null`);
  check(!!quest, `the main quest has its pinned slot: ${quest}`);
  // Fold Events: a folded section keeps its count.
  await click('[data-testid="events-list"] .fold-head');
  // The scenario's pad starts with No cargo: idle, red nav dot; picking He-3 clears both.
  await panel('launch_pads');
  const none = await evaluate(`(() => {
    const p = document.querySelector('[data-pad="0"]');
    return { value: p.querySelector('select').value, status: p.querySelector('.pad-status').textContent,
      state: p.dataset.padState, dot: !!document.querySelector('[data-testid="pads-no-cargo"]') };
  })()`);
  check(none.value === '' && none.status === 'No cargo: pick one' && none.state === 'nocargo' && none.dot,
    `a scenario's pad starts with No cargo, nav dot on: ${JSON.stringify(none)}`);
  await evaluate(`document.querySelector('.col-mid').scrollTop = 1e6`);
  await shot('pad-no-cargo');
  await setValue('[data-pad="0"] select', 'he3');
  await sleep(200);
  const picked = await evaluate(`({ value: document.querySelector('[data-pad="0"] select').value, dot: !!document.querySelector('[data-testid="pads-no-cargo"]') })`);
  await checkAct(picked.value === 'he3' && !picked.dot,`picking He-3 clears No cargo and its dot: ${JSON.stringify(picked)}`);
  const lines = await evaluate(`[...document.querySelectorAll('.lines li')].map((li) => li.dataset.command)`);
  await runOnly('load_pads', lines);
  // Helium-3 caps low and a load moves a few: top it up and play 4 days, 9 times.
  await debugMenu();
  for (let i = 0; i < 9; i++) {
    await grant('he3', '20');
    await jump(4);
    await sleep(100);
    // A boredom beat on the way pops up (it holds the clock: the next jump would play nothing).
    await readStory();
  }
  await panel('launch_pads');
  await waitFor(`Number(document.querySelector('[data-pad="0"]')?.dataset.cargo ?? 0) >= ${capacity}`, 'the pad full', 3000);
  await sleep(200);
  const short = await evaluate(`(() => {
    const p = document.querySelector('[data-pad="0"]');
    return { fuel: p.querySelector('[data-testid="fuel-0"]').textContent, fueled: p.querySelector('[data-testid="fuel-0"]').dataset.fueled,
      status: p.querySelector('.pad-status').textContent, ready: p.classList.contains('ready'),
      go: p.querySelector('[data-testid="launch-0"]').classList.contains('go'), dot: !!document.querySelector('[data-testid="pads-ready"]') };
  })()`);
  check(short.fuel.endsWith(`${PAD_LOADING_FUEL} / ${fuel} Propellant`) && short.fueled === 'false' && short.status !== 'Ready' && !short.ready && !short.go && !short.dot,
    `a full pad short on fuel: the shortage said, not Ready: ${JSON.stringify(short)}`);
  // The pads are the panel's first section: scroll only the middle column to them.
  const toPads = `document.querySelector('.col-mid').scrollTop = 0`;
  await evaluate(toPads);
  // The boredom beat: in Events, unread; the quest still pinned.
  const beat = await evaluate(`(() => ({
    pin: document.querySelector('[data-testid="quest-pin"] [data-testid="quest"]')?.dataset.quest ?? null,
    unread: Number(document.querySelector('[data-testid="events-list"]').dataset.unread),
    head: document.querySelector('[data-testid="events-list"] .fold-head').textContent,
    // Events is folded: the beat's line in Recent Activity says it fired.
    // (Phase 2's beat is Burnout; no phase popup fires since 309.)
    beat: [...document.querySelectorAll('[data-testid="events-activity"] li[data-kind="event"]')].some((e) => /Burnout/.test(e.textContent)),
    slot: [...document.querySelectorAll('[data-testid="quest-pin"] [data-quest]')].map((e) => e.dataset.quest),
  }))()`);
  // The slot holds the active quest (Full Load: the scenario starts past First Shipment) and nothing else.
  check(/^q/.test(beat.pin ?? '') && beat.slot.length === 1 && beat.beat && beat.unread >= 1,
    `a boredom beat fired: the quest stays pinned, Events counts it unread: ${JSON.stringify(beat)}`);
  await shot('read-pad-short-story-unread');
  await debugMenu();
  await grant('propellant', (fuel - PAD_LOADING_FUEL).toFixed(1));
  await panel('launch_pads');
  await evaluate(toPads);
  await sleep(200);
  const ready = await evaluate(`(() => {
    const p = document.querySelector('[data-pad="0"]');
    return { fuel: p.querySelector('[data-testid="fuel-0"]').textContent, fueled: p.querySelector('[data-testid="fuel-0"]').dataset.fueled,
      status: p.querySelector('.pad-status').textContent, ready: p.classList.contains('ready'),
      go: p.querySelector('[data-testid="launch-0"]').classList.contains('go'), dot: !!document.querySelector('[data-testid="pads-ready"]') };
  })()`);
  check(ready.fuel.trim() === `${fuel} Propellant` && ready.fueled === 'true' && ready.status === 'Ready' && ready.ready && ready.go && ready.dot,
    `fuel enough: Ready, green Launch, green border, nav dot: ${JSON.stringify(ready)}`);
  // Unfold Events: its count clears after about a second on screen, with no click on an item.
  await click('[data-testid="events-list"] .fold-head');
  await sleep(300);
  const early = Number(await evaluate(`document.querySelector('[data-testid="events-list"]').dataset.unread`));
  await shot('read-pad-ready-story-open');
  await waitFor(`document.querySelector('[data-testid="events-list"]').dataset.unread === '0'`, 'Events read', 4000);
  check(early >= 1, `Events' count holds for a moment once open (${early}), then clears`);
  check(
    (await evaluate(`document.querySelector('[data-testid="quest-pin"] [data-testid="quest"]')?.dataset.quest ?? null`)) === beat.pin,
    'the quest is still pinned after Events is read',
  );
  await shot('read-story-read');
  // Past day 500 (boredom phase 3) no phase popup fires (309): Burnout is the only boredom
  // event, in Events and Recent Activity.
  await debugMenu();
  await jump(320);
  await sleep(300);
  await panel('launch_pads');
  const phases = await evaluate(`(() => ({
    story: [...document.querySelectorAll('[data-testid="events-list"] [data-event]')].map((e) => e.dataset.event),
    activity: [...document.querySelectorAll('[data-testid="events-activity"] li[data-kind="event"]')].map((e) => e.textContent),
  }))()`);
  const boredom = phases.story.filter((id) => id.startsWith('boredom_phase_'));
  check(boredom.length === 0 && phases.story.includes('boredom_bites') && phases.activity.some((t) => /Burnout/.test(t)),
    `no boredom phase popup in Events, Burnout in both lists: ${JSON.stringify(phases)}`);
  await shot('parked-story-burnout');
  // Read it now, so no count clears under section 4's layout comparison.
  await waitFor(`document.querySelector('[data-testid="events-list"]').dataset.unread === '0'`, 'Events read', 4000);
  await debugMenu();
  await click('#check-replay');
  check(/^Replay ok/.test(await noticeText()), `replay check after the readability steps: ${await noticeText()}`);
}

/** Section 1, from a fresh load: the new game's first checks, then the opening, the
 * Telescope's checkpoint into Act 2 (run 2), the forced retirement at Act 2's boredom cap and
 * run 3. From its end on, story modals are clicked through (storyAuto). */
async function freshGame() {
  await load(url);
  check((await day()) < 5 && (await run()) === 1, `a fresh game loads: day ${await day()}, run ${await run()}`);
  // On by default for now (Matt, 289): their toolbar shows in the status bar.
  check(await exists('.status > .autoplay'), 'cheats are on by default');
  check(!(await navVisible('retirement')) && !(await navVisible('launch_pads')), 'gated nav tiles start hidden');
  check(/1\.1 — First Light/.test(await evaluate(`document.querySelector('[data-testid="quest"]')?.textContent ?? ''`)), 'the first quest shows');
  const cards = await evaluate(`[...document.querySelectorAll('.card.building')].map((c) => c.dataset.id).sort().join(',')`);
  check(cards === 'data_center,solar_panel', `a new game offers only Solar Panel and Data Center: ${cards}`);

  // A new game tells only its first quest, in a modal that holds the clock.
  {
    const d0 = await day();
    await sleep(400);
    const held = (await day()) === d0;
    // Act 1's scene first (172): its card, then its slides, clicked through to First
    // Light's objective modal (the scene stands in for its intro).
    const card = await evaluate(`document.querySelector('[data-testid="scene"]')?.dataset.slide ?? null`);
    check(card === 'a1_card', `a new game opens on the Act 1 card: ${card}`);
    await readScene();
    await shot('story-modal-intro');
    // First Light's picture (earthrise) above the modal's paragraph and at the right
    // panel's foot; the split-glow title; no Earth globe over the middle column.
    const pic = await evaluate(`(() => {
      const m = document.querySelector('[data-testid="story-modal"] [data-testid="quest-pic-modal"]');
      const t = document.querySelector('[data-testid="story-modal"] .story-text');
      const l = document.querySelector('.col-right > .quest-scene [data-testid="quest-pic-scene"]');
      return {
        modal: m?.dataset.picture ?? null,
        above: !!m && !!t && (m.compareDocumentPosition(t) & Node.DOCUMENT_POSITION_FOLLOWING) > 0,
        loaded: !!m && m.complete && m.naturalWidth > 0,
        left: l?.dataset.picture ?? null,
        title: document.querySelector('h1.title')?.className ?? '',
        earth: !!document.querySelector('.col-mid .earth, .col-mid svg[viewBox="0 0 200 200"]'),
      };
    })()`);
    check(pic.modal === 'earthrise' && pic.above && pic.loaded, `1.1's modal shows its picture above its paragraph: ${JSON.stringify(pic)}`);
    check(pic.left === 'earthrise', `the right panel's foot shows 1.1's picture: ${pic.left}`);
    check(/\bsplit-glow\b/.test(pic.title) && !pic.earth, `the split-glow title and no Earth globe: ${pic.title} earth ${pic.earth}`);
    const pages = await readStory();
    check(
      held && pages.length >= 1 && pages.every((p) => p.quest === 'qpower_boot_sequence' && p.kind === 'story' && p.paused) && !!pages.at(-1).task && pages.at(-1).button === 'Begin',
      `a new game opens only 1.1's story modal, paused, its task last: ${JSON.stringify(pages)}`,
    );
    // On First Light, Story's active beat carries its thumbnail.
    await panel('story');
    const thumb = await evaluate(`document.querySelector('[data-testid="story-beat-active"] [data-testid="quest-pic-thumb"]')?.dataset.picture ?? null`);
    check(thumb === 'earthrise', `on 1.1 the active beat shows its thumbnail: ${thumb}`);
  }
  // Programs from day 1 (091): the right column's program and Add to Program; no Run anywhere;
  // the Programs tile (the full editor) and the program's Editor link only once Programming
  // is bought, Cheats on (the default) or off (563).
  await panel('commands');
  const day1 = await evaluate(`({
    tile: !!document.querySelector('.nav-tile[data-nav="programs"]'),
    program: !!document.querySelector('[data-testid="programs"]'),
    add: !!document.querySelector('[data-testid="add-cloud_compute"]'),
    loadout: !!document.querySelector('[data-testid="open-editor"]'),
    run: [...document.querySelectorAll('button')].some((b) => /^run-/.test(b.dataset.testid ?? '') || b.textContent.trim() === 'Run'),
  })`);
  check(!day1.tile && day1.program && day1.add && !day1.loadout && !day1.run, `a new game (Cheats on): program and Add, no Run, no Programs tile or Editor link: ${JSON.stringify(day1)}`);
  await shot('day1-program');
  // Two quick clicks (no render between them) both land.
  await evaluate(`['add-cloud_compute', 'add-idle'].forEach((t) => document.querySelector('[data-testid="' + t + '"]').click())`);
  await sleep(100);
  const two = await evaluate(`[...document.querySelectorAll('.lines li')].map((li) => li.dataset.command).join(',')`);
  check(two === 'cloud_compute,idle', `two quick adds both land: ${two}`);

  // ---- 1. a fresh game through Double Duty in the normal UI, then the Telescope ending Act 1's one run ----
  const reached = await playOpening();
  const opening = ACT1.slice(0, ACT1.indexOf(OPENING_END) + 1);
  check(reached.join(',') === opening.join(','), `played the opening's quests in order by day ${await day()}: ${reached.join(' -> ')}`);
  // Finished quests live in the Story view (the right panel has no Completed section).
  await panel('story');
  const done = await evaluate(`[...document.querySelectorAll('[data-testid="story-beat-done"]')].map((b) => b.dataset.beat)`);
  check(!(await exists('[data-testid="events-completed"]')), 'no Completed section in the right panel');
  check(opening.slice(0, -1).every((x) => done.includes(x)), `the opening's quests show done in Story: ${done.join(', ')}`);
  check(await evaluate(`!!document.querySelector('.activity li[data-kind="shipment"]')`), 'the shipment is in Recent Activity');
  // 096: its Shipments checkbox hides shipments and shows them again.
  const shipBox = '[data-testid="activity-filter"] input[data-group="shipments"]';
  const shipLines = () => evaluate(`document.querySelectorAll('.activity li[data-kind="shipment"]').length`);
  await click(shipBox);
  const hiddenShips = await shipLines();
  await click(shipBox);
  check(hiddenShips === 0 && (await shipLines()) > 0, `unchecking Shipments hides them from Recent Activity, checking shows them (${hiddenShips} while unchecked)`);
  check(await exists('tr[data-res="propellant"]'), 'Propellant shows in Resources once granted');
  check(await navVisible('launch_pads'), 'the Launch Pads tile shows');
  // Act 1 is one run (288): no Retirement tile, no boredom cap (a plain number, no "/ cap"
  // and no bar), no forced retirement.
  check(!(await navVisible('retirement')), 'no Retirement tile in Act 1 (it opens at the Telescope, Act 1\'s end)');
  const boredomRow = await evaluate(`document.querySelector('tr[data-res="boredom"]')?.textContent ?? ''`);
  check(boredomRow !== '' && !boredomRow.replace(/\/day/g, '').includes('/'),`boredom shows with no cap in Act 1: "${boredomRow}"`);
  storyAuto = true;
  await autoStory();
  await panel('buildings');
  await shot('run1-buildings');
  await panel('launch_pads');
  await shot('run1-launch-pads');
  check(!(await evaluate(`document.getElementById('status')?.textContent ?? document.querySelector('.status').textContent`)).includes('CHEATED'), 'an honest game is not marked');

  // The play log of that career, on disk through the page's server.
  await debugMenu();
  const career = await evaluate(`document.querySelector('[data-testid="playlog-status"]').dataset.career`);
  const logDir = await evaluate(`fetch('/__playlog?career=${career}').then((r) => r.json()).then((j) => j.dir)`);
  check(career.startsWith('bot_'), `an automated browser's career is filed as a bot's: ${career}`);
  const logFile = resolve(logDir, `${career}.jsonl`);
  const readLog = (strict) =>
    (existsSync(logFile) ? readFileSync(logFile, 'utf8').trim().split('\n') : []).flatMap((l) => {
      try {
        return [JSON.parse(l)];
      } catch (e) {
        if (strict) throw e;
        return [];
      }
    });
  const logComplete = (ls) => {
    const kinds = new Set(ls.map((l) => l.kind));
    return ls[0]?.kind === 'header' && ls[0].commit && ['action', 'speed', 'panel', 'session_start'].every((k) => kinds.has(k));
  };
  // The page sends its log every 2 s: read until it holds what the check wants, at most 5 s
  // (383: a fixed 2.5 s before), then once more strictly (a line half written while polling
  // is skipped there, never here).
  for (const end = Date.now() + 5000; !logComplete(readLog(false)) && Date.now() < end; ) await sleep(100);
  const logLines = readLog(true);
  check(
    logComplete(logLines),
    `the play log is on disk: ${logFile} (${logLines.length} lines, ${logLines.filter((l) => l.kind === 'action').length} actions)`,
  );

  // The Telescope ends Act 1's one run at once (288): from its quest's saved checkpoint the
  // debug autopilot's quest step finishes it; the run retires with no choice and no
  // forced-retirement summary, into Act 2's first run on a fresh base in 2120.
  await load(url);
  await evaluate('window.__autoStory?.disconnect(); window.__autoStory = null');
  await checkpoint('qdeep_space_telescope');
  const quest0 = await evaluate(`document.querySelector('[data-testid="quest"]')?.dataset.quest ?? null`);
  check(quest0 === 'qdeep_space_telescope' && (await run()) === 1, `the Telescope's checkpoint: quest ${quest0}, run ${await run()}`);
  const seen = [];
  const record = async (kind, detail) => {
    if (kind === 'summary') seen.push(`summary: ${((await evaluate(`document.querySelector('[data-testid="summary"]')?.textContent ?? ''`)) || '').slice(0, 60)}`);
    else seen.push(kind === 'story' ? `story ${detail.quest}` : kind);
  };
  for (let step = 0; step < 4 && !(await exists('[data-testid="calendar-year"]')); step++) {
    await clearModals({ on: record });
    await cheats();
    await autopilot('quest');
    await waitFor(`!window.hhDebug.pilot.running`, 'the autopilot step', 120000);
    await sleep(500);
    await clearModals({ on: record });
  }
  await speed(0);
  const act2 = await evaluate(`({ year: document.querySelector('[data-testid="calendar-year"]')?.textContent ?? null,
    quest: document.querySelector('[data-testid="quest"]')?.dataset.quest ?? null, opens: String(window.hhDebug.view().saga.act2_year) })`);
  check(act2.year === act2.opens && (await run()) === 2, `the Telescope retired the run into Act 2: calendar ${act2.year}, run ${await run()}, quest ${act2.quest}`);
  // (The autopilot reads its own popups, Act 2's scene among them: what is left is checked.)
  check(!seen.some((s) => s.startsWith('summary')), `no run summary at Act 1's end (its scene stands in): ${seen.join(', ') || 'nothing left over'}`);
  // The first retirement's unlocks are there on the new run's day 0 (297: a day late).
  check(await navVisible('retirement'), 'the first retirement (the Telescope\'s) opens the Retirement tile on Act 2\'s first day');
  await jump(1);
  await clearModals();
  await speed(0);
  check(await evaluate(`!!document.querySelector('tr[data-res="he3"]')`), 'known resources stay visible in Act 2');
  check(await navVisible('launch_pads'), 'known nav tiles stay visible in Act 2');

  // Act 2 has a boredom cap: at it the run retires, the summary saying why and holding the
  // clock, and a double-click on Continue buys nothing under it.
  // The row's exact cap (398: the left column shows it compact, "1K").
  const boredomCap = await evaluate(`Number(document.querySelector('tr[data-res="boredom"]')?.dataset.cap ?? 0)`);
  check(boredomCap > 0, `Act 2's boredom shows its cap: ${boredomCap}`);
  storyAuto = true;
  await autoStory();
  await setBoredom(boredomCap);
  await panel('buildings');
  await speed(10);
  await waitFor(`!!document.querySelector('[data-testid="summary"]')`, 'the forced retirement at the boredom cap', 30_000);
  const summaryText = await evaluate(`document.querySelector('[data-testid="summary"]').textContent`);
  check(/overwhelms you.*new facility/.test(summaryText), `boredom at its cap retires the run, the summary saying why and where you wake: "${summaryText.slice(0, 80)}"`);
  // The ended run's last day stays behind the summary until Continue (104).
  const paused1 = await day();
  await sleep(600);
  check((await day()) === paused1 && (await exists('[data-testid="summary"]')), `the run summary pauses the game (day ${paused1} -> ${await day()})`);
  await shot('run-summary');
  // A real double-click on Continue over the Buildings panel: its second click lands on
  // whatever the summary covered, and must not reach a card. The cards behind the summary
  // are the ended run's (104), so the game's action count counts, not the cards (398: the
  // action list is in IndexedDB; any action at all fails it).
  {
    const owned = `window.hhDebug.actionCount()`;
    const o0 = await evaluate(owned);
    const p = await evaluate(`(() => { const r = document.querySelector('[data-testid="continue"]').getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()`);
    await clickAt(p.x, p.y, { clicks: 2 });
    await sleep(200);
    const hint = await evaluate(`[...document.querySelectorAll('.buy-hint.short')].map((h) => h.textContent).join(' ')`);
    check((await evaluate(owned)) === o0 && !hint, `a double-click on Continue buys nothing under it (${o0} -> ${await evaluate(owned)} actions${hint ? `, "${hint}"` : ''})`);
  }
  await sleep(1500);
  check((await run()) === 3 && !(await exists('[data-testid="summary"]')), `the next run plays on (run ${await run()}, day ${await day()})`);
  check(await exists('#speeds button[data-speed="1"][aria-pressed="true"]'), "Continue plays the new run at 1x (435: the lanes' Speed after retirement, cdp.mjs launch)");
  await speed(0);
}

// ---- 2. every panel, reaching the gated ones from scenario late_unlocks ----
/** Section 2. Opens the cheats (toggled off and on again) and leaves the debug menu open. */
async function everyPanel() {
  // Projects open with Friends in High Places' start and Ideologies with Geopolitical Intelligence
  // (Friends in High Places too): the scenario opens them (and Retirement) instead of playing that far.
  await speed(0);
  await debugMenu();
  // On by default for now (289): switched on only if off.
  if (!(await exists('[data-testid="cheats"]'))) await click('#cheats-toggle');
  check(await exists('[data-testid="cheats"]'), 'the cheats section opens');
  await setValue('#scenario', 'late_unlocks');
  await click('#start-scenario');
  await grant('credits', '100000');
  await grant('circuits', '100');
  await grant('science', '5000');
  check(await navVisible('research') && await navVisible('projects') && await navVisible('ideologies'), 'late_unlocks opens Research, Projects and Ideologies');
  await panel('research');
  await click('[data-testid="research-market_awareness"]');
  await panel('projects');
  check(!(await exists('.card.project[data-id="market_cornering"]')), 'Market Cornering stays closed after Market Awareness (548)');
  await panel('research');
  await click('[data-testid="research-trade_promotion"]');
  // Quests and events check at the end of a day: let days pass.
  await speed(1);
  await panel('projects');
  await waitFor(`!!document.querySelector('.card.project[data-id="market_cornering"]:not(.locked)')`, 'Market Cornering unlocked by Trade Promotion', 5000);
  await speed(0);
  // Only fundable projects show (096: no locked cards); a funded one shows its days to done
  // (the engine's text).
  const shownProjects = await evaluate(`[...document.querySelectorAll('[data-panel="projects"] .card.project')].map((c) => (c.classList.contains('locked') || /Locked:/.test(c.textContent) ? '!' : '') + c.dataset.id)`);
  check(shownProjects.every((id) => !id.startsWith('!')), `Projects shows no locked card: ${shownProjects.join(', ')}`);
  // Before the swarm's reveal no player-facing text names a timeline (096).
  const said = await evaluate(`document.body.innerText`);
  check(!/timeline/i.test(said), 'nothing on the page names a timeline before the reveal');
  await evaluate(`[...document.querySelectorAll('.card.project[data-id="market_cornering"] button[data-tip^="Maximum project funding"]')].forEach((b) => b.click())`);
  await waitFor(`/Done in \\d+ days/.test(document.querySelector('.card.project[data-id="market_cornering"]')?.textContent ?? '')`, 'days to done', 5000);
  const fundedText = await evaluate(`document.querySelector('.card.project[data-id="market_cornering"]').textContent`);
  const days = await evaluate(`(() => { const p = window.hhDebug.view().projects.find((x) => x.id === 'market_cornering');
    return Math.max(...Object.entries(p.costs).map(([res, cost]) => Math.ceil(Number(cost) / Number(p.max_rates[res])))); })()`);
  check(new RegExp(`Done in ${days} days`).test(fundedText), `a funded project shows its days to done: ${(fundedText.match(/Done in \d+ days?/) ?? ['none'])[0]}`);
  await shot('projects-funded');
  await reservePanel();
  const tiles = await evaluate(`[...document.querySelectorAll('.nav-tile')].map((t) => t.dataset.nav)`);
  // The tiles that open a takeover (cdp.mjs's TAKEOVER_TILES: Programs, section 10, and
  // Earth Tech, Space, the Timeline and the Cortex), not a panel.
  for (const id of tiles.filter((t) => !TAKEOVER_TILES.includes(t))) {
    await panel(id);
    const text = await evaluate(`document.querySelector('[data-panel="${id}"]').textContent.length`);
    check(text > 20, `panel ${id} opens (${text} chars)`);
    await shot(`panel-${id}`);
  }
  // Act 1's tiles: every nav row but those whose panel only a later act opens (story quests
  // in file order from the one whose completion opens Act 2, the quest before
  // content/acts.json's Act 2 `opens_with`, on: Act 1's last main quest).
  const chain = storyQuests();
  const act2 = act1Quests().length;
  const laterPanels = new Set(
    chain
      .slice(act2 - 1)
      .flatMap((e) => (e.unlocks ?? []).filter((u) => u.type === 'enable_nav_panel').map((u) => u.panel)),
  );
  // A tile shown by a later career flag is not Act 1's either: Space's `scouts_seen` (225,
  // 227), Achievements' `act2` (set by the event `act2_opened`, 381), Chorus Tech's `chorus_open` (664), and any flag a later
  // quest sets (the Cortex's `introspect`, 290).
  const laterFlags = new Set([
    'scouts_seen',
    'act2',
    'chorus_open',
    ...chain.slice(act2 - 1).flatMap((e) => (e.unlocks ?? []).filter((u) => u.type === 'set_flag').map((u) => u.flag)),
  ]);
  const act1 = content('nav.json').filter((n) => !laterFlags.has(n.visible?.flag)).map((n) => n.id).filter((id) => !laterPanels.has(id));
  const missing = act1.filter((id) => !tiles.includes(id));
  check(!missing.length, `all ${act1.length} Act 1 nav tiles (content/nav.json) reachable: ${tiles.join(', ')}${missing.length ? `; missing ${missing.join(', ')}` : ''}`);
  check(!(await evaluate(`document.querySelector('.status').textContent`)).includes('CHEATED'), 'the bottom bar shows no CHEATED tag');
  await debugMenu();
  check((await evaluate(`document.getElementById('debug-info').textContent`)).includes('CHEATED'), 'a cheated game is still marked (debug info)');
  // Matt, 213: Cheats has no grant, set boredom, complete research, autopilot or jump
  // controls (the scripts reach those cheats through window.hhDebug).
  const gone = await evaluate(
    `['#cheat-grant', '#cheat-set-boredom', '#cheat-complete-research', '#accel-quest', '#cheat-jump'].filter((s) => document.querySelector(s))`,
  );
  check(gone.length === 0 && !(await exists('#open-battle')), `the Cheats menu's removed controls are gone, the space battle mock too (${gone.join(', ')})`);
  const d0 = await day();
  await jump(30);
  await checkAct((await day()) === d0 + 30, `jump ahead 30 days (${d0} -> ${await day()})`);
  // The cheat building (337, Matt: no card even with Cheats on; the action stays, through
  // hhDebug) and Complete all research.
  await panel('buildings');
  check(!(await exists('[data-testid="buy-cheat_building"]')), 'no cheat card with Cheats on (337)');
  const credits = () => evaluate(`Number(document.querySelector('tr.res-row[data-res="credits"]').dataset.amount)`);
  const c0 = await credits();
  check(await evaluate(`window.hhDebug.cheat({ kind: 'cheat_building' })`), 'the cheat building action is taken');
  await checkAct(c0 - (await credits()) === 1, `the cheat building buys for 1 credit (${c0} -> ${await credits()})`);
  await debugMenu();
  await completeResearch();
  await panel('research');
  const undone = await evaluate(`document.querySelectorAll('.card.research:not(.done)').length`);
  check(undone === 0 && (await exists('.card.research.done')), `Complete all research leaves no item undone (${undone})`);
  // The replay check is in the Developer section (372): open it again.
  await debugMenu();
  await click('#check-replay');
  check(/^Replay ok/.test(await noticeText()), `replay check of the scenario's game: ${await noticeText()}`);
}

// ---- 3. speeds, saves and scenarios ----
/** Each speed's days per second, `[speed, seconds]` each; leaves the game paused. */
async function speedRates(list) {
  for (const [s, secs] of list) {
    await speed(s);
    const a = await day();
    const t0 = Date.now();
    await sleep(secs * 1000);
    const rate = ((await day()) - a) / ((Date.now() - t0) / 1000);
    check(rate > s * 0.6 && rate < s * 1.4, `${s}x: ${rate.toFixed(1)} days/s`);
  }
  await speed(0);
}

/** Section 3, from the debug menu open with cheats on. */
async function speedsAndSaves() {
  await setValue('#scenario', 'rich');
  await click('#start-scenario');
  check((await day()) === 0 && /Started scenario rich/.test(await noticeText()), 'debug menu starts scenario rich');
  // 50x and 200x each wait for their research, Cheats on too (563).
  const offered = () => evaluate(`[...document.querySelectorAll('#speeds button')].map((b) => b.dataset.speed).join(',')`);
  const slow = await offered();
  check(slow === '0,1,3,10', `with neither fast speed researched the speeds are pause, 1x, 3x and 10x: ${slow}`);
  await programOrder(false);
  await speedRates([[1, 3], [3, 2], [10, 2]]);
  const paused = await day();
  await sleep(1200);
  check((await day()) === paused, 'pause holds the day');
  await panel('buildings');
  const owned = () => evaluate(`document.querySelector('.card.building[data-id="solar_panel"]').dataset.owned`);
  const before = await owned();
  // The card is the Buy button: a click anywhere on its text buys one.
  await click('.card.building[data-id="solar_panel"].can-buy .card-text');
  const after = await owned();
  await checkAct(Number(after) === Number(before) + 1,`a click on a green card buys a Solar Panel: ${before} -> ${after}`);
  // No upkeep, so no −/+ buttons (269); its Sell 1 keeps its job and buys nothing.
  check(
    !(await exists('.card.building[data-id="solar_panel"] button[data-tip^="Run one"]')),
    'a Solar Panel (no upkeep) has no −/+ buttons',
  );
  await click('.card.building[data-id="solar_panel"] button.sell[data-tip^="Sell one"]');
  await checkAct(Number(await owned()) === Number(after) - 1,`the card's Sell 1 sells one and buys none (${after} -> ${await owned()})`);
  // A real mouse press on the card, then space: the pause key, not a second buy (a press
  // must not leave the card focused).
  {
    const p = await evaluate(`(() => { const e = document.querySelector('.card.building[data-id="solar_panel"] .card-text'); e.scrollIntoView({ block: 'center' }); const r = e.getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()`);
    const n0 = Number(await owned());
    const buyable = await exists('.card.building[data-id="solar_panel"].can-buy');
    await clickAt(p.x, p.y);
    await sleep(150);
    const n1 = Number(await owned());
    await press(' ', { text: ' ' });
    await sleep(150);
    const sp = await evaluate(`document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed`);
    check((!buyable || n1 === n0 + 1) && Number(await owned()) === n1 && sp !== '0', `space after a click on a card resumes the clock and buys nothing (${n0} -> ${n1} -> ${await owned()}, speed ${sp})`);
    await speed(0);
    if (Number(await owned()) > n0) await click('.card.building[data-id="solar_panel"] button.sell[data-tip^="Sell one"]');
  }
  const kept = await owned();
  const gray =await evaluate(`document.querySelector('.card.building.cannot-buy')?.dataset.id ?? null`);
  if (gray) {
    const grayOwned = () => evaluate(`document.querySelector('.card.building[data-id="${gray}"]').dataset.owned`);
    const g0 = await grayOwned();
    await click(`[data-testid="buy-${gray}"]`);
    const hint = await evaluate(`document.querySelector('.card.building[data-id="${gray}"] .buy-hint').textContent`);
    check((await grayOwned()) === g0 && hint.length > 0, `a gray card buys nothing and says why (${gray}: "${hint}")`);
  }
  const savedDay = await day();
  const savedSpeed = await evaluate(`document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed`);
  await load(url);
  console.log(`     before the reload: speed ${savedSpeed}; after: ${await evaluate(`document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed`)}, day ${await day()}`);
  await panel('buildings');
  check((await day()) === savedDay && (await owned()) === kept, `reload keeps the save (day ${savedDay} -> ${await day()}, ${kept} -> ${await owned()} panels)`);
  // As if the next load ran a newer engine: retag the save after each of the page's own
  // leaving saves (pagehide, then visibilitychange; listeners run in order, so ours last).
  await evaluate(`(() => {
    const retag = () => { const s = JSON.parse(localStorage.getItem('hh.save')); s.revision = 999; localStorage.setItem('hh.save', JSON.stringify(s)); };
    window.addEventListener('pagehide', retag);
    document.addEventListener('visibilitychange', retag);
  })()`);
  await load(url);
  const n = await noticeText();
  // 290: a save from another revision is tried as it is on this build (rebased), not discarded.
  check(!/could not be loaded/.test(n) && (await day()) === savedDay, `a save from another revision loads as it is (day ${savedDay} -> ${await day()}): "${n}"`);
  // Above 10x, in scenario everything (its career holds Accelerated Scheduling's flag).
  await debugMenu();
  await speed(0);
  await setValue('#scenario', 'everything');
  await click('#start-scenario');
  const fastOffered = await offered();
  check(fastOffered === '0,1,3,10,50,200', `with both speeds' flags 50x and 200x are offered: ${fastOffered}`);
  await programOrder(true);
  await speedRates([[50, 1], [200, 1]]);
  await debugMenu();
  // Paused: a scenario keeps the speed in play, and on a loaded box a day can pass
  // between the start and the read.
  await speed(0);
  await setValue('#scenario', 'at_cap');
  await click('#start-scenario');
  await panel('buildings');
  const [capDay, capOwned] = [await day(), await owned()];
  check(capDay === 100 && capOwned === '20', `debug menu starts scenario at_cap (day ${capDay}, ${capOwned} Solar Panels)`);
  await debugMenu();
  await click('#check-replay');
  check(/^Replay ok/.test(await noticeText()), `replay check: ${await noticeText()}`);
}

// ---- 5. readability: capped income, affordable headers, pad readiness, quest pin ----
async function readabilitySection() {
  await startScenario('at_cap');
  await readability();
}

// ---- 4. the theme: light by default; the Menu's Settings toggle switches it, moving nothing ----
/** Section 4. Dismisses a notice first (section 5 leaves the replay check's up). */
async function themeSection() {
  const theme = () => evaluate('document.documentElement.dataset.theme');
  // Every element's box, to the hundredth of a pixel.
  const layout = () =>
    evaluate(`JSON.stringify([...document.querySelectorAll('body *')].map((e) => {
      const r = e.getBoundingClientRect();
      return [r.x, r.y, r.width, r.height].map((n) => Math.round(n * 100)).join();
    }))`);
  // On a mismatch, name the first element that differs (or the count that does).
  const firstDiff = async (a, b) => {
    const [x, y] = [JSON.parse(a), JSON.parse(b)];
    const i = x.findIndex((v, k) => v !== y[k]);
    const what = await evaluate(`(() => { const e = [...document.querySelectorAll('body *')][${Math.max(0, i)}]; return e ? e.tagName + '.' + e.className + ' "' + (e.textContent || '').trim().slice(0, 40) + '"' : '?'; })()`);
    return ` (${x.length} vs ${y.length} elements; first difference #${i}: ${x[i]} vs ${y[i]}, now ${what})`;
  };
  const pick = async (t, where = '#theme') => {
    const before = await layout();
    await click(`${where} [data-theme-pick="${t}"]`);
    await sleep(200);
    const now = await theme();
    const after = await layout();
    check(now === t && after === before, `${where} switches to ${t} with nothing moving${now === t ? '' : ` (theme ${now})`}${after === before ? '' : await firstDiff(before, after)}`);
  };
  check((await theme()) === 'light' && (await evaluate(`localStorage.getItem('hh.theme')`)) === null, 'the game opens in the light theme');
  await speed(0);
  await click('#notice button');
  await panel('commands');
  await evaluate(`[...document.querySelectorAll('[data-testid^="add-"]')].filter((b) => !b.disabled).slice(0, 3).forEach((b) => b.click())`);
  await panel('buildings');
  const looks = {};
  for (const t of ['light', 'dark']) {
    if (t === 'dark') {
      await panel('menu');
      await pick('dark');
    }
    for (const p of ['buildings', 'commands']) {
      await panel(p);
      // From the top: a scroll left by an earlier step is not the theme's doing.
      await evaluate(`document.querySelector('.col-mid').scrollTop = 0`);
      await sleep(200);
      looks[`${t} ${p}`] = await layout();
      await shot(`theme-${t}-${p}`);
    }
  }
  for (const p of ['buildings', 'commands']) {
    const same = looks[`light ${p}`] === looks[`dark ${p}`];
    check(same, `${p}: the same layout in both themes${same ? '' : await firstDiff(looks[`light ${p}`], looks[`dark ${p}`])}`);
  }
  await load(url);
  check((await theme()) === 'dark', 'a reload keeps the dark theme');
  await speed(0);
  await panel('menu');
  await debugMenu();
  // Let any Plex Mono 600 on the page load, or its swap lands between the two layouts (204).
  await evaluate(`document.fonts.load("600 11px 'IBM Plex Mono'").then(() => new Promise((r) => setTimeout(r, 300)))`);
  await pick('light');
  await pick('dark');
  await pick('light');
}

/** With HH_ONLY, a skipped section's leftovers that later ones need, set up directly. */
async function skipped(n) {
  // 1: a loaded game, story modals clicked through from then on.
  if (n === 1) {
    storyAuto = true;
    await load(url);
  }
  // 2: the debug menu open with its cheats on (3 starts a scenario from it; 5 to 12 cheat).
  if (n === 2) await cheats();
  // 5: a notice up (the replay check's), which 4 dismisses.
  if (n === 5) {
    await debugMenu();
    await click('#check-replay');
  }
}

try {
  if (ONLY) console.log(`HH_ONLY: sections ${[...ONLY].join(', ')}`);
  for (const [i, [n, section]] of SECTIONS.entries()) {
    const t0 = Date.now();
    if (!ONLY || ONLY.has(n)) {
      await section();
      console.log(`     section ${n}: ${((Date.now() - t0) / 1000).toFixed(1)} s`);
    } else if (SECTIONS.slice(i + 1).some(([m]) => ONLY.has(m))) await skipped(n);
  }
  check(pageErrors.length === 0, `no page errors${pageErrors.length ? `: ${pageErrors.join(' | ')}` : ''}`);
} catch (e) {
  failures.push(String(e));
  console.error(e);
  if (pageErrors.length) console.error(`page errors: ${pageErrors.join(' | ')}`);
  console.error(`#notice: ${await noticeText().catch(() => '')}`);
  await shot('failure');
} finally {
  b.close();
}
if (failures.length) {
  console.error(`e2e FAILED: ${failures.length}`);
  process.exit(1);
}
console.log('e2e ok');
