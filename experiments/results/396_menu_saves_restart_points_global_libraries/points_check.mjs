// 396's fourth browser check, against `vite preview`: a save carries its own restart points
// (loaded from a later run, Restart this run goes to the save's run, not the one left), and
// they travel in its file through a wipe; and a browser with no IndexedDB still plays, says
// its saves will not last, and keeps them until the page reloads (a load reloads it: the
// loaded game arrives, the list and the restart points do not).
//   HH_URL=<vite preview> node experiments/results/396_menu_saves_restart_points_global_libraries/points_check.mjs
// Output goes to out/396_.../points/.
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { launch, driver, sleep, q } from '../../../web/scripts/cdp.mjs';

const here = resolve(dirname(fileURLToPath(import.meta.url)), '../../../out/396_menu_saves_restart_points_global_libraries/points');
mkdirSync(here, { recursive: true });
const url = process.env.HH_URL;
if (!url) throw new Error('HH_URL');

const results = [];
const say = (...a) => console.log(a.map((x) => (typeof x === 'string' ? x : JSON.stringify(x))).join(' '));
const check = (name, ok, detail = '') => {
  results.push({ name, ok: !!ok, detail: String(detail) });
  say(ok ? 'PASS' : 'FAIL', name, detail);
};

/** One browser and the helpers over it; `before` is a script for every new document. */
async function session(profile, before = '') {
  const b = await launch({ width: 1600, height: 900, profileRoot: resolve(here, profile) });
  const { evaluate, send } = b;
  const d = driver(b, { url: `${url}?dev`, settle: 700 });
  const { waitFor, click, menuTab, speed, text } = d;
  await send('Page.addScriptToEvaluateOnNewDocument', {
    source: `${before}; window.__files = []; { const make = URL.createObjectURL; URL.createObjectURL = (x) => { try { x.text().then((t) => window.__files.push(t)); } catch {} return make.call(URL, x); }; }`,
  });
  await send('Page.setInterceptFileChooserDialog', { enabled: true });
  await send('DOM.enable');
  const day = () => evaluate(`Number(document.getElementById('day').dataset.day)`);
  const ready = async () => {
    await menuTab('saves');
    await waitFor(`document.querySelector('[data-testid="menu-saves"]')?.dataset.ready === '1'`, 'the saves list');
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
  return {
    b,
    ...d,
    evaluate,
    send,
    day,
    ready,
    reloaded,
    date: () => text('#day'),
    run: async () => Number(((await text('#run')) ?? '').replace(/\D/g, '')),
    paused: () => evaluate(`document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed === '0'`),
    when: async (which) => (await ready(), text(`[data-testid="restart-${which}-when"]`)),
    saveNames: async () => (await ready(), evaluate(`[...document.querySelectorAll('[data-testid="saves"] [data-save-name]')].map((r) => r.dataset.saveName)`)),
    saveAs: async (name) => {
      await menuTab('saves');
      await evaluate(`(() => { const el = document.querySelector('[data-testid="save-name"]'); el.value = ${q(name)}; el.dispatchEvent(new Event('input', { bubbles: true })); })()`);
      await click('[data-testid="save-new"]', `save as ${name}`);
      await waitFor(`!!document.querySelector('[data-save-name=${q(name)}]')`, `save ${name}'s row`);
    },
    newGameFrom: (id) =>
      reloaded(async () => {
        await menuTab('saves');
        await click(`.saved-checkpoint[data-checkpoint="${id}"]`, `New game from ${id}`);
      }, id),
    loadSave: (name) =>
      reloaded(async () => {
        await menuTab('saves');
        await click(`[data-save-name=${q(name)}] [data-testid="save-load"]`, `load ${name}`);
      }, `save ${name}`),
    restart: (which) =>
      reloaded(async () => {
        await menuTab('saves');
        await click(`[data-testid="restart-${which}"]`, `restart ${which}`);
      }, `restart ${which}`),
    playDays: async (n) => {
      const from = await day();
      await speed(10);
      await waitFor(`Number(document.getElementById('day').dataset.day) >= ${from + n}`, `${n} days played`, 60000);
      await speed(0);
    },
    pickFile: async (button, path) => {
      await menuTab('saves');
      await click(`[data-testid="${button}"]`, button);
      const { result } = await send('DOM.getDocument', {});
      const node = await send('DOM.querySelector', { nodeId: result.root.nodeId, selector: '[data-testid="file-input"]' });
      await send('DOM.setFileInputFiles', { files: [path], nodeId: node.result.nodeId });
      await sleep(600);
    },
  };
}

let errors = [];
try {
  // ---- a save carries its restart points --------------------------------------------------
  const s = await session('profile');
  await s.load();
  await s.clearModals();
  await s.newGameFrom('act2_start');
  await s.clearModals();
  const run2 = await s.run();
  await s.playDays(10);
  const dayMid = await s.day();
  const pointMid = await s.when('run');
  await s.saveAs('mid');
  await s.setBoredom(1000000);
  await s.speed(1);
  await s.waitFor(`!!document.querySelector('[data-testid="summary"]')`, 'the forced retirement', 30000);
  await s.clearModals();
  await s.speed(0);
  await s.playDays(5);
  const pointLater = await s.when('run');
  check('the later run has its own point', (await s.run()) === run2 + 1 && pointLater !== pointMid, `${pointMid} then ${pointLater}`);
  await s.loadSave('mid');
  check("a loaded save shows its own run's point", (await s.when('run')) === pointMid && (await s.day()) === dayMid, await s.when('run'));
  await s.restart('run');
  check("Restart this run after the load lands on the save's run, day 1, paused", (await s.day()) === 0 && (await s.run()) === run2 && (await s.paused()), `run ${await s.run()}, ${await s.date()}`);

  // ---- and they travel in its file --------------------------------------------------------
  await s.ready();
  await s.click('[data-save-name="mid"] [data-testid="save-menu"]', 'mid menu');
  await s.click('[data-save-name="mid"] [data-testid="save-export"]', 'export mid');
  await s.waitFor('window.__files.length > 0', 'the file');
  const path = resolve(here, 'mid.json');
  writeFileSync(path, await s.evaluate('window.__files[window.__files.length - 1]'));
  await s.reloaded(async () => {
    await s.menuTab('settings');
    await s.click('[data-testid="wipe-everything"]', 'wipe');
    await s.click('[data-testid="wipe-confirm"]', 'confirm the wipe');
  }, 'the wipe');
  await s.clearModals();
  await s.pickFile('import-save', path);
  await s.waitFor(`!!document.querySelector('[data-save-name="mid"]')`, 'the imported row');
  await s.loadSave('mid');
  check('a save imported after a wipe loads on its day, paused', (await s.day()) === dayMid && (await s.paused()), await s.date());
  check('and has its restart points', (await s.when('run')) === pointMid && (await s.when('timeline')) === pointMid, `${await s.when('run')} / ${await s.when('timeline')}`);
  await s.restart('timeline');
  check('Restart this timeline works from the imported save', (await s.day()) === 0 && (await s.run()) === run2 && (await s.paused()), `run ${await s.run()}, ${await s.date()}`);
  errors = errors.concat(s.b.errors);
  s.b.close();

  // ---- a browser with no IndexedDB ---------------------------------------------------------
  const n = await session('profile-nostore', `Object.defineProperty(window, 'indexedDB', { value: undefined })`);
  await n.load();
  await n.clearModals();
  await n.ready();
  check('with no store the Saves tab says its saves will not last', /no place to keep saves/.test((await n.text('[data-testid="menu-saves"]')) ?? ''), ((await n.text('[data-testid="menu-saves"]')) ?? '').slice(0, 160));
  await n.playDays(5);
  await n.saveAs('held');
  const dayHeld = await n.day();
  check('Save as still works there', (await n.saveNames()).includes('held'));
  await n.playDays(4);
  await n.loadSave('held');
  check('and its save loads, paused', (await n.day()) === dayHeld && (await n.paused()), await n.date());
  check('that load reloaded the page, so the list is empty, as the tab said', (await n.saveNames()).length === 0, await n.text('[data-testid="restart"]'));
  await n.playDays(3);
  const dayOn = await n.day();
  await n.reloaded(() => n.evaluate('location.reload()'), 'a page reload');
  check('the game in play survives a page reload there', (await n.day()) >= dayOn, await n.date());
  errors = errors.concat(n.b.errors);
  n.b.close();
} catch (e) {
  check('the check ran to its end', false, e?.stack ?? String(e));
}
check('no page error', errors.length === 0, errors.join(' | ').slice(0, 600));
writeFileSync(resolve(here, 'result.json'), JSON.stringify(results, null, 1));
const failed = results.filter((r) => !r.ok);
say(`${results.length - failed.length}/${results.length} passed`);
process.exit(failed.length ? 1 : 0);
