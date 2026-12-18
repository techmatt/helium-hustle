// 396's third browser check, the Menu's files and the paths left, against `vite preview`:
// a libraries file with a program line this build does not know still imports and shows
// marked in the editor; files that are not what a button reads are refused and change
// nothing; a backup brings a setting back; with Cheats off only "Start a new career…" is
// offered, and it keeps the game it replaces as an autosave; the rolling autosave lands
// after five minutes of play (the last step: it waits them out).
//   HH_URL=<vite preview> node experiments/results/396_menu_saves_restart_points_global_libraries/files_check.mjs
// Output goes to out/396_.../files/.
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { launch, driver, capture, sleep, q } from '../../../web/scripts/cdp.mjs';

const here = resolve(dirname(fileURLToPath(import.meta.url)), '../../../out/396_menu_saves_restart_points_global_libraries/files');
mkdirSync(here, { recursive: true });
const url = process.env.HH_URL;
if (!url) throw new Error('HH_URL');
const b = await launch({ width: 1600, height: 900, profileRoot: resolve(here, 'profile') });
const { evaluate, send } = b;
const d = driver(b, { url: `${url}?dev`, settle: 700 });
const { waitFor, exists, click, panel, menuTab, clearModals, speed, text, load, setCheats } = d;

const results = [];
const say = (...a) => console.log(a.map((x) => (typeof x === 'string' ? x : JSON.stringify(x))).join(' '));
const check = (name, ok, detail = '') => {
  results.push({ name, ok: !!ok, detail: String(detail) });
  say(ok ? 'PASS' : 'FAIL', name, detail);
};

await send('Page.addScriptToEvaluateOnNewDocument', {
  source: `window.__files = []; { const make = URL.createObjectURL; URL.createObjectURL = (x) => { try { x.text().then((t) => window.__files.push(t)); } catch {} return make.call(URL, x); }; }`,
});
await send('Page.setInterceptFileChooserDialog', { enabled: true });
await send('DOM.enable');

const day = () => evaluate(`Number(document.getElementById('day').dataset.day)`);
const date = () => text('#day');
const view = (expr) => evaluate(`(() => { const v = window.hhDebug.view(); return ${expr}; })()`);
const ready = async () => {
  await menuTab('saves');
  await waitFor(`document.querySelector('[data-testid="menu-saves"]')?.dataset.ready === '1'`, 'the saves list');
};
const saveNames = async () => {
  await ready();
  return evaluate(`[...document.querySelectorAll('[data-testid="saves"] [data-save-name]')].map((r) => r.dataset.saveName)`);
};
const autosaves = async () => {
  await ready();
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
const playDays = async (n) => {
  const from = await day();
  await speed(10);
  await waitFor(`Number(document.getElementById('day').dataset.day) >= ${from + n}`, `${n} days played`, 60000);
  await speed(0);
};
const lastFile = async () => {
  const had = await evaluate('window.__files.length');
  return async () => {
    await waitFor(`window.__files.length > ${had}`, 'the file');
    return evaluate('window.__files[window.__files.length - 1]');
  };
};
const write = (name, textOf) => {
  const path = resolve(here, name);
  writeFileSync(path, typeof textOf === 'string' ? textOf : JSON.stringify(textOf));
  return path;
};
const pickFile = async (button, path) => {
  await menuTab('saves');
  await click(`[data-testid="${button}"]`, button);
  const { result } = await send('DOM.getDocument', {});
  const node = await send('DOM.querySelector', { nodeId: result.root.nodeId, selector: '[data-testid="file-input"]' });
  await send('DOM.setFileInputFiles', { files: [path], nodeId: node.result.nodeId });
  await sleep(600);
};
const notice = async () => ((await text('#notice')) ?? '').trim();

try {
  await load();
  await clearModals();
  await reloaded(async () => {
    await menuTab('saves');
    await click('.saved-checkpoint[data-checkpoint="act2_start"]', 'New game from Act 2 start');
  }, 'Act 2 start');
  await clearModals();

  // ---- a libraries file with a line this build does not know ----------------------------
  const libs = write('libraries-old-line.json', {
    format: 'hh-libraries/1',
    rules_revision: 90,
    programs: [
      { name: 'old lines', entries: [{ op: 'buy_land' }, { op: 'frobnicate', amount: 3 }, { op: 'buy_land' }] },
      { name: 'fine', entries: [{ op: 'buy_land' }] },
    ],
    talents: [],
  });
  await pickFile('import-libraries', libs);
  say('notice:', await notice());
  const lib = await view(`v.library.map((l) => ({ name: l.name, ops: l.entries.map((e) => e.op) }))`);
  const old = lib.find((l) => l.name === 'old lines');
  check('a program with an unknown line still imports', !!old && old.ops.length === 3, lib);
  check('its unknown line is kept as a bad line, the others as they were', !!old && JSON.stringify(old.ops) === JSON.stringify(['buy_land', 'unparsed', 'buy_land']), old?.ops);
  check('the program beside it imports whole', JSON.stringify(lib.find((l) => l.name === 'fine')?.ops) === JSON.stringify(['buy_land']));
  // Loaded from the Library into the editor: the line shows marked.
  await panel('programs');
  const at = lib.findIndex((l) => l.name === 'old lines');
  await evaluate(`[...document.querySelectorAll('[data-loadout="${at}"] button')].find((x) => x.textContent.trim() === 'Load').click()`);
  await sleep(600);
  check('loaded from the Library, the line shows marked in the editor', await exists('[data-unparsed]'), await text('[data-unparsed]'));
  await capture(b, resolve(here, 'old-line.png'));
  await evaluate(`window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))`);
  await evaluate(`document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))`);
  await sleep(300);

  // ---- files a button does not read are refused, and change nothing ---------------------
  await saveAs('keep');
  const before = { saves: await saveNames(), lib: await view(`v.library.map((l) => l.name)`) };
  const garbage = write('garbage.json', 'not json at all {');
  const wrong = write('wrong-kind.json', { format: 'hh-libraries/1', rules_revision: 151, programs: [], talents: [] });
  for (const [button, path, what] of [
    ['import-libraries', garbage, 'Import libraries refuses a file that is not JSON'],
    ['import-save', garbage, 'Import save refuses a file that is not JSON'],
    ['import-everything', garbage, 'Import everything refuses a file that is not JSON'],
    ['import-save', wrong, 'Import save refuses a libraries file'],
    ['import-everything', wrong, 'Import everything refuses a libraries file'],
    ['import-libraries', write('save-as-libs.json', { format: 'hh-save/1', meta: {}, body: {} }), 'Import libraries refuses a save file'],
  ]) {
    await pickFile(button, path);
    const n = await notice();
    const asked = (await exists('[data-testid="backup-confirm"]')) || (await exists('[data-testid="library-clash"]'));
    check(what, n !== '' && !asked, n);
  }
  check('the refused files changed nothing', JSON.stringify({ saves: await saveNames(), lib: await view(`v.library.map((l) => l.name)`) }) === JSON.stringify(before), before);

  // ---- a backup brings a setting back ----------------------------------------------------
  await menuTab('settings');
  await click('[data-theme-pick="dark"]', 'the dark theme');
  check('the theme is dark before the backup', (await evaluate('document.documentElement.dataset.theme')) === 'dark');
  await menuTab('saves');
  const next = await lastFile();
  await click('[data-testid="export-everything"]', 'export everything');
  const backup = write('backup.json', await next());
  await reloaded(async () => {
    await menuTab('settings');
    await click('[data-testid="wipe-everything"]', 'wipe');
    await click('[data-testid="wipe-confirm"]', 'confirm the wipe');
  }, 'the wipe');
  check('Wipe everything puts the theme back', (await evaluate('document.documentElement.dataset.theme')) !== 'dark', await evaluate('document.documentElement.dataset.theme'));
  await reloaded(async () => {
    await pickFile('import-everything', backup);
    await click('[data-testid="backup-replace"]', 'replace with the backup');
  }, 'the backup');
  check('Import everything brings the theme back', (await evaluate('document.documentElement.dataset.theme')) === 'dark', await evaluate('document.documentElement.dataset.theme'));
  check('and the save and the libraries', (await saveNames()).includes('keep') && (await view(`v.library.map((l) => l.name)`)).includes('old lines'), await saveNames());

  // ---- Cheats off: only a new career, and it keeps the game it replaces -------------------
  await playDays(3);
  const dateLeft = await date();
  await setCheats(false);
  await menuTab('saves');
  check('with Cheats off no saved start is offered', !(await exists('.saved-checkpoint')) && (await exists('[data-testid="new-career"]')));
  const autosBefore = await autosaves();
  await click('[data-testid="new-career"]', 'Start a new career…');
  check('a new career asks first', await exists('[data-testid="new-career-confirm"]'), await text('[data-testid="saved-checkpoints"]'));
  await click('[data-testid="new-career-confirm"]', 'confirm the new career');
  await sleep(1500);
  await clearModals();
  check('a new career starts on day 1 of run 1', (await day()) <= 1 && /Run 1|^$/.test((await text('#run')) ?? ''), `${await date()} ${await text('#run')}`);
  check('the game it replaced is kept as an autosave', (await autosaves()) === Math.min(5, autosBefore + 1) && ((await text('[data-testid="autosaves"] [data-save] .loadout-lines')) ?? '').includes(dateLeft.replace(/day (\d+)/, (_, n) => `day ${n}`)), `${autosBefore} then ${await autosaves()}: ${await text('[data-testid="autosaves"] [data-save] .loadout-lines')} (left on ${dateLeft})`);
  check('the libraries stay through a new career', (await view(`v.library.map((l) => l.name)`)).includes('old lines'), await view(`v.library.map((l) => l.name)`));
  check('the saves stay through a new career', (await saveNames()).includes('keep'));

  // ---- the rolling autosave: five minutes of play ----------------------------------------
  const rolled = await autosaves();
  const first = await text('[data-testid="autosaves"] [data-save] .loadout-lines');
  await speed(1);
  const t0 = Date.now();
  let landed = false;
  while (Date.now() - t0 < 6.5 * 60000 && !landed) {
    await sleep(15000);
    await clearModals();
    if ((await evaluate(`document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed`)) === '0') await speed(1);
    landed = (await text('[data-testid="autosaves"] [data-save] .loadout-lines')) !== first;
  }
  await speed(0);
  check('an autosave lands by itself within 6.5 minutes of play', landed, `${Math.round((Date.now() - t0) / 1000)} s; ${rolled} then ${await autosaves()}; newest: ${await text('[data-testid="autosaves"] [data-save] .loadout-lines')}`);
  check('the list never passes five', (await autosaves()) <= 5, await autosaves());
} catch (e) {
  check('the check ran to its end', false, e?.stack ?? String(e));
}
check('no page error', b.errors.length === 0, b.errors.join(' | ').slice(0, 600));
writeFileSync(resolve(here, 'result.json'), JSON.stringify(results, null, 1));
const failed = results.filter((r) => !r.ok);
say(`${results.length - failed.length}/${results.length} passed`);
b.close();
process.exit(failed.length ? 1 : 0);
