// 396's second browser check, the save paths beside the bars, against `vite preview`:
// a page reload mid-run keeps both restart points; a timeline's end replaces both; a save
// stamped with another rules revision loads when its state still reads and is marked
// "older version" (Load disabled) when it does not; a game saved before 396 (only
// `hh.save`, no points stored) loads with no point invented for a run it is partway into.
//   HH_URL=<vite preview> node experiments/results/396_menu_saves_restart_points_global_libraries/paths_check.mjs
// Output goes to out/396_.../paths/.
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { launch, driver, sleep, q } from '../../../web/scripts/cdp.mjs';

const here = resolve(dirname(fileURLToPath(import.meta.url)), '../../../out/396_menu_saves_restart_points_global_libraries/paths');
mkdirSync(here, { recursive: true });
const url = process.env.HH_URL;
if (!url) throw new Error('HH_URL');
const b = await launch({ width: 1600, height: 900, profileRoot: resolve(here, 'profile') });
const { evaluate, send } = b;
const d = driver(b, { url: `${url}?dev`, settle: 700 });
const { waitFor, exists, click, menuTab, clearModals, speed, text, load, heldJump } = d;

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
const paused = () => evaluate(`document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed === '0'`);
const when = async (which) => {
  await menuTab('saves');
  await waitFor(`document.querySelector('[data-testid="menu-saves"]')?.dataset.ready === '1'`, 'the saves list');
  return text(`[data-testid="restart-${which}-when"]`);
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
const newGameFrom = (id) =>
  reloaded(async () => {
    await menuTab('saves');
    await click(`.saved-checkpoint[data-checkpoint="${id}"]`, `New game from ${id}`);
  }, id);
const playDays = async (n) => {
  const from = await day();
  await speed(10);
  await waitFor(`Number(document.getElementById('day').dataset.day) >= ${from + n}`, `${n} days played`, 60000);
  await speed(0);
};
const lastFile = async () => {
  await waitFor('window.__files.length > 0', 'the file');
  return evaluate('window.__files[window.__files.length - 1]');
};
const pickFile = async (button, path) => {
  await menuTab('saves');
  await click(`[data-testid="${button}"]`, button);
  const { result } = await send('DOM.getDocument', {});
  const node = await send('DOM.querySelector', { nodeId: result.root.nodeId, selector: '[data-testid="file-input"]' });
  await send('DOM.setFileInputFiles', { files: [path], nodeId: node.result.nodeId });
  await sleep(600);
};

try {
  await load();
  await clearModals();

  // ---- a reload mid-run keeps the points -------------------------------------------------
  await newGameFrom('act2_start');
  await clearModals();
  await playDays(8);
  const runWhen = await when('run');
  const timelineWhen = await when('timeline');
  const dayMid = await day();
  await reloaded(() => evaluate('location.reload()'), 'a page reload');
  check('a page reload keeps the day', (await day()) >= dayMid, `${dayMid} then ${await day()}`);
  check("a page reload keeps the run's point", (await when('run')) === runWhen, await when('run'));
  check("a page reload keeps the timeline's point", (await when('timeline')) === timelineWhen, await when('timeline'));

  // ---- one save, exported, for the altered copies below ----------------------------------
  await speed(0);
  await saveAs('base');
  const dayBase = await day();
  await click('[data-save-name="base"] [data-testid="save-menu"]', 'base menu');
  await click('[data-save-name="base"] [data-testid="save-export"]', 'export base');
  const file = JSON.parse(await lastFile());
  const variant = (name, change) => {
    const f = JSON.parse(JSON.stringify(file));
    f.meta.name = name;
    change(f);
    const path = resolve(here, `${name}.json`);
    writeFileSync(path, JSON.stringify(f));
    return path;
  };
  // Another revision's stamp on a state this build still reads.
  const reads = variant('reads', (f) => {
    f.meta.revision = 100;
    f.body.save.revision = 100;
  });
  // Another revision's stamp on a state this build cannot read (a field it needs is gone).
  const broken = variant('broken', (f) => {
    f.meta.revision = 100;
    f.body.save.revision = 100;
    const s = JSON.parse(f.body.save.state);
    delete s.resources;
    delete s.run;
    f.body.save.state = JSON.stringify(s);
  });
  await pickFile('import-save', reads);
  await waitFor(`!!document.querySelector('[data-save-name="reads"]')`, 'the reads row');
  await pickFile('import-save', broken);
  await sleep(800);
  const brokenListed = await exists('[data-save-name="broken"]');
  say('after importing the unreadable save:', await text('#notice'), 'listed:', brokenListed);
  if (brokenListed) {
    check('an unreadable save is marked "older version"', await exists('[data-save-name="broken"] [data-testid="save-older"]'), await text('[data-save-name="broken"]'));
    check('an unreadable save cannot be loaded', await evaluate(`document.querySelector('[data-save-name="broken"] [data-testid="save-load"]').disabled`));
    await reloaded(() => evaluate('location.reload()'), 'a page reload');
    await when('run');
    await sleep(1500);
    check('it is still marked after a page reload', await exists('[data-save-name="broken"] [data-testid="save-older"]'), await text('[data-save-name="broken"]'));
  } else {
    check('an unreadable save file is refused with a notice', /older version|cannot read/.test((await text('#notice')) ?? ''), await text('#notice'));
  }
  check('a save of another revision that still reads is not marked', !(await exists('[data-save-name="reads"] [data-testid="save-older"]')), await text('[data-save-name="reads"]'));
  await playDays(5);
  await reloaded(async () => {
    await menuTab('saves');
    await click('[data-save-name="reads"] [data-testid="save-load"]', 'load reads');
  }, 'the reads save');
  check('a save of another revision that still reads loads as it is', (await day()) === dayBase && (await paused()), `${await date()} (saved on day ${dayBase})`);

  // ---- a timeline's end replaces both points ---------------------------------------------
  await newGameFrom('act2_timeline4');
  await clearModals();
  const t4 = await when('timeline');
  let ended = false;
  for (let i = 0; i < 90 && !ended; i++) {
    await heldJump(365);
    await clearModals({
      on: async (kind) => {
        if (kind === 'timeline-summary') ended = true;
      },
    });
  }
  await clearModals();
  await speed(0);
  if (!ended) check('a timeline ended within 90 jumped years', false, await date());
  else {
    const t5 = await when('timeline');
    const r5 = await when('run');
    check("a new timeline replaces the timeline's point", t5 !== t4 && /^Timeline 5 /.test(t5 ?? ''), `${t4} then ${t5}`);
    check("a new timeline replaces the run's point with the same day", r5 === t5, r5);
    await playDays(5);
    await reloaded(async () => {
      await menuTab('saves');
      await click('[data-testid="restart-timeline"]', 'restart timeline');
    }, 'restart timeline');
    check('Restart this timeline lands on the new timeline\'s first day, paused', (await day()) === 0 && (await paused()) && (await when('timeline')) === t5, `${await date()}; ${await when('timeline')}`);
  }

  // ---- a game saved before 396: only hh.save, no stored points ---------------------------
  await reloaded(async () => {
    await menuTab('settings');
    await click('[data-testid="wipe-everything"]', 'wipe');
    await click('[data-testid="wipe-confirm"]', 'confirm the wipe');
  }, 'the wipe');
  const old = { ...file.body.save };
  await reloaded(async () => {
    // The page writes hh.save as it hides: write ours after that, from the next document.
    await send('Page.addScriptToEvaluateOnNewDocument', {
      source: `if (!sessionStorage.getItem('pre396')) { sessionStorage.setItem('pre396', '1'); localStorage.setItem('hh.save', ${JSON.stringify(JSON.stringify(old))}); }`,
    });
    await evaluate('location.reload()');
  }, 'a pre-396 save');
  await clearModals();
  check('a game saved before 396 loads on its day', (await day()) >= dayBase, `${await date()} (saved on day ${dayBase})`);
  await menuTab('saves');
  await waitFor(`document.querySelector('[data-testid="menu-saves"]')?.dataset.ready === '1'`, 'the saves list');
  check('partway into a run it has no run point, and says so', await evaluate(`document.querySelector('[data-testid="restart-run"]').disabled`), await text('[data-testid="restart"]'));
} catch (e) {
  check('the check ran to its end', false, e?.stack ?? String(e));
}
check('no page error', b.errors.length === 0, b.errors.join(' | ').slice(0, 600));
writeFileSync(resolve(here, 'result.json'), JSON.stringify(results, null, 1));
const failed = results.filter((r) => !r.ok);
say(`${results.length - failed.length}/${results.length} passed`);
b.close();
process.exit(failed.length ? 1 : 0);
