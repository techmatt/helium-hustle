// 399's bug hunt driver: the Menu (396), the game in play's storage (398) and the Programs
// load block and pad commands (393, 395, 398), driven hard through the page's own controls,
// with qa's in-page AUDIT at each screen. Against `vite preview` (HH_URL):
//   HH_URL=<vite preview> HH_ONLY=ABCDE node experiments/results/399_bug_hunt/hunt.mjs
// HH_WIDTH (default 1280), HH_THEME (light|dark). Output (shots, result.json) goes to
// out/399_bug_hunt/hunt/<width>-<theme>/. Steps:
//  A  the Menu's three tabs with many saves (long names, an older one, the "…" menu, a
//     delete's confirmation, the wipe's): audited and shot
//  B  odd input on saves: a double-clicked Load, Load then Restart at once, a save made at
//     10x loads at its day, saving and reloading at once, a name of spaces
//  C  storage: reloads at 10x keep every action; a second tab takes over, plays, and the
//     first reloads to its game; Wipe everything empties IndexedDB and localStorage; a
//     `hh.save` whose stored actions are gone
//  D  Programs: a Text draft (running) against the Library's Load and a restart point; pad
//     commands typed in Text
//  E  files: Import everything twice, a save imported then loaded, the libraries file round trip
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { launch, driver, capture, sleep, q } from '../../../web/scripts/cdp.mjs';
import { AUDIT } from '../../../web/scripts/audit.mjs';

const WIDTH = Number(process.env.HH_WIDTH ?? 1280);
const THEME = process.env.HH_THEME ?? 'light';
const ONLY = process.env.HH_ONLY ?? 'ABCDE';
const here = resolve(dirname(fileURLToPath(import.meta.url)), `../../../out/399_bug_hunt/hunt/${WIDTH}-${THEME}`);
mkdirSync(here, { recursive: true });
const url = process.env.HH_URL;
if (!url) throw new Error('HH_URL');
const b = await launch({ width: WIDTH, height: WIDTH >= 1920 ? 1080 : 800, emulate: true, profileRoot: resolve(here, 'profile'), log: true });
const { evaluate, send, errors } = b;
const d = driver(b, { url: `${url}?dev`, settle: 700, readyMs: 40000 });
const { waitFor, exists, click, panel, menuTab, clearModals, speed, text, load, debugMenu } = d;

const results = [];
const say = (...a) => console.log(a.map((x) => (typeof x === 'string' ? x : JSON.stringify(x))).join(' '));
const check = (step, name, ok, detail = '') => {
  results.push({ step, name, ok: !!ok, detail: typeof detail === 'string' ? detail : JSON.stringify(detail) });
  say(ok ? 'PASS' : 'FAIL', `${step}:`, name, typeof detail === 'string' ? detail : JSON.stringify(detail));
};
let shotN = 0;
const shot = async (name) => {
  const file = resolve(here, `${String(++shotN).padStart(2, '0')}-${name}.png`);
  await capture(b, file).catch((e) => say('shot failed', name, String(e)));
};
const audit = async (step, where) => {
  const found = (await evaluate(AUDIT)) ?? [];
  check(step, `audit ${where}`, found.length === 0, found.slice(0, 8));
  return found;
};

await send('Page.addScriptToEvaluateOnNewDocument', {
  source: `window.__files = []; { const make = URL.createObjectURL; URL.createObjectURL = (x) => { try { x.text().then((t) => window.__files.push(t)); } catch {} return make.call(URL, x); }; }
  try { localStorage.setItem('hh-theme', ${q(THEME)}); } catch {}`,
});
await send('Page.setInterceptFileChooserDialog', { enabled: true });
await send('DOM.enable');

const day = () => evaluate(`Number(document.getElementById('day').dataset.day)`);
const date = () => text('#day');
const notice = async () => ((await text('#notice')) ?? '').trim();
const paused = () => evaluate(`document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed === '0'`);
const actions = () => evaluate('window.hhDebug.actionCount()');
const debugInfo = async () => {
  await debugMenu();
  const t = (await text('#debug-info')) ?? '';
  const m = /(\d+) actions · fingerprint (\S+)/.exec(t);
  return m ? { actions: Number(m[1]), fingerprint: m[2] } : { actions: -1, fingerprint: `unread: ${t}` };
};
const setInput = (sel, value) =>
  evaluate(`(() => { const el = document.querySelector(${q(sel)}); el.value = ${q(value)}; el.dispatchEvent(new Event('input', { bubbles: true })); })()`);
const savesReady = async () => {
  await menuTab('saves');
  await waitFor(`document.querySelector('[data-testid="menu-saves"]')?.dataset.ready === '1'`, 'the saves list');
};
const saveNames = async () => {
  await savesReady();
  return evaluate(`[...document.querySelectorAll('[data-testid="saves"] [data-save-name]')].map((r) => r.dataset.saveName)`);
};
const autosaveCount = async () => {
  await savesReady();
  return evaluate(`document.querySelectorAll('[data-testid="autosaves"] [data-save]').length`);
};
const saveAs = async (name) => {
  await savesReady();
  await setInput('[data-testid="save-name"]', name);
  await click('[data-testid="save-new"]', `save as ${name}`);
  await waitFor(`!!document.querySelector('[data-save-name=${q(name.trim())}]')`, `save ${name}'s row`);
};
const reloaded = async (go, what, ms = 60000) => {
  await evaluate('window.__stale = true');
  await go();
  for (const end = Date.now() + ms; ; await sleep(100)) {
    if (Date.now() > end) throw new Error(`timed out waiting for ${what}: ${await notice().catch(() => '')}`);
    const ok = await evaluate(`!window.__stale && !!document.querySelector('.nav-tile') && !!document.getElementById('day')`).catch(() => false);
    if (ok) break;
  }
  await sleep(800);
};
const reload = () => reloaded(() => send('Page.reload', {}), 'a reload');
const fromCheckpoint = (id) =>
  reloaded(async () => {
    await savesReady();
    await click(`.saved-checkpoint[data-checkpoint="${id}"]`, `New game from ${id}`);
  }, id);
const playDays = async (n, at = 10) => {
  const from = await day();
  await speed(at);
  await waitFor(`Number(document.getElementById('day').dataset.day) >= ${from + n}`, `${n} days played`, 90000);
  await speed(0);
};
const lastFile = async (name) => {
  await waitFor('window.__files.length > 0', `the ${name} file`);
  const t = await evaluate('window.__files[window.__files.length - 1]');
  const path = resolve(here, name);
  writeFileSync(path, t);
  return { path, text: t };
};
const pickFile = async (button, path) => {
  await savesReady();
  await click(`[data-testid="${button}"]`, button);
  const { result } = await send('DOM.getDocument', {});
  const node = await send('DOM.querySelector', { nodeId: result.root.nodeId, selector: '[data-testid="file-input"]' });
  await send('DOM.setFileInputFiles', { files: [path], nodeId: node.result.nodeId });
  await sleep(600);
};
const wipe = () =>
  reloaded(async () => {
    await menuTab('settings');
    await click('[data-testid="wipe-everything"]', 'wipe');
    await click('[data-testid="wipe-confirm"]', 'confirm the wipe');
  }, 'the wipe');
/** What the browser holds: localStorage keys, IndexedDB stores' counts. */
const held = () =>
  evaluate(`new Promise((done) => {
    const ls = Object.keys(localStorage).sort();
    const open = indexedDB.open('helium-hustle');
    open.onerror = () => done(JSON.stringify({ ls, error: String(open.error) }));
    open.onsuccess = () => {
      const db = open.result;
      const names = [...db.objectStoreNames];
      const out = { ls, stores: {} };
      if (names.length === 0) { db.close(); return done(JSON.stringify(out)); }
      const tx = db.transaction(names, 'readonly');
      let left = names.length;
      for (const n of names) {
        const r = tx.objectStore(n).getAllKeys();
        r.onsuccess = () => { out.stores[n] = r.result.map(String); if (--left === 0) { db.close(); done(JSON.stringify(out)); } };
      }
    };
  })`).then(JSON.parse);
const errorsSince = (n) => errors.slice(n).filter((e) => !/favicon|play log|playlog|ERR_CONNECTION_REFUSED|net::/.test(String(e)));

async function stepA() {
  const S = 'A';
  await fromCheckpoint('act2_timeline4');
  await clearModals();
  await speed(0);
  const names = [
    'Before the fall',
    'A very long save name that keeps on going past what the row has room for, really',
    'Ünïcödé — 日本語 🚀',
    'x',
    '   padded   ',
    'Timeline 4 day 1',
    'Plan B',
    'Plan C',
  ];
  for (const n of names) await saveAs(n);
  const got = await saveNames();
  check(S, 'every save listed', names.every((n) => got.includes(n.trim()) || got.includes(n)), got);
  await playDays(3);
  for (const tab of ['saves', 'settings', 'about']) {
    await menuTab(tab);
    await sleep(300);
    await audit(S, `Menu ${tab}`);
    await shot(`menu-${tab}`);
  }
  await savesReady();
  // The "…" menu on the long name's row, and a delete's confirmation.
  const long = names[1];
  await click(`[data-save-name=${q(long)}] [data-testid="save-menu"]`, 'the long row menu');
  await sleep(200);
  await audit(S, 'a save row menu open');
  await shot('save-row-menu');
  await click(`[data-save-name=${q(long)}] [data-testid="save-delete"]`, 'delete');
  await sleep(200);
  await audit(S, 'a delete confirmation');
  await shot('save-delete-confirm');
  await click(`[data-save-name=${q(long)}] [data-testid="save-delete-confirm"]`, 'confirm delete');
  await sleep(300);
  check(S, 'the deleted save is gone', !(await saveNames()).includes(long));
  // Rename onto a held name is refused.
  await menuTab('settings');
  await click('[data-testid="wipe-everything"]', 'wipe');
  await sleep(200);
  await audit(S, 'the wipe confirmation');
  await shot('wipe-confirm');
  // Leave it unconfirmed: switch tabs and back; the confirmation should not linger armed.
  await menuTab('saves');
  await menuTab('settings');
  check(S, 'an unconfirmed wipe is not left armed after a tab switch', !(await exists('[data-testid="wipe-confirm"]')), '');
}

async function stepB() {
  const S = 'B';
  await fromCheckpoint('act2_start');
  await clearModals();
  await playDays(5);
  await saveAs('B1');
  const dayB1 = await day();
  await playDays(5);
  const autoBefore = await autosaveCount();
  // A double-clicked Load: one reload, one autosave.
  await reloaded(async () => {
    await savesReady();
    await evaluate(`(() => { const b = document.querySelector('[data-save-name="B1"] [data-testid="save-load"]'); b.click(); b.click(); })()`);
  }, 'double-clicked load');
  await clearModals();
  check(S, 'a double-clicked Load lands on the save', (await day()) === dayB1 && (await paused()), `${await date()} want day ${dayB1}`);
  const autoAfter = await autosaveCount();
  check(S, 'a double-clicked Load writes one autosave', autoAfter === Math.min(autoBefore + 1, 5), `${autoBefore} -> ${autoAfter}`);
  // Load then Restart at once.
  await playDays(3);
  await reloaded(async () => {
    await savesReady();
    await evaluate(`(() => { document.querySelector('[data-save-name="B1"] [data-testid="save-load"]').click(); document.querySelector('[data-testid="restart-run"]')?.click(); })()`);
  }, 'load then restart');
  await clearModals();
  const n0 = await notice();
  check(S, 'load then restart lands somewhere sound, paused', (await paused()) && !/could not|failed/i.test(n0), `${await date()} notice: ${n0}`);
  // A save made while running at 10x loads at the day it names.
  await speed(10);
  await sleep(1500);
  await savesReady();
  await setInput('[data-testid="save-name"]', 'running');
  await click('[data-testid="save-new"]', 'save running');
  const dayRun = await day();
  await sleep(1500);
  await speed(0);
  await reloaded(async () => {
    await savesReady();
    await click('[data-save-name="running"] [data-testid="save-load"]', 'load running');
  }, 'load running');
  await clearModals();
  const dayGot = await day();
  check(S, 'a save made at 10x loads within a day of when Save was clicked', Math.abs(dayGot - dayRun) <= 1, `clicked at ${dayRun}, loaded ${dayGot}`);
  // Save, then reload at once: the save is there.
  await saveAs('just before reload');
  await reload();
  check(S, 'a save made just before a reload survives it', (await saveNames()).includes('just before reload'));
  // A name of spaces is refused.
  await savesReady();
  await setInput('[data-testid="save-name"]', '    ');
  check(S, 'a name of spaces cannot be saved', await evaluate(`document.querySelector('[data-testid="save-new"]').disabled`));
  // Enter in the name box.
  await setInput('[data-testid="save-name"]', 'by enter');
  await evaluate(`document.querySelector('[data-testid="save-name"]').dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }))`);
  await sleep(500);
  check(S, 'Enter in the name box saves', (await saveNames()).includes('by enter'), '');
  // Keys typed in the name box don't drive the game (Space = pause, 1-5 speeds).
  await speed(1);
  await evaluate(`(() => { const el = document.querySelector('[data-testid="save-name"]'); el.focus(); for (const k of [' ', '3']) el.dispatchEvent(new KeyboardEvent('keydown', { key: k, bubbles: true })); })()`);
  await sleep(300);
  const sp = await evaluate(`document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed`);
  check(S, 'Space and digits typed in the save name leave the speed', sp === '1', `speed ${sp}`);
  await speed(0);
}

async function stepC() {
  const S = 'C';
  await fromCheckpoint('act2_start');
  await clearModals();
  // Reloads mid-play at 10x keep every action and the fingerprint.
  for (let i = 0; i < 4; i++) {
    await speed(10);
    await evaluate(`(() => { for (let i = 0; i < 300; i++) window.hhDebug.cheat({ kind: 'grant', resource: 'credits', amount: '1' }); })()`);
    await sleep(1200);
    await speed(0);
    await sleep(300);
    const a = await debugInfo();
    await reload();
    await clearModals();
    const b2 = await debugInfo();
    check(S, `reload ${i + 1} keeps every action and the fingerprint`, a.actions === b2.actions && a.fingerprint === b2.fingerprint, `${JSON.stringify(a)} -> ${JSON.stringify(b2)}`);
  }
  // A reload while running at 10x (no pause first): nothing set aside, no notice.
  await speed(10);
  await evaluate(`(() => { for (let i = 0; i < 1200; i++) window.hhDebug.cheat({ kind: 'grant', resource: 'credits', amount: '1' }); })()`);
  await reload();
  await clearModals();
  const nr = await notice();
  check(S, 'a reload at 10x right after 1,200 actions loads with no notice', !/could not|set aside|failed/i.test(nr), nr);
  const aside = await evaluate(`JSON.parse(localStorage.getItem('hh.save.aside') ?? '[]').length`);
  check(S, 'nothing set aside', aside === 0, String(aside));
  await speed(0);
  // A second tab.
  const a1 = await debugInfo();
  const tgt = await send('Target.createTarget', { url: `${url}?dev` });
  await sleep(6000);
  const n1 = await notice();
  check(S, 'the first tab stands down when a second opens', /another tab/i.test(n1), n1);
  await send('Target.closeTarget', { targetId: tgt.result.targetId });
  await sleep(500);
  await reload();
  await clearModals();
  const a2 = await debugInfo();
  check(S, 'after the second tab closes, a reload of the first has every action', a2.actions >= a1.actions && !/could not|set aside/i.test(await notice()), `${JSON.stringify(a1)} -> ${JSON.stringify(a2)}`);
  // hh.save whose stored chunks are gone (the IndexedDB store cleared by the browser).
  await speed(0);
  await sleep(800);
  await evaluate(`new Promise((done) => { const o = indexedDB.open('helium-hustle'); o.onsuccess = () => { const tx = o.result.transaction(['actions'], 'readwrite'); tx.objectStore('actions').clear(); tx.oncomplete = () => { o.result.close(); done(1); }; }; })`);
  const stored = await evaluate(`JSON.parse(localStorage.getItem('hh.save')).actionsStored`);
  // A reload now: the page must not write the save over with a fresh game silently.
  const errN = errors.length;
  await evaluate(`window.__noSave = 1`);
  await reloaded(() => evaluate(`location.reload()`), 'a reload with the chunks gone').catch((e) => check(S, 'page comes up with chunks gone', false, String(e)));
  await sleep(1000);
  const n2 = await notice();
  check(S, `a save whose ${stored} stored actions are gone says so`, n2.length > 0, n2);
  const h = await held();
  say('held after chunks gone', JSON.stringify({ ls: h.ls, stores: Object.fromEntries(Object.entries(h.stores ?? {}).map(([k, v]) => [k, v.length])) }));
  await shot('chunks-gone');
  check(S, 'no page error with the chunks gone', errorsSince(errN).length === 0, errorsSince(errN));
  // Wipe everything empties both stores.
  await saveAs('to wipe');
  await wipe();
  await clearModals();
  const w = await held();
  const keptLs = w.ls.filter((k) => !/^hh-skip-intro$|^hh-theme$/.test(k));
  const keptDb = Object.entries(w.stores ?? {}).filter(([, v]) => v.length > 0).map(([k, v]) => `${k}:${v.length}`);
  say('after wipe', JSON.stringify({ ls: w.ls, keptDb }));
  check(S, 'after Wipe everything no save is listed', (await saveNames()).length === 0);
  // The new game's own: its action chunk and its restart points (kv), no save rows.
  check(S, 'after Wipe everything IndexedDB holds only the new game', !(w.stores?.meta?.length) && !(w.stores?.body?.length) && (w.stores?.actions?.length ?? 0) <= 1, keptDb);
  void keptLs;
}

async function stepD() {
  const S = 'D';
  await fromCheckpoint('act2_start');
  await clearModals();
  await speed(0);
  // A program saved to the Library from Program A.
  await evaluate(`window.hhDebug.addLine(0, 'buy_land')`);
  await panel('programs');
  await setInput('[data-testid="loadout-name"]', 'lib one');
  await click('[data-testid="loadout-save-new"]', 'save lib one');
  await sleep(300);
  await audit(S, 'Programs with a library row');
  await shot('programs');
  // Text mode, a draft typed while running.
  const textTab = await exists('[data-testid="mode-text"]');
  check(S, 'Text mode switch found', textTab);
  if (textTab) {
    await click('[data-testid="mode-text"]', 'text mode');
    await speed(1);
    await evaluate(`(() => { const t = document.querySelector('textarea'); t.focus(); t.value = t.value + '\\nbuy land\\nload pads\\nlaunch pads 2x\\n'; t.dispatchEvent(new Event('input', { bubbles: true })); })()`);
    await sleep(800);
    const draft = await evaluate('window.hhDebug.program(0)?.draft');
    check(S, 'a Text edit while running is a draft', draft === true, String(draft));
    await audit(S, 'Text mode with a draft');
    await shot('text-draft');
    // The Library's Load into the drafted tab overwrites it, the draft too (395's ruling: a
    // manual Load is never blocked), and stays loaded past a speed change.
    const loadBtn = await exists('[data-testid="loadout-load-0"]');
    if (loadBtn) {
      await click('[data-testid="loadout-load-0"]', 'library load into A');
      await sleep(500);
      const t = await evaluate(`document.querySelector('textarea')?.value ?? ''`);
      const eng = await evaluate(`JSON.stringify(window.hhDebug.program(0).entries)`);
      check(S, 'a Library Load over a Text draft shows the loaded lines', !/load pads/.test(t) && eng === '[{"op":"buy_land"}]', `text: ${JSON.stringify(t.slice(0, 120))} engine: ${eng}`);
      check(S, 'a Library Load clears the draft flag', (await evaluate('window.hhDebug.program(0).draft')) === false);
      await speed(3);
      await sleep(400);
      const eng2 = await evaluate(`JSON.stringify(window.hhDebug.program(0).entries)`);
      check(S, 'the loaded lines stay past a speed change', eng2 === '[{"op":"buy_land"}]', eng2);
      await shot('library-load-over-draft');
      // Save as with an unapplied draft saves the lines on screen.
      await evaluate(`(() => { const t = document.querySelector('textarea'); t.focus(); t.value = t.value + '\\nbuy land\\nbuy land\\n'; t.dispatchEvent(new Event('input', { bubbles: true })); })()`);
      await sleep(300);
      await setInput('[data-testid="loadout-name"]', 'from draft');
      await click('[data-testid="loadout-save-new"]', 'save from draft');
      await sleep(300);
      const saved = await evaluate(`(window.hhDebug.view().library.find((l) => l.name === 'from draft')?.entries.length) ?? -1`);
      check(S, 'Library Save with a Text draft saves the lines on screen', saved === 3, `saved ${saved} lines`);
      // A space typed while running sets no draft flag (no action recorded for it).
      const a0 = await actions();
      await evaluate(`(() => { const t = document.querySelector('textarea'); t.value = t.value.replace('buy land', 'buy  land'); t.dispatchEvent(new Event('input', { bubbles: true })); })()`);
      await sleep(400);
      const a1 = await actions();
      check(S, 'a space typed while running records no draft actions', a1 === a0, `${a0} -> ${a1}`);
    }
    // Apply and read the engine's lines.
    const apply = await exists('[data-testid="text-editor-apply"]');
    if (apply) {
      await click('[data-testid="text-editor-apply"]', 'apply');
      await sleep(500);
      const lines = await evaluate(`JSON.stringify(window.hhDebug.program(0)?.lines ?? window.hhDebug.program(0))`);
      say('lines after apply', lines?.slice(0, 400));
    }
    // Restart this run with a draft: back on day 0, no draft.
    await evaluate(`(() => { const t = document.querySelector('textarea'); if (!t) return; t.value = t.value + '\\nbuy land\\n'; t.dispatchEvent(new Event('input', { bubbles: true })); })()`);
    await sleep(400);
    await speed(0);
    await reloaded(async () => {
      await savesReady();
      await click('[data-testid="restart-run"]', 'restart run');
    }, 'restart run');
    await clearModals();
    check(S, 'after Restart this run no tab is a draft', !(await evaluate('window.hhDebug.view().programs.some((p) => p.draft)')));
  }
}

async function stepE() {
  const S = 'E';
  await fromCheckpoint('act2_start');
  await clearModals();
  await saveAs('E1');
  await savesReady();
  await click('[data-testid="export-everything"]', 'export everything');
  const backup = await lastFile('backup.json');
  check(S, 'a backup file is made', backup.text.length > 1000, String(backup.text.length));
  // Import it twice in a row.
  for (let i = 0; i < 2; i++) {
    await reloaded(async () => {
      await pickFile('import-everything', backup.path);
      await click('[data-testid="backup-replace"]', 'replace');
    }, `import everything ${i + 1}`);
    await clearModals();
    const names = await saveNames();
    check(S, `import everything ${i + 1}: the save list is the backup's`, names.filter((n) => n === 'E1').length === 1, names);
  }
  // Export one save, import it, load the copy.
  await savesReady();
  await click('[data-save-name="E1"] [data-testid="save-menu"]', 'E1 menu');
  await click('[data-save-name="E1"] [data-testid="save-export"]', 'export E1');
  const one = await lastFile('e1.json');
  await pickFile('import-save', one.path);
  const names = await saveNames();
  check(S, 'an imported save is listed under a new name', names.includes('E1 (2)'), names);
  await reloaded(async () => {
    await savesReady();
    await click('[data-save-name="E1 (2)"] [data-testid="save-load"]', 'load E1 (2)');
  }, 'load E1 (2)');
  await clearModals();
  check(S, 'the imported save loads with no notice of trouble', !/could not|failed/i.test(await notice()), await notice());
}

/** Program A's Text area: its value, selection and the colored copy's lines lined up. */
const area = (expr) => evaluate(`(() => { const a = document.querySelector('[data-testid="text-editor-area"]'); return ${expr}; })()`);
const typeText = (value) =>
  area(`(a.focus(), a.value = ${q(value)}, a.dispatchEvent(new Event('input', { bubbles: true })), true)`);
/** Where the colored copy's line k sits against the text area's line k (px off, top and the
 * line's right end), after the text area is scrolled to (top, left). */
const alignment = (top, left) =>
  evaluate(`(async () => {
    const a = document.querySelector('[data-testid="text-editor-area"]');
    const pre = document.querySelector('[data-testid="text-editor-colors"]');
    const gutter = document.querySelector('.te-gutter');
    a.scrollTop = ${top}; a.scrollLeft = ${left}; a.dispatchEvent(new Event('scroll'));
    await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
    const cs = getComputedStyle(a);
    const line = parseFloat(cs.lineHeight), pad = parseFloat(cs.paddingTop), ar = a.getBoundingClientRect();
    const lines = [...pre.querySelectorAll('.te-cline')];
    const canvas = document.createElement('canvas').getContext('2d');
    canvas.font = cs.fontSize + ' ' + cs.fontFamily;
    let worstTop = 0, worstRight = 0, worstGutter = 0, worstLine = -1, worstHtml = '';
    const rows = gutter ? [...gutter.querySelectorAll('.te-row')] : [];
    const text = a.value.split('\\n');
    lines.forEach((el, k) => {
      const want = ar.top + pad + k * line - a.scrollTop;
      const got = el.getBoundingClientRect().top;
      if (want > ar.top && want < ar.bottom - line) {
        worstTop = Math.max(worstTop, Math.abs(got - want));
        if (rows[k]) worstGutter = Math.max(worstGutter, Math.abs(rows[k].getBoundingClientRect().top - want));
        // The line's drawn text against the same text measured in the text area's font.
        const range = document.createRange(); range.selectNodeContents(el);
        const rects = [...range.getClientRects()].filter((r) => r.width > 0);
        if (rects.length && text[k].trim()) {
          const drawn = Math.max(...rects.map((r) => r.right)) - el.getBoundingClientRect().left;
          const measured = canvas.measureText(text[k]).width;
          if (Math.abs(drawn - measured) > worstRight) { worstLine = k; worstHtml = el.innerHTML.slice(0, 200) + ' drawn ' + drawn.toFixed(1) + ' measured ' + measured.toFixed(1); }
          worstRight = Math.max(worstRight, Math.abs(drawn - measured));
        }
      }
    });
    return { worstTop, worstRight, worstGutter, worstLine, worstHtml, preTop: pre.scrollTop, areaTop: a.scrollTop, preLeft: pre.scrollLeft, areaLeft: a.scrollLeft, lines: lines.length };
  })()`);

async function stepF() {
  const S = 'F';
  await fromCheckpoint('act2_start');
  await clearModals();
  await speed(0);
  await evaluate(`window.hhDebug.addLine(0, 'buy_land')`);
  await panel('programs');
  await click('[data-testid="mode-text"]', 'text mode');
  await sleep(300);
  // A long program in every color, with a comment, a variable and a long line.
  const body = [];
  body.push('# a note in italics, with ≥ and × and ünïcode');
  for (let i = 0; i < 70; i++) {
    body.push(i % 7 === 0 ? `if credits > ${1000 + i}` : i % 7 === 1 ? '  buy land up to 60' : i % 7 === 2 ? 'else' : i % 7 === 3 ? '  2x launch pads' : i % 7 === 4 ? 'load pads helium-3' : i % 7 === 5 ? '# a long note that runs on and on past the width of the panel, far to the right of it all' : 'while energy < 50%');
  }
  body.push('  sell cloud compute');
  await typeText(body.join('\n'));
  await sleep(900);
  await audit(S, 'Text mode, a long program');
  await shot('text-long');
  for (const [top, left, where] of [[0, 0, 'top'], [600, 0, 'mid'], [1e6, 0, 'bottom'], [0, 1e6, 'right'], [1e6, 1e6, 'bottom right']]) {
    const al = await alignment(top, left);
    check(S, `colors and gutter line up with the text at the ${where}`, al.worstTop < 1.5 && al.worstGutter < 1.5 && al.worstRight < 2 && Math.abs(al.preTop - al.areaTop) < 1 && Math.abs(al.preLeft - al.areaLeft) < 1, al);
    if (where === 'bottom right') await shot('text-scrolled');
  }
  const status = (await text('[data-testid="text-editor-status"]')) ?? '';
  say('status', status);
  // Pad commands and up-to read green when unlocked (Act 2's start: pads open?).
  const reds = await evaluate(`[...document.querySelectorAll('.te-cline[data-red]')].map((e) => e.textContent).slice(0, 5)`);
  check(S, 'the long program has no red line', reds.length === 0, reds);
  // Tab over three selected lines indents each; Shift+Tab takes it back; the text is unchanged after.
  const before = await area('a.value');
  await area(`(a.focus(), a.setSelectionRange(a.value.indexOf('\\n') + 1, a.value.split('\\n').slice(0, 4).join('\\n').length), true)`);
  await send('Input.dispatchKeyEvent', { type: 'keyDown', key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9 });
  await send('Input.dispatchKeyEvent', { type: 'keyUp', key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9 });
  await sleep(100);
  const tabbed = await area('a.value');
  const sel = await area('[a.selectionStart, a.selectionEnd]');
  check(S, 'Tab indents the three selected lines by two spaces', tabbed.split('\n').slice(1, 4).every((l, i) => l === '  ' + before.split('\n')[i + 1]) && tabbed.split('\n')[0] === before.split('\n')[0], tabbed.split('\n').slice(0, 4));
  check(S, 'the selection stays on the indented lines', sel[1] - sel[0] > 10, sel);
  await send('Input.dispatchKeyEvent', { type: 'keyDown', key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9, modifiers: 8 });
  await send('Input.dispatchKeyEvent', { type: 'keyUp', key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9, modifiers: 8 });
  await sleep(100);
  check(S, 'Shift+Tab takes it back', (await area('a.value')) === before);
  // Ctrl+Z after Tab undoes it (insertText keeps the browser's undo).
  await send('Input.dispatchKeyEvent', { type: 'keyDown', key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9 });
  await send('Input.dispatchKeyEvent', { type: 'keyUp', key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9 });
  await sleep(50);
  await send('Input.dispatchKeyEvent', { type: 'keyDown', key: 'z', code: 'KeyZ', windowsVirtualKeyCode: 90, modifiers: 2 });
  await send('Input.dispatchKeyEvent', { type: 'keyUp', key: 'z', code: 'KeyZ', windowsVirtualKeyCode: 90, modifiers: 2 });
  await sleep(100);
  check(S, 'Ctrl+Z undoes a Tab', (await area('a.value')) === before, (await area('a.value')).split('\n').slice(0, 3));
  // Paused auto-apply: after typing stops the program holds the text; "Applied".
  await sleep(600);
  const applied = await evaluate(`document.querySelector('[data-testid="text-editor-apply"]').textContent`);
  const nEntries = await evaluate('window.hhDebug.program(0).entries.length');
  check(S, 'paused, the text applies itself', applied === 'Applied' && nEntries > 50, `${applied}, ${nEntries} entries`);
  // Typing speed: a keystroke in the long program until the next two frames.
  const times = [];
  for (let i = 0; i < 12; i++) {
    times.push(await evaluate(`new Promise((done) => { const a = document.querySelector('[data-testid="text-editor-area"]'); const t0 = performance.now(); a.setRangeText('x', a.value.length, a.value.length, 'end'); a.dispatchEvent(new Event('input', { bubbles: true })); requestAnimationFrame(() => requestAnimationFrame(() => done(performance.now() - t0))); })`));
  }
  times.sort((x, y) => x - y);
  check(S, 'a keystroke in a 72-line program draws within 100 ms (median)', times[6] < 100, times.map((t) => t.toFixed(0)).join(' '));
  // Running: the same keystrokes with the clock at 10x.
  await speed(10);
  const run = [];
  for (let i = 0; i < 8; i++) {
    run.push(await evaluate(`new Promise((done) => { const a = document.querySelector('[data-testid="text-editor-area"]'); const t0 = performance.now(); a.setRangeText('y', a.value.length, a.value.length, 'end'); a.dispatchEvent(new Event('input', { bubbles: true })); requestAnimationFrame(() => requestAnimationFrame(() => done(performance.now() - t0))); })`));
  }
  run.sort((x, y) => x - y);
  check(S, 'at 10x a keystroke draws within 150 ms (median)', run[4] < 150, run.map((t) => t.toFixed(0)).join(' '));
  await speed(0);
  // Blocks: the same program, its rows audited.
  await click('[data-testid="mode-blocks"]', 'blocks mode');
  await sleep(400);
  await audit(S, 'Blocks, the long program');
  await shot('blocks-long');
  // Text → Blocks → Text: the text comes back as the engine writes it, the same lines.
  const typed = await evaluate('JSON.stringify(window.hhDebug.program(0).entries)');
  await click('[data-testid="mode-text"]', 'text mode again');
  await sleep(300);
  const back = await area('a.value');
  check(S, 'Blocks and back leaves the program as it was', (await evaluate('JSON.stringify(window.hhDebug.program(0).entries)')) === typed);
  const diff = back.split('\n').map((l, k) => [l, body[k]]).filter(([x, y]) => x !== y && !/[xy]+$/.test(x ?? '')).slice(0, 4);
  say('text after Blocks, lines differing from the typed (normalized by the engine):', JSON.stringify(diff));
  // Pad commands at a state with pads open: each form reads green, and Blocks writes them back.
  await fromCheckpoint('act2_timeline4');
  await clearModals();
  await speed(0);
  await panel('programs');
  await click('[data-testid="mode-text"]', 'text mode');
  const pads = ['load pads', 'load pads helium-3', 'launch pads', 'launch pads all', '2x launch pads helium-3', 'load launch pads', 'launch full pads', 'set pads helium-3 up to 2'];
  await typeText(pads.join('\n'));
  await sleep(900);
  const st = await evaluate(`[...document.querySelectorAll('.te-cline')].map((e) => e.hasAttribute('data-red') ? 'red' : 'ok')`);
  check(S, 'every pad form reads at Timeline 4', st.every((x) => x === 'ok'), pads.map((p, k) => `${p}: ${st[k]}`).join('; '));
  await click('[data-testid="mode-blocks"]', 'blocks');
  await sleep(300);
  await audit(S, 'Blocks, the pad commands');
  await shot('blocks-pads');
  await click('[data-testid="mode-text"]', 'text');
  await sleep(300);
  say('pad forms as the engine writes them:', JSON.stringify((await area('a.value')).split('\n')));
}

/** Two more tabs opened at once on a playing game (399's claim, `hh.claim`): the first stands
 * down, exactly one of the two plays, and nothing played is lost. */
async function stepG() {
  const S = 'G';
  await fromCheckpoint('act2_start');
  await clearModals();
  await speed(1);
  await sleep(1500);
  const before = await actions();
  // One popup a gesture: the second tab is the browser's own target, opened in the same breath.
  await send('Runtime.evaluate', { expression: `window.__w = window.open(${q(`${url}?dev`)}, 'w1'); true`, userGesture: true });
  const other = await send('Target.createTarget', { url: `${url}?dev` });
  const state = () =>
    evaluate(`(() => { const w = window.__w; try { return JSON.stringify({ ready: !!w.document.getElementById('day'), notice: w.document.getElementById('notice')?.textContent ?? '', actions: w.hhDebug?.actionCount?.() ?? -1 }); } catch (e) { return JSON.stringify({ error: String(e) }); } })()`).then(JSON.parse);
  let st = {};
  for (let i = 0; i < 60 && !st.ready; i++) {
    await sleep(500);
    st = await state();
  }
  await sleep(4000);
  st = await state();
  // The save as written: the tab playing rewrites it each second, so two samples differ, and
  // its page stays one page (two tabs playing would flip it, none would leave it still).
  const sample = () => evaluate(`(() => { const raw = localStorage.getItem('hh.save') ?? ''; return JSON.stringify({ page: JSON.parse(raw).page, len: raw.length, hash: [...raw].reduce((h, c) => (h * 31 + c.charCodeAt(0)) | 0, 0) }); })()`).then(JSON.parse);
  const s1 = await sample();
  await sleep(3000);
  const s2 = await sample();
  const first = await notice();
  check(S, 'the playing tab stands down when two more open', /another tab/i.test(first), first);
  const w1Plays = st.ready && !/another tab/i.test(st.notice);
  check(S, 'exactly one of the two new tabs plays (the save written by one page, still being written)', s1.page === s2.page && s1.hash !== s2.hash, `${JSON.stringify(s1)} ${JSON.stringify(s2)}; the popup ${w1Plays ? 'plays' : 'stood down'}`);
  if (w1Plays) check(S, 'the tab that plays has every action the first had', st.actions >= before, `${before} -> ${st.actions}`);
  await evaluate(`window.__w.close(); true`);
  await send('Target.closeTarget', { targetId: other.result.targetId });
  await sleep(800);
  await reload();
  await clearModals();
  check(S, 'a reload of the first tab plays on with every action', (await actions()) >= before && !/another tab|could not/i.test(await notice()), `${before} -> ${await actions()}`);
}

const steps = { A: stepA, B: stepB, C: stepC, D: stepD, E: stepE, F: stepF, G: stepG };
try {
  await load();
  await clearModals();
  for (const s of ONLY) {
    const t0 = Date.now();
    const e0 = errors.length;
    try {
      await steps[s]();
    } catch (e) {
      check(s, 'step ran to its end', false, String(e?.stack ?? e).slice(0, 600));
      await shot(`${s}-failed`);
    }
    check(s, 'no page error', errorsSince(e0).length === 0, errorsSince(e0).slice(0, 5));
    say(`step ${s} took ${((Date.now() - t0) / 1000).toFixed(0)} s`);
  }
} finally {
  writeFileSync(resolve(here, 'result.json'), JSON.stringify({ width: WIDTH, theme: THEME, results, errors }, null, 1));
  const failed = results.filter((r) => !r.ok);
  say(`${results.length - failed.length} of ${results.length} pass`);
  b.close();
}
