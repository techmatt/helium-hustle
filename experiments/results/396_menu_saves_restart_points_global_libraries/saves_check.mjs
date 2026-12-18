// 396's browser check of the Menu's save paths, against `vite preview` (HH_URL): the item's
// three done-when bars and the paths beside them, through the page's own controls. Files
// are caught as the page makes them (`URL.createObjectURL`) and handed back through the
// hidden file input.
//   HH_URL=<vite preview> node experiments/results/396_menu_saves_restart_points_global_libraries/saves_check.mjs
// Output (the browser profile, the files, result.json) goes to out/396_.../check/.
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { launch, driver, capture, sleep, q } from '../../../web/scripts/cdp.mjs';

const here = resolve(dirname(fileURLToPath(import.meta.url)), '../../../out/396_menu_saves_restart_points_global_libraries/check');
mkdirSync(here, { recursive: true });
const url = process.env.HH_URL;
if (!url) throw new Error('HH_URL');
const b = await launch({ width: 1600, height: 900, profileRoot: resolve(here, 'profile') });
const { evaluate, send } = b;
const d = driver(b, { url: `${url}?dev`, settle: 700 });
const { waitFor, exists, click, panel, menuTab, clearModals, speed, text, load, setBoredom } = d;

const results = [];
const say = (...a) => console.log(a.map((x) => (typeof x === 'string' ? x : JSON.stringify(x))).join(' '));
const check = (name, ok, detail = '') => {
  results.push({ name, ok: !!ok, detail: String(detail) });
  say(ok ? 'PASS' : 'FAIL', name, detail);
};

// Every file the page offers is kept in `window.__files`, in every document.
await send('Page.addScriptToEvaluateOnNewDocument', {
  source: `window.__files = []; { const make = URL.createObjectURL; URL.createObjectURL = (x) => { try { x.text().then((t) => window.__files.push(t)); } catch {} return make.call(URL, x); }; }`,
});
await send('Page.setInterceptFileChooserDialog', { enabled: true });
await send('DOM.enable');

const day = () => evaluate(`Number(document.getElementById('day').dataset.day)`);
const run = async () => Number(((await text('#run')) ?? '').replace(/\D/g, ''));
const date = () => text('#day');
const paused = () => evaluate(`document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed === '0'`);
const view = (expr) => evaluate(`(() => { const v = window.hhDebug.view(); return ${expr}; })()`);
const programs = () => view(`v.library.map((l) => l.name)`);
const talents = () => view(`v.talents.map((t) => t.name)`);
const saveNames = async () => {
  await menuTab('saves');
  await waitFor(`document.querySelector('[data-testid="menu-saves"]')?.dataset.ready === '1'`, 'the saves list');
  return evaluate(`[...document.querySelectorAll('[data-testid="saves"] [data-save-name]')].map((r) => r.dataset.saveName)`);
};
const autosaves = async () => {
  await menuTab('saves');
  return evaluate(`document.querySelectorAll('[data-testid="autosaves"] [data-save]').length`);
};
const setInput = (sel, value) =>
  evaluate(`(() => { const el = document.querySelector(${q(sel)}); el.value = ${q(value)}; el.dispatchEvent(new Event('input', { bubbles: true })); })()`);
const saveAs = async (name) => {
  await menuTab('saves');
  await setInput('[data-testid="save-name"]', name);
  await click('[data-testid="save-new"]', `save as ${name}`);
  await waitFor(`!!document.querySelector('[data-save-name=${q(name)}]')`, `save ${name}'s row`);
};
/** Waits out the reload a click starts (a load, a restart, a wipe, a restore). */
const reloaded = async (go, what) => {
  await evaluate('window.__stale = true');
  await go();
  for (const end = Date.now() + 30000; ; await sleep(100)) {
    if (Date.now() > end) throw new Error(`timed out waiting for ${what}: ${await text('#notice').catch(() => '')}`);
    const ok = await evaluate(`!window.__stale && !!document.querySelector('.nav-tile') && !!document.getElementById('day')`).catch(() => false);
    if (ok) break;
  }
  await sleep(700);
};
const loadSave = (name) =>
  reloaded(async () => {
    await menuTab('saves');
    await click(`[data-save-name=${q(name)}] [data-testid="save-load"]`, `load ${name}`);
  }, `save ${name}`);
const restart = (which) =>
  reloaded(async () => {
    await menuTab('saves');
    await click(`[data-testid="restart-${which}"]`, `restart ${which}`);
  }, `restart ${which}`);
/** The last file the page offered, written to `name` under the check's folder. */
const lastFile = async (name) => {
  await waitFor('window.__files.length > 0', `the ${name} file`);
  const t = await evaluate('window.__files[window.__files.length - 1]');
  const path = resolve(here, name);
  writeFileSync(path, t);
  return { path, text: t };
};
/** Picks `path` in the hidden file input after `button` armed it. */
const pickFile = async (button, path) => {
  await menuTab('saves');
  await click(`[data-testid="${button}"]`, button);
  const { result } = await send('DOM.getDocument', {});
  const node = await send('DOM.querySelector', { nodeId: result.root.nodeId, selector: '[data-testid="file-input"]' });
  await send('DOM.setFileInputFiles', { files: [path], nodeId: node.result.nodeId });
  await sleep(400);
};
const wipe = () =>
  reloaded(async () => {
    await menuTab('settings');
    await click('[data-testid="wipe-everything"]', 'wipe');
    await click('[data-testid="wipe-confirm"]', 'confirm the wipe');
  }, 'the wipe');
const playDays = async (n) => {
  const from = await day();
  await speed(10);
  await waitFor(`Number(document.getElementById('day').dataset.day) >= ${from + n}`, `${n} days played`, 60000);
  await speed(0);
};
/** Saves Program A (one line added) to the Library as `name`, through the Programs view. */
const saveProgram = async (name) => {
  await evaluate(`window.hhDebug.addLine(0, 'buy_land')`);
  await panel('programs');
  await setInput('[data-testid="loadout-name"]', name);
  await click('[data-testid="loadout-save-new"]', `save program ${name}`);
  await evaluate(`document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))`);
  await evaluate(`window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))`);
  await sleep(200);
};

try {
  await load();
  await clearModals();

  // ---- the Menu itself ------------------------------------------------------------------
  check('Act 1 shows no timeline restart', (await menuTab('saves'), (await exists('[data-testid="restart-run"]')) && !(await exists('[data-testid="restart-timeline"]'))), await text('[data-testid="restart"]'));
  await menuTab('about');
  check('About names the version and rules revision', /version .*rules revision \d+/.test((await text('[data-testid="about-version"]')) ?? ''), await text('[data-testid="about-version"]'));
  check('About lists the keyboard shortcuts', (await evaluate(`document.querySelectorAll('.menu-keys tr').length`)) === 6);
  check('the nav tile reads Menu', /Menu/.test((await text('.nav-tile[data-nav="menu"]')) ?? ''));

  // ---- bar 1: A, play on, B, load A -----------------------------------------------------
  await reloaded(async () => {
    await menuTab('saves');
    await click('.saved-checkpoint[data-checkpoint="act2_start"]', 'New game from Act 2 start');
  }, 'Act 2 start');
  await clearModals();
  check('New game from Act 2 start lands paused', await paused(), await date());
  await playDays(20);
  const dayA = await day();
  const dateA = await date();
  await saveAs('A');
  await playDays(15);
  await saveProgram('after A');
  await saveAs('B');
  const dayB = await day();
  check('the game played on between A and B', dayB > dayA, `A day ${dayA}, B day ${dayB}`);
  // Played on past B, so the game in play is in no save when A loads.
  await playDays(4);
  const dayLeft = await day();
  const autosBefore = await autosaves();
  await loadSave('A');
  check("bar 1: Load A lands on A's day", (await day()) === dayA, `${await date()} (A: ${dateA})`);
  check('bar 1: Load A lands paused', await paused());
  check('bar 1: the program saved after A is still in the Library', (await programs()).includes('after A'), await programs());
  // The executor's own look at the three tabs (out/, never shared).
  for (const tab of ['saves', 'settings', 'about']) {
    await menuTab(tab);
    await sleep(200);
    await capture(b, resolve(here, `menu-${tab}.png`));
  }
  check('both saves are still listed', JSON.stringify(await saveNames()) === JSON.stringify(['A', 'B']), await saveNames());
  check('loading A added the game in play to the autosaves', (await autosaves()) === autosBefore + 1, `${autosBefore} then ${await autosaves()}`);
  check('that autosave holds the day left', ((await text('[data-testid="autosaves"] [data-save] .loadout-lines')) ?? '').includes(`day ${dayLeft + 1} `), await text('[data-testid="autosaves"] [data-save] .loadout-lines'));
  await sleep(1500);
  check('a loaded game stays on its day until resumed', (await day()) === dayA);

  // Overwrite is quiet, Rename and Delete (confirmed) work.
  await playDays(5);
  const dayA2 = await day();
  await menuTab('saves');
  await click('[data-save-name="A"] [data-testid="save-overwrite"]', 'overwrite A');
  await sleep(500);
  check('Overwrite shows no notice', !((await text('#notice')) ?? '').trim(), await text('#notice'));
  await click('[data-save-name="B"] [data-testid="save-menu"]', 'B menu');
  await click('[data-save-name="B"] [data-testid="save-rename"]', 'rename B');
  await setInput('[data-save-name="B"] .loadout-rename', 'B2');
  await evaluate(`document.querySelector('[data-save-name="B"] .loadout-rename').dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }))`);
  await waitFor(`!!document.querySelector('[data-save-name="B2"]')`, 'the renamed row');
  check('Rename renames', JSON.stringify(await saveNames()) === JSON.stringify(['A', 'B2']), await saveNames());
  await loadSave('B2');
  check("the renamed save loads to B's day", (await day()) === dayB, `${await day()} vs ${dayB}`);
  await loadSave('A');
  check('the overwritten A loads to its new day', (await day()) === dayA2, `${await day()} vs ${dayA2}`);

  // ---- bar 2: the restart points ---------------------------------------------------------
  const runBefore = await run();
  // A retirement: boredom to its cap, a day played, the summary read.
  await setBoredom(1000000);
  await speed(1);
  await waitFor(`!!document.querySelector('[data-testid="summary"]')`, 'the forced retirement', 30000);
  await clearModals();
  await speed(0);
  check('a retirement started a new run', (await run()) === runBefore + 1, `run ${await run()}`);
  await playDays(12);
  await restart('run');
  check('bar 2: Restart this run lands on the first day of the current run', (await day()) === 0 && (await run()) === runBefore + 1, `run ${await run()}, ${await date()}`);
  check('bar 2: Restart this run lands paused', await paused());
  await playDays(6);
  await restart('timeline');
  check('bar 2: Restart this timeline lands on the first day of the timeline', (await day()) === 0 && (await run()) === runBefore && /^2120, day 1$/.test((await date()) ?? ''), `run ${await run()}, ${await date()}`);
  check('bar 2: Restart this timeline lands paused', await paused());
  await menuTab('saves');
  check("after it, the run's point is the timeline's", (await text('[data-testid="restart-run-when"]')) === (await text('[data-testid="restart-timeline-when"]')), await text('[data-testid="restart-run-when"]'));
  check('the cheated flag aside, a restart leaves no notice of a penalty', !/penalt|cost/i.test((await text('#notice')) ?? ''));
  check('the Library kept its program through the restarts', (await programs()).includes('after A'), await programs());

  // ---- a late game: Act 2 Timeline 4 (the Cortex open), its sizes --------------------------
  await reloaded(async () => {
    await menuTab('saves');
    await click('.saved-checkpoint[data-checkpoint="act2_timeline4"]', 'New game from Act 2 Timeline 4');
  }, 'Act 2 Timeline 4');
  await clearModals();
  await menuTab('saves');
  check("a start on a timeline's first day is both restart points", /^Timeline 4 · 2100, day 1 · Run 1$/.test((await text('[data-testid="restart-timeline-when"]')) ?? '') && (await text('[data-testid="restart-run-when"]')) === (await text('[data-testid="restart-timeline-when"]')), await text('[data-testid="restart-timeline-when"]'));
  await playDays(10);
  await saveAs('T4');
  const sizes = await evaluate(`new Promise((done, fail) => {
    const open = indexedDB.open('helium-hustle');
    open.onerror = () => fail(open.error);
    open.onsuccess = () => {
      const t = open.result.transaction(['meta', 'kv'], 'readonly');
      const metas = t.objectStore('meta').getAll();
      const points = t.objectStore('kv').get('points');
      t.oncomplete = () => {
        const p = JSON.parse(points.result);
        done(JSON.stringify({
          saves: metas.result.map((m) => ({ name: m.name, kind: m.kind, when: m.when, chars: m.size })),
          points: { run: JSON.stringify(p.run).length, timeline: JSON.stringify(p.timeline).length },
          live: localStorage.getItem('hh.save').length,
          libraries: localStorage.getItem('hh.library').length + localStorage.getItem('hh.talents').length,
        }));
      };
    };
  })`);
  const estimate = await evaluate(`navigator.storage.estimate().then((e) => JSON.stringify({ quota: e.quota, usage: e.usage }))`);
  writeFileSync(resolve(here, 'sizes.json'), JSON.stringify({ sizes: JSON.parse(sizes), estimate: JSON.parse(estimate) }, null, 1));
  say('sizes', sizes, estimate);
  // A talent setup, saved from the Cortex.
  await panel('cortex');
  await waitFor(`!!document.querySelector('[data-testid="talents-name"]')`, 'the Talents library');
  await setInput('[data-testid="talents-name"]', 'setup one');
  await click('[data-testid="talents-save-new"]', 'save the talent setup');
  await sleep(300);
  await evaluate(`window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))`);
  check('a talent setup is saved', (await talents()).includes('setup one'), `${await talents()} ${await text('#notice')}`);

  // ---- bar 3: the files ------------------------------------------------------------------
  await saveProgram('second');
  const before = { programs: await programs(), talents: await talents() };
  check('the libraries hold programs and a talent setup before the export', before.programs.length === 2 && before.talents.length === 1, before);
  await menuTab('saves');
  await click('[data-testid="export-libraries"]', 'export libraries');
  const libs = await lastFile('libraries.json');
  await click('[data-testid="export-everything"]', 'export everything');
  await waitFor('window.__files.length > 1', 'the backup file');
  const backup = await lastFile('backup.json');
  const savesBefore = await saveNames();
  const dayBackup = await day();
  say('files', { libraries: libs.text.length, backup: backup.text.length });

  await wipe();
  await clearModals();
  check('Wipe everything leaves no save', (await saveNames()).length === 0 && (await autosaves()) === 0);
  check('Wipe everything leaves empty libraries', (await programs()).length === 0 && (await talents()).length === 0);
  await pickFile('import-libraries', libs.path);
  check('bar 3: Import libraries brings every program and talent setup back', JSON.stringify({ programs: await programs(), talents: await talents() }) === JSON.stringify(before), `${JSON.stringify(await programs())} ${await text('#notice')}`);

  // Importing again: the clashes are listed once, and asked about for the lot.
  await pickFile('import-libraries', libs.path);
  check('a second import lists the clashes once', await exists('[data-testid="library-clash"]'), await text('[data-testid="library-clash"]'));
  await click('[data-testid="library-clash-skip"]', 'skip the clashes');
  check('Skip leaves the libraries as they were', JSON.stringify(await programs()) === JSON.stringify(before.programs), await text('#notice'));
  // A held program changed since the file: Skip keeps the player's, Overwrite takes the file's.
  const lines = () => view(`v.library.find((l) => l.name === 'second').entries.length`);
  const fileLines = await lines();
  for (let i = 0; i <= fileLines; i++) await evaluate(`window.hhDebug.addLine(0, 'buy_land')`);
  await panel('programs');
  await click(`[data-testid="loadout-overwrite-${before.programs.indexOf('second')}"]`, 'overwrite second in the Library');
  await evaluate(`window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))`);
  const mine = await lines();
  check('the held program now differs from the file', mine > 0 && mine !== fileLines, `${mine} lines, the file's ${fileLines}`);
  await pickFile('import-libraries', libs.path);
  await click('[data-testid="library-clash-skip"]', 'skip the clashes');
  check("Skip keeps the player's program", (await lines()) === mine, await text('#notice'));
  await pickFile('import-libraries', libs.path);
  await click('[data-testid="library-clash-overwrite"]', 'overwrite the clashes');
  check("Overwrite takes the file's program", (await lines()) === fileLines, await text('#notice'));

  await wipe();
  await clearModals();
  await pickFile('import-everything', backup.path);
  await reloaded(() => click('[data-testid="backup-replace"]', 'replace everything'), 'the restore');
  check('bar 3: Import everything brings the saves back', JSON.stringify(await saveNames()) === JSON.stringify(savesBefore), await saveNames());
  check('Import everything brings the libraries back', JSON.stringify({ programs: await programs(), talents: await talents() }) === JSON.stringify(before), `${await programs()} ${await talents()}`);
  check('Import everything kept the game it replaced as an autosave', (await autosaves()) >= 1, await autosaves());
  check("Import everything lands on the backup's game, paused", (await day()) === dayBackup && (await paused()), await date());
  await loadSave('A');
  check('a restored save loads', (await day()) === dayA2 && (await paused()), await date());

  // One save out and in.
  await menuTab('saves');
  await evaluate('window.__files.length = 0');
  await click('[data-save-name="A"] [data-testid="save-menu"]', 'A menu');
  await click('[data-save-name="A"] [data-testid="save-export"]', 'export A');
  const one = await lastFile('save-A.json');
  await pickFile('import-save', one.path);
  await waitFor(`!!document.querySelector('[data-save-name="A (2)"]')`, 'the imported row');
  check('Import save adds the file under a free name', (await saveNames()).includes('A (2)'), await saveNames());
  await click('[data-save-name="A (2)"] [data-testid="save-menu"]', 'A (2) menu');
  await click('[data-save-name="A (2)"] [data-testid="save-delete"]', 'delete A (2)');
  check('Delete asks first', (await exists('[data-testid="save-delete-confirm"]')) && (await saveNames()).includes('A (2)'));
  await click('[data-testid="save-delete-confirm"]', 'confirm the delete');
  await waitFor(`!document.querySelector('[data-save-name="A (2)"]')`, 'the row gone');
  check('Delete removes the save', !(await saveNames()).includes('A (2)'), await saveNames());
} catch (e) {
  check('the check ran to its end', false, e?.stack ?? String(e));
}
check('no page error', b.errors.length === 0, b.errors.join(' | ').slice(0, 600));
writeFileSync(resolve(here, 'result.json'), JSON.stringify(results, null, 1));
const failed = results.filter((r) => !r.ok);
say(`${results.length - failed.length}/${results.length} passed`);
b.close();
process.exit(failed.length ? 1 : 0);
