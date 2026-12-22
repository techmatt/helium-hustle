// 435: the done-when, in the browser, against `vite preview` (HH_URL):
//   1. the startup mark is the library's: program X marked, then an older save whose mark
//      was Y, one with none, the run's restart point and a new career loaded: X keeps the
//      "startup" tag each time, and loads into Program A at the next run's start; in a game
//      with no Bootstrap (Cheats off, a new career) the mark waits on its row, moves with a
//      delete, and is the game's again once Bootstrap holds; the libraries file and a
//      backup carry it;
//   2. Settings' "Speed after retirement": Pause by default (the new run stands on its
//      first day, the startup program loaded, no line run), 200x, Keep previous, a speed
//      the run lacks (200x with All speeds off: 10x), after a forced retirement and one by
//      hand.
//   HH_URL=http://localhost:59913/ node experiments/results/435_startup_mark_and_retirement_speed/check.mjs
// Prints PASS/FAIL lines; exits 1 on any FAIL.
import { writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { launch, driver, sleep, q, pageUrl } from '../../../web/scripts/cdp.mjs';

const url = pageUrl('check', 'node experiments/results/435_startup_mark_and_retirement_speed/check.mjs');
let failed = 0;
const say = (...a) => console.log(a.map((x) => (typeof x === 'string' ? x : JSON.stringify(x))).join(' '));
const check = (ok, what, evidence = '') => {
  if (!ok) failed++;
  say(ok ? 'PASS' : 'FAIL', what, evidence);
};

// `afterRetirement: null`: the page's own default, not the lanes' 1x.
const b = await launch({ width: 1600, height: 900, emulate: true, profileRoot: resolve('out/435_startup_mark_and_retirement_speed/profile'), afterRetirement: null });
const d = driver(b, { url, settle: 700 });
const ev = (expr) => b.evaluate(expr);
// Every file the page offers is kept in `window.__files`, in every document (396's way).
await b.send('Page.addScriptToEvaluateOnNewDocument', {
  source: `window.__files = []; { const make = URL.createObjectURL; URL.createObjectURL = (x) => { try { x.text().then((t) => window.__files.push(t)); } catch {} return make.call(URL, x); }; }`,
});
await b.send('Page.setInterceptFileChooserDialog', { enabled: true });
await b.send('DOM.enable');

const lib = () => ev(`window.hhDebug.view().library.map((l) => l.name)`);
const slot = async (name) => (await lib()).indexOf(name);
/** The mark four ways: the engine's, the page's, storage's, and the rows tagged. */
const mark = () =>
  ev(`({ engine: window.hhDebug.view().startup, open: window.hhDebug.view().startup_open, page: window.hhDebug.startupMark(),
    stored: localStorage.getItem('hh.library.startup'),
    tags: [...document.querySelectorAll('[data-testid^="loadout-startup-tag-"]')].map((t) => [Number(t.dataset.testid.split('-').pop()), t.dataset.waiting ?? '']) })`);
const lines = (i) => ev(`JSON.stringify((window.hhDebug.program(${i})?.entries ?? []).map((e) => e.op ?? e.command ?? e))`);
const libLines = (i) => ev(`JSON.stringify((window.hhDebug.view().library[${i}]?.entries ?? []).map((e) => e.op ?? e.command ?? e))`);
const screens = () => ev(`window.hhDebug.screens()`);
const day = () => ev(`window.hhDebug.view().day`);
const run = () => ev(`window.hhDebug.view().run`);

const programs = async () => {
  await d.panel('programs');
  if ((await ev(`document.querySelector('[data-testid="library"]')?.dataset.open`)) !== 'true') await d.click('[data-testid="library-fold"]', 'open the Library');
  await sleep(150);
};
/** Saves Program A's lines to the Library as `name`. */
const saveProgram = async (name) => {
  await programs();
  await d.setValue('#loadout-name', name);
  await d.click('[data-testid="loadout-save-new"]', `save ${name}`);
  await sleep(200);
};
const rowMenu = async (i, item) => {
  await programs();
  if (!(await d.exists(`[data-testid="loadout-${item}-${i}"]`))) await d.click(`[data-testid="loadout-menu-${i}"]`, `menu of slot ${i}`);
  await sleep(100);
  await d.click(`[data-testid="loadout-${item}-${i}"]`, `${item} slot ${i}`);
  await sleep(200);
};
const saveGame = async (name) => {
  await d.menuTab('saves');
  await d.setValue('[data-testid="save-name"]', name);
  await d.click('[data-testid="save-new"]', `save game as ${name}`);
  await d.waitFor(`!!document.querySelector('[data-save-name=${q(name)}]')`, `the save ${name}`, 10000);
};
/** Runs `go`, which reloads the page, and waits for the page after it. */
const reloadBy = async (go, what) => {
  await ev('window.__stale = true');
  await go();
  for (const end = Date.now() + 30000; ; await sleep(100)) {
    if (Date.now() > end) throw new Error(`timed out waiting for ${what}`);
    const s = await ev(`({ stale: !!window.__stale, ready: !!window.hhDebug && !!window.hhDebug.view() && !!document.querySelector('.nav-tile') })`).catch(() => null);
    if (s && !s.stale && s.ready) break;
  }
  await sleep(700);
};
const loadGame = (name) =>
  reloadBy(async () => {
    await d.menuTab('saves');
    await d.click(`[data-save-name=${q(name)}] [data-testid="save-load"]`, `load ${name}`);
  }, `the save ${name}`);
/** The `n`-th file the page offered since the count was reset, written under `out/`. */
const lastFile = async (name, n) => {
  await d.waitFor(`window.__files.length >= ${n}`, `the ${name} file`);
  const text = await ev(`window.__files[${n - 1}]`);
  const path = resolve('out/435_startup_mark_and_retirement_speed', name);
  writeFileSync(path, text);
  return { path, text };
};
/** Picks `path` in the hidden file input after `button` armed it. */
const pickFile = async (button, path) => {
  await d.menuTab('saves');
  await d.click(`[data-testid="${button}"]`, button);
  const { result } = await b.send('DOM.getDocument', {});
  const node = await b.send('DOM.querySelector', { nodeId: result.root.nodeId, selector: '[data-testid="file-input"]' });
  await b.send('DOM.setFileInputFiles', { files: [path], nodeId: node.result.nodeId });
  await sleep(500);
};
const setAfter = async (value) => {
  await d.panel('menu');
  await d.setValue('[data-testid="speed-after-retirement"]', value);
  await sleep(100);
};
const pressed = () => ev(`Number(document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed ?? -1)`);
/** Boredom to its cap and the days played at `speed` until the run's summary shows. */
const forceRetirement = async (speed) => {
  await d.panel('buildings');
  const cap = await ev(`Number(document.querySelector('tr[data-res="boredom"]')?.dataset.cap ?? 0)`);
  if (!(cap > 0)) throw new Error('no boredom cap shown');
  await d.setBoredom(cap);
  await d.speed(speed);
  await d.waitFor(`!!document.querySelector('[data-testid="summary"]')`, 'the forced retirement', 30000);
};
const cont = async () => {
  await sleep(400); // its Continue ignores a click for a moment (227)
  await d.click('[data-testid="continue"]', 'the run summary Continue');
  await sleep(300);
  await d.clearModals();
};

try {
  await d.load();
  await d.namedCheckpoint('act2_start');
  await d.clearModals();
  await d.speed(0);

  // ---- 2 first, on the page's default: Pause --------------------------------------------
  await d.panel('menu');
  check((await ev(`document.querySelector('[data-testid="speed-after-retirement"]').value`)) === 'pause', 'Speed after retirement is Pause by default');
  const options = await ev(`[...document.querySelectorAll('[data-testid="speed-after-retirement"] option')].map((o) => o.textContent)`);
  check(JSON.stringify(options) === JSON.stringify(['Pause', 'Keep previous', '1x', '3x', '10x', '50x', '200x']), 'its choices: Pause, Keep previous and the speeds offered', options);

  // ---- 1: the mark -----------------------------------------------------------------------
  check((await mark()).open, 'Bootstrap holds in this game (Cheats on)');
  await programs();
  await ev(`window.hhDebug.addLine(0, 'buy_land')`);
  await sleep(200);
  await saveProgram('435 Y');
  await ev(`window.hhDebug.addLine(0, 'buy_land')`);
  await sleep(200);
  await saveProgram('435 X');
  const [y, x] = [await slot('435 Y'), await slot('435 X')];
  check(y >= 0 && x >= 0 && x !== y, 'two programs saved', { y, x, library: await lib() });
  // Whatever the checkpoint's career had marked goes first.
  const had = (await mark()).engine;
  if (had !== null) await rowMenu(had, 'startup');
  await saveGame('435 none');
  await rowMenu(y, 'startup');
  let m = await mark();
  check(m.engine === y && m.stored === String(y) && m.tags.length === 1 && m.tags[0][0] === y, 'Y marked: the engine, storage and the row agree', m);
  await saveGame('435 marked Y');
  await rowMenu(x, 'startup');
  m = await mark();
  check(m.engine === x && m.stored === String(x) && m.tags.length === 1 && m.tags[0][0] === x, 'X marked after', m);

  // The files: the mark travels with the libraries file and with a backup.
  await d.menuTab('saves');
  await ev('window.__files.length = 0');
  await d.click('[data-testid="export-libraries"]', 'Export libraries');
  const libsFile = await lastFile('libraries.json', 1);
  check(JSON.parse(libsFile.text).startup === '435 X', "Export libraries names the startup program", JSON.parse(libsFile.text).startup);
  await d.click('[data-testid="export-everything"]', 'Export everything');
  const backupFile = await lastFile('backup.json', 2);
  check(JSON.parse(backupFile.text).libraries.startup === x, "Export everything carries the mark's slot", JSON.parse(backupFile.text).libraries.startup);
  await rowMenu(y, 'startup');
  await pickFile('import-libraries', libsFile.path);
  await d.click('[data-testid="library-clash-skip"]', 'skip the clashes');
  await sleep(300);
  m = await mark();
  check(m.engine === y && m.stored === String(y), 'Import libraries, clashes skipped: the mark stays on Y', m);
  await pickFile('import-libraries', libsFile.path);
  await d.click('[data-testid="library-clash-overwrite"]', 'overwrite the clashes');
  await sleep(300);
  m = await mark();
  check(m.engine === x && m.stored === String(x), "Import libraries, clashes overwritten: the mark moves to the file's X", m);
  await rowMenu(y, 'startup');
  await reloadBy(async () => {
    await pickFile('import-everything', backupFile.path);
    await d.click('[data-testid="backup-replace"]', 'replace with the backup');
  }, 'the backup restored');
  await programs();
  m = await mark();
  check(m.engine === x && m.stored === String(x) && m.tags[0]?.[0] === x, "Import everything restores the backup's mark, X", m);

  for (const name of ['435 marked Y', '435 none']) {
    await loadGame(name);
    await programs();
    m = await mark();
    check(m.engine === x && m.page === x && m.stored === String(x) && m.tags.length === 1 && m.tags[0][0] === x && m.tags[0][1] === '', `after loading "${name}", X still shows the startup tag`, m);
    check((await screens()).speed === 0, `"${name}" lands paused`);
  }
  // The next run's start loads X (the game in hand: the save with no mark of its own).
  const xLines = await libLines(x);
  await setAfter('pause');
  const r0 = await run();
  await forceRetirement(10);
  await cont();
  check((await run()) === r0 + 1, 'a new run started', { from: r0, to: await run() });
  check((await lines(0)) === xLines && xLines !== '[]', "the new run's Program A holds X's lines", { program: await lines(0), x: xLines });
  const d0 = await day();
  const a0 = await ev(`window.hhDebug.actionCount()`);
  await sleep(1300);
  const s = await screens();
  check(s.speed === 0 && !s.summary && (await pressed()) === 0 && (await day()) === d0 && d0 === 0, `Pause: the new run stands paused on its first day (day ${d0}), before any line runs`, s);
  check((await ev(`window.hhDebug.actionCount()`)) === a0, 'nothing has acted since');

  // The run's restart point (its first day, X loaded then) and a new career keep the mark.
  await reloadBy(async () => {
    await d.menuTab('saves');
    await d.click('[data-testid="restart-run"]', 'Restart this run');
  }, 'the restart point');
  await programs();
  m = await mark();
  check(m.engine === x && m.tags.length === 1 && m.tags[0][0] === x, 'after Restart this run, X is still the startup program', m);

  // ---- 2: the other choices ----------------------------------------------------------------
  await setAfter('200');
  await forceRetirement(10);
  await cont();
  await sleep(300);
  check((await pressed()) === 200 && (await screens()).speed === 200, '200x: the new run plays at 200x', await screens());
  await d.speed(0);
  await d.clearModals();
  await d.speed(0);

  await setAfter('keep');
  await forceRetirement(10);
  await cont();
  await sleep(300);
  check((await pressed()) === 10 && (await screens()).speed === 10, 'Keep previous: the new run keeps the 10x the last one ended at', await screens());
  await d.speed(0);
  await d.clearModals();
  await d.speed(0);

  // By hand, where the Retirement panel allows it: Keep previous from 3x, then from a pause.
  await d.panel('retirement');
  if (await d.exists('[data-testid="retire"]:not([disabled])')) {
    await d.speed(3);
    await d.click('[data-testid="retire"]', 'Retire');
    await d.click('[data-testid="retire-confirm"]', 'Yes, retire');
    await d.waitFor(`!!document.querySelector('[data-testid="summary"]')`, 'the retirement by hand', 10000);
    await cont();
    await sleep(300);
    check((await pressed()) === 3, 'Keep previous after a retirement by hand at 3x: 3x', await screens());
    await d.speed(0);
    await d.clearModals();
    await d.speed(0);
  } else say('NOTE', 'the Retirement panel does not allow a retirement by hand here: not checked');

  // A speed the run lacks: 200x chosen, All speeds off (no Accelerated Scheduling here).
  await setAfter('200');
  await d.cheats();
  const fastOwned = await ev(`window.hhDebug.view().fast_speeds`);
  if (!fastOwned) {
    if (await ev(`document.getElementById('fast-cheat').checked`)) await d.click('#fast-cheat', 'All speeds off');
    await sleep(200);
    const kept = await ev(`[...document.querySelectorAll('[data-testid="speed-after-retirement"] option')].map((o) => o.value)`);
    check(kept.includes('200') && !kept.includes('50'), 'with 50x and 200x not offered the chosen 200x stays listed, 50x does not', kept);
    await forceRetirement(10);
    await cont();
    await sleep(300);
    check((await pressed()) === 10, 'a chosen 200x the run does not have falls to the fastest it has, 10x', await screens());
    await d.speed(0);
    await d.clearModals();
    await d.speed(0);
    await d.cheats();
    await d.click('#fast-cheat', 'All speeds on');
  } else say('NOTE', 'Accelerated Scheduling owned here: the fall to 10x not checked');
  await setAfter('pause');

  // ---- 1: a game with no Bootstrap -------------------------------------------------------
  await d.setCheats(false);
  await reloadByNewCareer();
  m = await mark();
  check(!m.open && m.engine === null && m.page === x && m.stored === String(x), 'a new career with no Bootstrap: the engine holds no mark, the page keeps X', m);
  // A new career shows no Programs tile: the row is read at quest 1.6's saved checkpoint
  // (Programming on sale), loaded with Cheats off (Set current quest shows only with
  // Cheats on, so the switch is stored off as the pick is made; the page reloads to a game
  // given no programming unlock), where Programming is then researched by its card.
  const act2NoCheats = async () => {
    await d.cheats();
    await reloadBy(
      () => ev(`(() => { const el = document.querySelector('#set-quest'); el.value = 'qa_voice'; el.dispatchEvent(new Event('change', { bubbles: true })); localStorage.setItem('hh.cheats', '0'); })()`),
      "quest 1.6's checkpoint, Cheats off",
    );
    await d.clearModals();
    await d.grant('science', 1000);
    await d.panel('research');
    await d.click('[data-testid="research-programming"]', 'research Programming');
    await sleep(300);
    await d.clearModals();
  };
  await act2NoCheats();
  await programs();
  m = await mark();
  check(!m.open && m.engine === null && m.page === x && m.tags.length === 1 && m.tags[0][0] === x && m.tags[0][1] === '1', "a game with Programming and no Bootstrap: X's row shows the tag, waiting", m);
  // A slot before it deleted: the mark moves up with X.
  check(y < x, 'Y sits before X', { y, x });
  await rowMenu(y, 'delete');
  m = await mark();
  let nx = await slot('435 X');
  check(nx === x - 1 && m.page === nx && m.stored === String(nx) && m.tags[0]?.[0] === nx, 'Y deleted: the waiting mark moved up with X', { ...m, x: nx });
  // Renamed: the mark stays on the slot.
  await programs();
  await d.click(`[data-testid="loadout-menu-${nx}"]`, 'menu');
  await d.click(`[data-testid="loadout-rename-${nx}"]`, 'Rename');
  await sleep(100);
  await d.setValue('[data-testid="library"] input.loadout-rename', '435 X2');
  await sleep(150);
  await ev(`document.querySelector('[data-testid="library"] input.loadout-rename').dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }))`);
  await sleep(300);
  m = await mark();
  check((await slot('435 X2')) === nx && m.page === nx && m.tags[0]?.[0] === nx, 'X renamed: the waiting mark stays on its slot', { ...m, library: await lib() });
  // Bootstrap holds (Cheats on owns it): the mark is the game's again.
  await d.setCheats(true);
  await sleep(500);
  m = await mark();
  check(m.open && m.engine === nx && m.page === nx && m.stored === String(nx), 'once Bootstrap holds, the game takes the waiting mark', { ...m, x: nx });
  await programs();
  m = await mark();
  check(m.tags.length === 1 && m.tags[0][0] === nx && m.tags[0][1] === '', 'its row is tagged, no longer waiting', m);
  // Waiting again, and unmarked from its row: none is chosen, and none comes back.
  await act2NoCheats();
  await rowMenu(nx, 'startup');
  m = await mark();
  check(m.page === null && m.stored === '' && m.tags.length === 0, 'a waiting mark unmarked from its row: none chosen', m);
  await d.setCheats(true);
  await sleep(500);
  m = await mark();
  check(m.open && m.engine === null && m.stored === '', 'and none is the mark once Bootstrap holds', m);

  check(b.errors.length === 0, 'no page errors', b.errors.slice(0, 3));
} catch (e) {
  failed++;
  say('FAIL', 'the check threw', String(e?.stack ?? e));
  say('errors', b.errors.slice(0, 5));
} finally {
  b.close();
}
say(failed ? `${failed} FAILED` : 'all passed');
process.exit(failed ? 1 : 0);

/** Start a new career (the Saves tab), its intro read through. */
async function reloadByNewCareer() {
  await d.menuTab('saves');
  await d.click('[data-testid="new-career"]', 'Start a new career');
  await d.click('[data-testid="new-career-confirm"]', 'confirm');
  await sleep(700);
  await d.clearModals();
  await d.readStory();
  await d.speed(0);
}
