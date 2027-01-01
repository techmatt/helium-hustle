// 638's hunt over 618-637, against a `vite preview` (HH_URL), a step a browser:
//   A [seed]  slots, checkpoints, refreshes, visits, renames, in random order against a model of what each slot
//             must hold: its game, its kept checkpoints, both libraries; Check replay where the list is whole
//   B         the page lost partway through Import everything, a load, and a slot's delete
//   C         two tabs: on one slot, on two, the splash in one, a refresh of the tab that lost the game
//   D         storage full: the game's own key, a checkpoint's write, a load's, an import's
//   G         635's talents on screen: both Data Centers with Lean Grid and Calm Industry, each changed talent's tip
//   F         renames: with the game paused at a broken line, and with a press on another row's button
//   E         the splash at odd sizes, its buttons mashed, Esc and Enter, a refresh on it, reduced motion
// Run from web/: HH_URL=http://localhost:<port>/ node ../experiments/results/638_bug_hunt/hunt.mjs <step> [seed]
// Output: out/638_bug_hunt/hunt/. One to three minutes a step.
import { mkdirSync, readdirSync, rmSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, q, sleep } from '../../../web/scripts/cdp.mjs';
import { AUDIT } from '../../../web/scripts/audit.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const out = resolve(here, '../../../out/638_bug_hunt/hunt');
mkdirSync(out, { recursive: true });
const STEP = process.argv[2] ?? '';
const SEED = Number(process.argv[3] ?? 1);
const url = pageUrl('hunt');
let failures = 0;
const say = (s) => console.log(`${STEP}: ${s}`);
const check = (ok, what, got = '') => {
  say(`${ok ? 'ok  ' : 'FAIL'} ${what}${got === '' ? '' : ` (${typeof got === 'string' ? got : JSON.stringify(got)})`}`);
  if (!ok) failures++;
};
const T = (id) => `[data-testid="${id}"]`;
const SPLASH = `document.querySelector('${T('splash')}')?.dataset.started === '1'`;
const GAME = `!!document.querySelector('.nav-tile') && !document.querySelector('${T('splash')}')`;
const rowSel = (kind, name) => `[data-save-kind="${kind}"][data-save-name=${q(name)}]`;

// What the browser holds of each slot, read from its storage, not from the page: the game's run and saga
// hashed (a load lays the libraries over the career), its checkpoints and the libraries.
const HELD = `(async () => {
  const hash = (s) => { let h = 2166136261; for (let i = 0; i < s.length; i++) h = Math.imul(h ^ s.charCodeAt(i), 16777619); return (h >>> 0).toString(16); };
  const ask = (r) => new Promise((ok, no) => { r.onsuccess = () => ok(r.result); r.onerror = () => no(r.error); });
  const at = (text) => { const g = JSON.parse(text); return { tick: g.tick, hash: hash(JSON.stringify([g.tick, g.run.day, g.run.resources, g.run.buildings, g.saga?.timeline ?? null])) }; };
  const db = await ask(indexedDB.open('helium-hustle'));
  const t = db.transaction(['meta', 'body', 'actions']);
  const [metas, keys, chunks] = await Promise.all([ask(t.objectStore('meta').getAll()), ask(t.objectStore('body').getAllKeys()), ask(t.objectStore('actions').getAllKeys())]);
  db.close();
  const games = {};
  for (const slot of [1, 2, 3]) {
    const raw = localStorage.getItem(slot === 1 ? 'hh.save' : 'hh.save.' + slot);
    if (!raw) continue;
    const s = JSON.parse(raw);
    games[slot] = { ...at(s.state), from: s.actionsFrom ?? null, key: s.actionsKey ?? null, stored: s.actionsStored ?? 0, tail: s.actionsTail?.length ?? 0, chunks: chunks.filter((k) => String(k).startsWith(s.actionsKey + '#')).length };
  }
  const rows = metas.map((m) => ({ id: m.id, slot: m.slot, kind: m.kind, name: m.name, whole: keys.includes(m.id) }));
  const libs = ['hh.library', 'hh.talents', 'hh.library.startup'].map((k) => localStorage.getItem(k)).join('|');
  return { games, rows, kept: rows.filter((r) => r.kind === 'kept').map((r) => r.slot + ':' + r.name).sort(), bodies: keys.length, libs, slot: localStorage.getItem('hh.slot') };
})()`;

/** A page's helpers, for one tab. */
function tab(b) {
  const d = driver(b, { url, settle: 300, readyMs: 30000 });
  const { evaluate, send } = b;
  const visit = async (until = SPLASH) => {
    await evaluate('window.__stale = true');
    await send('Page.navigate', { url });
    await d.waitFor(`!window.__stale && (${until})`, 'the visit', 30000);
    await sleep(200);
  };
  const across = async (go, until = GAME) => {
    await evaluate('window.__stale = true');
    await go();
    for (const end = Date.now() + 30000; ; await sleep(80)) {
      if (Date.now() > end) throw new Error('timed out waiting for the page after its reload');
      if (await evaluate(`!window.__stale && (${until})`).catch(() => false)) break;
    }
    await sleep(250);
  };
  const quiet = async () => {
    await d.clearModals({ pause: 40 });
    await d.speed(0);
  };
  const newGame = async (slot) => {
    await d.click(T(`slot-new-${slot}`));
    await d.waitFor(`!!document.querySelector('${T('mode-view')}')`, 'the mode view');
    await evaluate('window.__stale = true');
    await d.click(T('mode-start'));
    await d.waitFor(`(${GAME}) && window.hhDebug?.view()?.run === 1 && window.hhDebug.view().tick < 20`, 'the new game', 30000);
    await sleep(250);
    await quiet();
  };
  const list = async () => {
    await d.menuTab('saves');
    await d.waitFor(`document.querySelector('${T('menu-saves')}')?.dataset.ready === '1'`, 'the list');
    for (const head of await evaluate(`[...document.querySelectorAll('.save-timeline')].filter((t) => !t.querySelector('[data-save-kind]')).map((t) => t.dataset.timeline)`)) await d.click(`.save-timeline[data-timeline="${head}"] .fold-head`);
    return evaluate(`[...document.querySelectorAll('${T('menu-saves')} [data-save-kind]')].map((r) => ({ kind: r.dataset.saveKind, name: r.dataset.saveName, when: r.querySelector('.loadout-lines').textContent }))`);
  };
  const keepNow = async (name) => {
    await d.menuTab('saves');
    await d.setValue(T('keep-name'), name);
    await sleep(60);
    await d.click(T('keep-now'));
    await d.waitFor(`!!document.querySelector(${q(rowSel('kept', name))})`, `${name} kept`);
  };
  const title = () =>
    across(async () => {
      await d.menuTab('saves');
      await d.click(T('title-screen'));
    }, SPLASH);
  const downloads = () =>
    evaluate(`(() => { window.__files = []; const real = URL.createObjectURL; URL.createObjectURL = (b) => { b.text().then((t) => window.__files.push(t)); return real.call(URL, b); }; HTMLAnchorElement.prototype.click = function () {}; })()`);
  const lastFile = async () => {
    await d.waitFor('window.__files.length > 0', 'the file', 20000);
    return evaluate('window.__files.pop()');
  };
  const pick = async (testid, body) => {
    await d.menuTab('saves');
    await evaluate(`(() => { const f = document.querySelector('${T('file-input')}'); f.click = () => {}; document.querySelector('${T(testid)}').click(); const dt = new DataTransfer(); dt.items.add(new File([${q(body)}], 'x.json', { type: 'application/json' })); f.files = dt.files; f.dispatchEvent(new Event('change', { bubbles: true })); })()`);
  };
  const splashRows = () => evaluate(`[...document.querySelectorAll('.splash-slot')].map((r) => (r.dataset.empty === '1' ? null : r.querySelector('.splash-slot-text').textContent))`);
  const held = () => evaluate(HELD);
  const saved = async () => {
    // The page writes its game as the speed is set or a day is jumped, and at most once a second.
    await sleep(150);
    return held();
  };
  return { ...b, d, visit, across, quiet, newGame, list, keepNow, title, downloads, lastFile, pick, splashRows, held, saved };
}

const profileRoot = resolve(out, `profile-${STEP}${SEED}`);
rmSync(profileRoot, { recursive: true, force: true, maxRetries: 3 });
const b = await launch({ width: 1600, height: 950, emulate: true, profileRoot, portBase: 15000 + 600 * 'ABCDEFGH'.indexOf(STEP[0]) + SEED, splash: !['F', 'G'].includes(STEP) });
const p = tab(b);
const { d } = p;

/** A second tab of the same browser. */
async function secondTab() {
  const port = Number(readdirSync(profileRoot)[0]);
  const t = await fetch(`http://127.0.0.1:${port}/json/new?about:blank`, { method: 'PUT' }).then((r) => r.json());
  const ws = new WebSocket(t.webSocketDebuggerUrl);
  await new Promise((r) => ws.addEventListener('open', r, { once: true }));
  let n = 1;
  const wait = new Map();
  ws.addEventListener('message', (e) => {
    const m = JSON.parse(e.data);
    wait.get(m.id)?.(m);
    wait.delete(m.id);
  });
  const send = (method, params = {}) => new Promise((r) => (wait.set(n, r), ws.send(JSON.stringify({ id: n++, method, params }))));
  const evaluate = async (expression) => {
    const r = await send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true });
    if (r.result?.exceptionDetails) throw new Error(`${expression.slice(0, 160)}: ${JSON.stringify(r.result.exceptionDetails).slice(0, 300)}`);
    return r.result?.result?.value;
  };
  await send('Page.enable');
  await send('Emulation.setDeviceMetricsOverride', { width: 1600, height: 950, deviceScaleFactor: 1, mobile: false });
  return tab({ send, evaluate, errors: [], close: () => ws.close() });
}

/** Two slots in use: an Act 2 career in 1, a young one in 2; a program, a setup and the startup mark in the libraries. */
async function twoSlots() {
  await p.visit();
  await p.newGame(1);
  await d.namedCheckpoint('mid_act2');
  await p.quiet();
  await d.jump(6);
  await p.quiet();
  await p.evaluate(`[window.hhDebug.act({ type: 'save_loadout', name: 'Mine', program: 0, slot: null }), window.hhDebug.act({ type: 'save_talents', name: 'My talents', slot: null }), window.hhDebug.act({ type: 'set_startup', loadout: window.hhDebug.view().library.findIndex((l) => l.name === 'Mine') })]`);
  await p.keepNow('One kept');
  await p.title();
  await p.newGame(2);
  await d.jump(30);
  await p.quiet();
  await p.keepNow('Two kept');
}

const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
const gameOf = (h, slot) => h.games[slot]?.hash ?? null;

const steps = {
  async A() {
    let s = SEED * 7919;
    const rnd = (n) => ((s = (s * 1103515245 + 12345) % 2147483648), Math.floor((s / 2147483648) * n));
    await twoSlots();
    let slot = 2;
    let held = await p.saved();
    const model = { games: { 1: gameOf(held, 1), 2: gameOf(held, 2) }, kept: [...held.kept], marks: {} };
    const libs = held.libs;
    model.marks['1:One kept'] = gameOf(held, 1);
    model.marks['2:Two kept'] = gameOf(held, 2);
    let n = 0;
    const verify = async (what) => {
      held = await p.saved();
      const bad = [];
      for (const k of [1, 2, 3]) if (gameOf(held, k) !== (model.games[k] ?? null)) bad.push(`slot ${k}'s game: ${gameOf(held, k)}, not ${model.games[k]}`);
      if (!same(held.kept, [...model.kept].sort())) bad.push(`kept ${held.kept}, not ${model.kept}`);
      if (held.libs !== libs) bad.push(`the libraries changed: ${held.libs.slice(0, 200)}`);
      if (held.rows.some((r) => !r.whole) || held.bodies !== held.rows.length) bad.push('rows and bodies differ');
      const autos = [1, 2, 3].map((k) => held.rows.filter((r) => r.slot === k && r.kind === 'auto').length);
      if (autos.some((x) => x > 5)) bad.push(`autosaves ${autos}`);
      for (const [k, g] of Object.entries(held.games)) if (g.stored > 0 && g.chunks < Math.ceil(g.stored / 1000)) bad.push(`slot ${k}: ${g.chunks} chunks for ${g.stored} actions`);
      if (bad.length) check(false, `${n}. ${what}`, bad.join('; '));
      return bad.length === 0;
    };
    const play = async (days) => {
      await d.jump(days);
      await p.quiet();
      model.games[slot] = gameOf(await p.saved(), slot);
    };
    for (n = 1; n <= 45; n++) {
      const roll = rnd(100);
      let what = '';
      if (roll < 24) {
        const days = 1 + rnd(40);
        what = `play ${days}`;
        await play(days);
      } else if (roll < 34) {
        const name = `k${n}`;
        what = `keep ${name}`;
        await p.keepNow(name);
        model.kept.push(`${slot}:${name}`);
        model.marks[`${slot}:${name}`] = model.games[slot];
      } else if (roll < 62) {
        const rows = await p.list();
        const r = rows[rnd(rows.length)];
        what = `slot ${slot}: load ${r.kind} ${r.name}`;
        await p.across(() => d.click(`${rowSel(r.kind, r.name)} ${T('save-load')}`));
        const now = gameOf(await p.saved(), slot);
        const speed = await p.evaluate('window.hhDebug.screens().speed');
        if (speed !== 0) check(false, `${n}. ${what}: lands at speed ${speed}`);
        const want = model.marks[`${slot}:${r.name}`];
        if (r.kind === 'kept' && now !== want) check(false, `${n}. ${what}: another moment`, [now, want]);
        model.games[slot] = now;
        await d.clearModals({ pause: 40 });
      } else if (roll < 74) {
        what = 'refresh';
        await p.across(() => p.send('Page.reload'));
      } else if (roll < 92) {
        const to = 1 + rnd(3);
        what = `slot ${slot} to ${to}`;
        await p.title();
        const rows = await p.splashRows();
        if (rows[to - 1] === null) await p.newGame(to);
        else if (to === slot) {
          await d.click(T('splash-continue'));
          await d.waitFor(GAME, 'the game');
          await p.quiet();
        } else await p.across(() => d.click(T(`slot-play-${to}`)));
        await p.quiet();
        slot = to;
        if (rows[to - 1] === null) model.games[to] = gameOf(await p.saved(), to);
        // Days may pass between entering and the pause.
        else {
          const at = await p.saved();
          if (at.games[to].tick && gameOf(at, to) !== model.games[to]) model.games[to] = gameOf(at, to);
        }
      } else {
        what = `delete slot 3 from slot ${slot}`;
        if (slot === 3) continue;
        await p.title();
        if (await d.exists(T('slot-delete-3'))) {
          await d.click(T('slot-delete-3'));
          await d.click(T('slot-delete-confirm'));
          await d.waitFor(`document.querySelector('.splash-slot[data-slot="3"]').dataset.empty === '1'`, 'slot 3 empty');
        }
        delete model.games[3];
        model.kept = model.kept.filter((k) => !k.startsWith('3:'));
        await d.click(T('splash-continue'));
        await d.waitFor(GAME, 'the game');
        await p.quiet();
        model.games[slot] = gameOf(await p.saved(), slot);
      }
      await verify(what);
      const from = (await p.held()).games[slot].from;
      if (from === null && n % 3 === 0) {
        await d.debugMenu();
        const button = await p.evaluate(`[...document.querySelectorAll('${T('debug')} button')].findIndex((x) => /replay/i.test(x.textContent))`);
        if (button >= 0) {
          await p.evaluate(`[...document.querySelectorAll('${T('debug')} button')][${button}].click()`);
          await sleep(300);
          const said = await d.noticeText();
          if (!/Replay ok/.test(said) && !/hh\.actions/.test(said)) check(false, `${n}. ${what}: ${said}`);
        }
      }
    }
    say(`${n - 1} moves; kept ${model.kept.length}`);
    check(failures === 0, 'every move left every slot, kept checkpoint and library as it must be');
  },

  async B() {
    await twoSlots();
    await p.downloads();
    await p.pick('export-everything', '').catch(() => {});
    const backup = await p.lastFile();
    const then = await p.held();
    // On from the backup: other games, another library.
    await d.jump(20);
    await p.quiet();
    await p.evaluate(`window.hhDebug.act({ type: 'save_loadout', name: 'Later', program: 0, slot: null })`);
    await p.keepNow('Two later');
    const before = await p.saved();
    // Lost as the checkpoints go in: the games are written, nothing after them.
    await p.pick('import-everything', backup);
    await d.waitFor(`!!document.querySelector('${T('backup-replace')}')`, 'the question');
    await p.evaluate(`(() => { const real = IDBDatabase.prototype.transaction; let n = 0; IDBDatabase.prototype.transaction = function (stores, mode, ...a) { const at = [].concat(stores); if (window.__armed && mode === 'readwrite' && at.includes('body') && ++n === 1) { window.__lost = true; location.reload(); throw new DOMException('the page went', 'AbortError'); } return real.call(this, stores, mode, ...a); }; const set = Storage.prototype.setItem; Storage.prototype.setItem = function (k, v) { set.call(this, k, v); if (k === 'hh.save.2' && JSON.parse(v).speed === 0) window.__armed = true; }; })()`);
    await p.across(() => d.click(T('backup-replace')));
    await p.quiet();
    let h = await p.saved();
    const whole = (w) => gameOf(h, 1) === gameOf(w, 1) && same(h.kept, w.kept) && h.libs === w.libs;
    check(whole(before) || whole(then), 'the page lost inside Import everything: all of it or none', { games: [gameOf(h, 1) === gameOf(then, 1) ? 'backup' : 'before', gameOf(h, 2) === gameOf(then, 2) ? 'backup' : 'before'], kept: h.kept, libs: h.libs === then.libs ? 'backup' : h.libs === before.libs ? 'before' : 'mixed' });
    // A reload at a dozen moments after the press.
    for (const ms of [0, 5, 15, 30, 60, 100, 160, 260]) {
      const was = await p.saved();
      await p.pick('import-everything', backup);
      await d.waitFor(`!!document.querySelector('${T('backup-replace')}')`, 'the question');
      await p.across(() => p.evaluate(`document.querySelector('${T('backup-replace')}').click(); setTimeout(() => location.reload(), ${ms}); 0`));
      await p.quiet();
      h = await p.saved();
      const old = same(h.kept, was.kept) && h.libs === was.libs;
      const fresh = same(h.kept, then.kept) && h.libs === then.libs;
      check(old || fresh, `reloaded ${ms} ms into Import everything`, { kept: h.kept, old, fresh });
      await p.evaluate(`window.hhDebug.act({ type: 'save_loadout', name: 'L${ms}', program: 0, slot: null })`);
      await p.keepNow(`K${ms}`);
    }
    // A load and a delete, the same.
    for (const ms of [0, 4, 10, 20, 40, 80]) {
      await d.jump(3);
      await p.quiet();
      const was = await p.saved();
      const rows = await p.list();
      const r = rows.find((x) => x.kind === 'kept');
      await p.across(() => p.evaluate(`document.querySelector(${q(`${rowSel(r.kind, r.name)} ${T('save-load')}`)}).click(); setTimeout(() => location.reload(), ${ms}); 0`));
      await p.quiet();
      h = await p.saved();
      const autos = h.rows.filter((x) => x.slot === 2 && x.kind === 'auto').length;
      check(h.games[2] && same(h.kept, was.kept) && h.libs === was.libs && gameOf(h, 1) === gameOf(was, 1) && (gameOf(h, 2) === gameOf(was, 2) || autos > 0), `reloaded ${ms} ms into a load`, [gameOf(h, 2) === gameOf(was, 2) ? 'the game as it was' : 'loaded', autos]);
    }
    for (const ms of [0, 3, 8, 15, 30]) {
      await p.title();
      const was = await p.held();
      if (!was.games[2]) {
        await p.newGame(2);
        await p.keepNow('Two again');
        await p.title();
      }
      await d.click(T('slot-delete-2'));
      await p.across(() => p.evaluate(`document.querySelector('${T('slot-delete-confirm')}').click(); setTimeout(() => location.reload(), ${ms}); 0`), `(${SPLASH}) || (${GAME})`);
      h = await p.held();
      const rows = h.rows.filter((r) => r.slot === 2);
      check(gameOf(h, 1) === gameOf(was, 1) && (h.games[2] ? true : rows.length === 0), `reloaded ${ms} ms into a delete`, { game: !!h.games[2], checkpoints: rows.length });
      if (h.games[2] && rows.length === 0) check(false, `reloaded ${ms} ms into a delete: the game stands, its checkpoints gone`);
      if (await d.exists(T('splash'))) await p.across(() => p.evaluate(`document.querySelector('${T('slot-play-1')}').click()`)).catch(() => {});
      await p.quiet().catch(() => {});
    }
  },

  async C() {
    await twoSlots();
    await p.title();
    await d.click(T('splash-continue'));
    await d.waitFor(GAME, 'the game');
    await d.speed(3);
    await sleep(600);
    const o = await secondTab();
    // A second tab opens on the splash while the first plays slot 2.
    await o.visit();
    await sleep(300);
    say(`the first tab: ${await d.noticeText()}`);
    check(/tab/i.test(await d.noticeText()), 'the tab playing says another tab took over');
    const t0 = await d.view('v.tick');
    await sleep(900);
    check((await d.view('v.tick')) === t0, 'and stands still');
    const at2 = (await p.held()).games[2];
    check(at2.tick === t0 || Math.abs(at2.tick - t0) <= 9, 'what it played is saved', [at2.tick, t0]);
    // The second goes into slot 1.
    await o.across(() => o.d.click(T('slot-play-1')));
    await o.quiet();
    await o.d.jump(5);
    await o.quiet();
    const a = await o.saved();
    check(a.games[2].hash === at2.hash, "slot 2's game untouched by slot 1's tab");
    // The first is refreshed: it was slot 2's.
    await p.across(() => p.send('Page.reload'), `(${GAME}) || (${SPLASH})`);
    await sleep(400);
    const in1 = await d.view('v.saga.timeline?.number ?? 0');
    say(`the refreshed first tab plays ${in1 === 4 ? 'slot 1' : 'slot 2'}; the second: ${await o.d.noticeText()}`);
    check(in1 !== 4, 'a refresh keeps the tab in its own slot', in1);
    await p.quiet();
    let h = await p.saved();
    check(h.games[1].hash === a.games[1].hash, "slot 1's game as its tab left it");
    // The tab that lost it: every button refuses, nothing is written.
    const before = await p.held();
    await o.d.jump(3).catch(() => {});
    await o.d.menuTab('saves').catch(() => {});
    await o.evaluate(`document.querySelector('${T('title-screen')}')?.click()`);
    await o.evaluate(`document.querySelector('[data-save-kind] ${T('save-load')}')?.click()`);
    await sleep(700);
    h = await p.held();
    check(same(h.games, before.games) && same(h.kept, before.kept), 'the tab that lost the game changes nothing', await o.d.noticeText());
    // Both on the splash; the first deletes the slot the second would continue.
    await p.title();
    await o.visit();
    await p.visit();
    await d.click(T('slot-delete-1'));
    await p.across(() => d.click(T('slot-delete-confirm')), SPLASH).catch(() => {});
    await sleep(300);
    await o.evaluate(`document.querySelector('${T('splash-continue')}')?.click()`);
    await sleep(900);
    h = await p.held();
    check(!h.games[1], 'a slot deleted in one tab stays deleted', { notice: await o.d.noticeText(), rows: await o.splashRows() });
    await capture(o, resolve(out, 'C-lost-splash.png'));
  },

  async D() {
    await twoSlots();
    const full = (test) => p.evaluate(`(() => { const set = Storage.prototype.setItem; window.__set ??= set; Storage.prototype.setItem = function (k, v) { if (${test}) throw new DOMException('full', 'QuotaExceededError'); return window.__set.call(this, k, v); }; })()`);
    const roomy = () => p.evaluate('Storage.prototype.setItem = window.__set ?? Storage.prototype.setItem');
    const idbFull = (on) => p.evaluate(`(() => { const P = IDBObjectStore.prototype; window.__put ??= P.put; P.put = ${on ? "function (v, k) { const t = this.transaction; const r = window.__put.call(this, v, k); if (this.name !== 'actions') { Object.defineProperty(t, 'error', { value: new DOMException('full', 'QuotaExceededError'), configurable: true }); queueMicrotask(() => { try { t.abort(); } catch {} }); } return r; }" : 'window.__put'}; })()`);
    // The game's own key refused.
    await full(`k.startsWith('hh.save')`);
    await d.jump(4);
    await p.quiet();
    say(`the game refused: ${await d.noticeText()}`);
    check((await d.noticeText()).length > 0, 'a game that is not kept says so');
    await d.menuTab('saves');
    await d.click(T('title-screen'));
    await sleep(700);
    check(await p.evaluate(GAME), 'Title screen stays in a game storage would not take', await d.noticeText());
    const was = await p.held();
    const rows = await p.list();
    const r = rows.find((x) => x.kind === 'kept');
    await d.click(`${rowSel(r.kind, r.name)} ${T('save-load')}`);
    await sleep(900);
    check(await p.evaluate(GAME) && same((await p.held()).games[1], was.games[1]), 'a load storage would not take says so', await d.noticeText());
    await d.speed(1);
    const t0 = await d.view('v.tick');
    await sleep(2500);
    check((await d.view('v.tick')) > t0, 'and the game plays on');
    await roomy();
    await p.quiet();
    await d.jump(1);
    await p.quiet();
    await sleep(300);
    check((await p.held()).games[2].tick === (await d.view('v.tick')), 'room again: the game is kept again', await d.noticeText());
    // Checkpoints refused.
    await d.click('#notice button').catch(() => {});
    await idbFull(true);
    await d.menuTab('saves');
    await d.setValue(T('keep-name'), 'No room');
    await sleep(60);
    await d.click(T('keep-now'));
    await sleep(600);
    check(/full/i.test(await d.noticeText()), 'Keep with no room says so', await d.noticeText());
    await d.click('#notice button').catch(() => {});
    // Every notice shown from here: the next thing the player does clears one.
    await p.evaluate(`window.__told = []; new MutationObserver(() => { const t = document.querySelector('#notice')?.textContent.trim(); if (t && window.__told.at(-1) !== t) window.__told.push(t); }).observe(document.body, { childList: true, subtree: true, characterData: true })`);
    const quests = (h) => h.rows.filter((r) => r.slot === 2 && r.kind === 'quest').length;
    const q0 = quests(await p.held());
    await d.cheat({ kind: 'complete_quest' });
    await d.clearModals();
    await sleep(600);
    const told = await p.evaluate('window.__told');
    check(quests(await p.held()) === q0 && told.some((t) => /Keeping a checkpoint failed/.test(t)), "a quest's checkpoint that could not be kept is told", told);
    const l = await p.list();
    const k = l.find((x) => x.kind === 'kept');
    await d.click(`${rowSel(k.kind, k.name)} ${T('save-load')}`);
    await sleep(900);
    say(`a load whose autosave has no room: "${await d.noticeText()}"`);
    check(await p.evaluate(GAME), 'still in the game');
    await idbFull(false);
    await p.across(() => d.click(`${rowSel(k.kind, k.name)} ${T('save-load')}`));
    check(true, 'and it loads once there is room');
    // An import refused partway: everything stands.
    await p.downloads();
    await p.pick('export-everything', '').catch(() => {});
    const backup = await p.lastFile();
    await d.jump(7);
    await p.quiet();
    const all = await p.saved();
    for (const how of ['checkpoints', 'games']) {
      if (how === 'games') await full(`k === 'hh.save.2' && window.__import && localStorage.getItem(k) === null && !(window.__import = false)`); // the backup's game alone: the one before it fits again
      await p.pick('import-everything', backup);
      await d.waitFor(`!!document.querySelector('${T('backup-replace')}')`, 'the question');
      if (how === 'checkpoints') await p.evaluate(`(() => { const c = IDBObjectStore.prototype.clear; window.__clear ??= c; IDBObjectStore.prototype.clear = function () { const t = this.transaction; Object.defineProperty(t, 'error', { value: new DOMException('full', 'QuotaExceededError'), configurable: true }); const r = window.__clear.call(this); setTimeout(() => { try { t.abort(); } catch {} }); return r; }; })()`);
      else await p.evaluate('window.__import = true');
      await d.click(T('backup-replace'));
      await sleep(1500);
      const h = await p.held();
      check(await p.evaluate(GAME) && same(h.kept, all.kept) && h.libs === all.libs && gameOf(h, 1) === gameOf(all, 1) && gameOf(h, 2) === gameOf(all, 2), `an import refused at the ${how} changes nothing`, [await d.noticeText(), h.kept.join() === all.kept.join(), h.libs === all.libs, [1, 2].map((s) => [gameOf(h, s), gameOf(all, s)])]);
      await p.evaluate('if (window.__clear) IDBObjectStore.prototype.clear = window.__clear; window.__import = false');
      await roomy();
      await d.jump(1);
      await p.quiet();
      check((await p.saved()).games[2]?.tick === (await d.view('v.tick')), 'and the game is saved on after it');
      all.games = (await p.saved()).games;
    }
  },

  async G() {
    await d.load();
    await d.namedCheckpoint('mid_act2');
    await p.quiet();
    await d.cheat({ kind: 'complete_research' });
    await d.cheat({ kind: 'earth_tech_row', upgrade: 'superconductive_data_center_tech' });
    const wear = (ids) => d.editSave(`(g) => { g.run.land_bought = 20; g.run.programs.forEach((x) => { x.entries = []; x.processors = 0; }); g.career.cortex = { ranks: ${JSON.stringify(Object.fromEntries(ids.map((i) => [i, 1])))}, picks: {}, order: ${JSON.stringify(ids)} }; }`);
    const LEAN = 'bridge-logistics-logic';
    const CALM = 'bridge-serenity-logistics';
    const seen = {};
    for (const [name, ids] of [['none', []], ['lean', [LEAN]], ['both', [LEAN, CALM]]]) {
      await wear(ids);
      await p.quiet();
      await d.own({ data_center: 2, superconductive_data_center: 2, solar_panel: 30 });
      await d.jump(1);
      await p.quiet();
      await d.panel('buildings');
      await sleep(300);
      seen[name] = await p.evaluate(`['data_center', 'superconductive_data_center'].map((id) => { const e = document.querySelector('[data-testid="buy-' + id + '"]'); e?.scrollIntoView({ block: 'center' }); return e?.innerText.replace(/\\s+/g, ' ') ?? null; })`);
      say(`${name}: ${JSON.stringify(seen[name])}`);
      await sleep(200);
      await capture(p, resolve(out, `G-${name}.png`));
    }
    check(seen.none.every((t, i) => t && t !== seen.lean[i] && seen.lean[i] !== seen.both[i]), 'each talent shows on both cards');
    await d.panel('cortex');
    await sleep(600);
    await capture(p, resolve(out, 'G-cortex.png'));
    say(`the audit: ${JSON.stringify(((await p.evaluate(AUDIT)) ?? []).slice(0, 6))}`);
  },

  async F() {
    await d.load();
    await d.namedCheckpoint('mid_act2');
    await p.quiet();
    await d.editSave(`(g) => { g.run.programs.forEach((x) => { x.entries = []; x.processors = 0; }); g.run.programs[0].processors = 1; }`);
    await p.quiet();
    for (const [name, text] of [['Alpha', 'idle'], ['Beta', 'idle\nidle'], ['Gamma', 'idle\nidle\nidle']]) {
      await d.writeProgram(0, text);
      await d.saveProgram(name);
    }
    const at = (name) => d.view(`v.library.findIndex((l) => l.name === ${q(name)})`);
    const point = (sel) => p.evaluate(`(() => { const e = document.querySelector(${q(sel)}); e.scrollIntoView({ block: 'nearest' }); const r = e.getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; })()`);
    const press = async (sel, hold = 120) => {
      const [x, y] = await point(sel);
      const o = { x, y, button: 'left', clickCount: 1 };
      await p.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x, y });
      await p.send('Input.dispatchMouseEvent', { type: 'mousePressed', buttons: 1, ...o });
      // As long as a hand holds a button: the page draws between the two.
      await sleep(hold);
      await p.send('Input.dispatchMouseEvent', { type: 'mouseReleased', ...o });
      await sleep(250);
    };
    // Paused at a breakpoint, the program it loads renamed.
    await d.writeProgram(0, 'load "Beta" into B\nbreakpoint\nidle');
    await d.speed(1);
    await d.waitFor(`document.querySelector('#speeds button[aria-pressed="true"]')?.dataset.speed === '0'`, 'the breakpoint', 30000);
    await sleep(400);
    const framed = () => p.evaluate(`document.querySelectorAll('.te-cline.te-break').length`);
    const before = await framed();
    say(`framed: ${before}, notice "${await d.noticeText()}"`);
    await capture(p, resolve(out, 'F-break.png'));
    await press(T(`loadout-rename-${await at('Beta')}`));
    await d.type('Bravo');
    await d.press('Enter', { text: '\r' });
    await sleep(400);
    await capture(p, resolve(out, 'F-break-renamed.png'));
    check((await at('Bravo')) >= 0 && before > 0 && (await framed()) === before, 'the break keeps its frame through a rename', [before, await framed()]);
    // The box open, a press on the next row's Load.
    await d.writeProgram(0, 'idle');
    await press(T(`loadout-rename-${await at('Alpha')}`));
    await d.type('Zed');
    const bravo = await at('Bravo');
    const was = await d.view('v.programs[0].source');
    await press(T(`loadout-load-${bravo}`));
    const ask = await p.evaluate(`document.querySelector(${q(T(`loadout-load-${bravo}`))})?.textContent`);
    check((await at('Zed')) >= 0, 'a press elsewhere keeps the name');
    check((await d.view('v.programs[0].source')) === bravo || ask === 'Discard edits?', "and the other row's Load is pressed", [was, await d.view('v.programs[0].source'), ask]);
    check(!(await d.exists('.loadout-rename')), 'the box is closed');
    // Let go on nothing, and left by Tab.
    await press(T(`loadout-rename-${await at('Zed')}`));
    await d.type('Yak');
    await press('[data-testid="library"] label');
    check((await at('Yak')) >= 0 && !(await d.exists('.loadout-rename')), 'a press on nothing keeps it');
    await press(T(`loadout-rename-${await at('Yak')}`));
    await d.type('Xen');
    await d.press('Tab');
    await sleep(300);
    check((await at('Xen')) >= 0 && !(await d.exists('.loadout-rename')), 'so does Tab');
  },

  async E() {
    await twoSlots();
    await p.title();
    const size = (w, h) => p.send('Emulation.setDeviceMetricsOverride', { width: w, height: h, deviceScaleFactor: 1, mobile: false });
    for (const theme of ['dark', 'light']) {
      await p.evaluate(`localStorage.setItem('hh.theme', '${theme}')`);
      await p.visit();
      for (const [w, h] of [[2560, 1330], [1920, 1080], [1280, 720], [1024, 600], [800, 900], [430, 900], [1600, 420]]) {
        await size(w, h);
        await sleep(250);
        for (const page of ['home', 'delete', 'modes', 'settings', 'about']) {
          if (page === 'delete') await d.click(T('slot-delete-1'));
          if (page === 'modes') await d.click(T('slot-new-3'));
          if (page === 'settings' || page === 'about') await d.click(T(`splash-open-${page}`));
          await sleep(120);
          const seen = await p.evaluate(`(() => { const s = document.querySelector('.splash-scroll'); const cut = [...s.querySelectorAll('button, h1, h2, p, span, label')].filter((e) => { const r = e.getBoundingClientRect(); return r.width > 0 && (r.right > innerWidth + 1 || r.left < -1); }).map((e) => e.textContent.slice(0, 30)); return { wide: s.scrollWidth - s.clientWidth, cut: cut.slice(0, 4) }; })()`);
          const audit = (await p.evaluate(AUDIT)) ?? [];
          if (seen.wide > 0 || seen.cut.length || audit.length) check(false, `${theme} ${w}x${h} ${page}`, { ...seen, audit: audit.slice(0, 4) });
          if (theme === 'dark' || w === 1280) await capture(p, resolve(out, `E-${theme}-${w}-${page}.png`));
          if (page === 'delete') await p.evaluate(`[...document.querySelectorAll('.splash-confirm button')].pop().click()`);
          else if (page !== 'home') await d.click(T('splash-back'));
          await sleep(60);
        }
      }
    }
    await size(1600, 950);
    // Mashed: Continue and Play together, New game's Start twice, Delete's yes twice.
    await p.evaluate(`for (let i = 0; i < 4; i++) document.querySelector('${T('splash-continue')}')?.click()`);
    await sleep(900);
    check(await p.evaluate(GAME), 'Continue pressed four times goes in');
    await p.quiet();
    await p.title();
    await p.across(() => p.evaluate(`document.querySelector('${T('slot-play-1')}').click(); document.querySelector('${T('splash-continue')}').click(); document.querySelector('${T('slot-play-1')}').click()`));
    say(`Play on slot 1 then Continue: timeline ${await d.view('v.saga.timeline?.number ?? 0')}, notice "${await d.noticeText()}"`);
    let h = await p.held();
    check(!!h.games[1] && !!h.games[2], 'both games stand');
    await p.title();
    await d.click(T('slot-new-3'));
    await d.waitFor(`!!document.querySelector('${T('mode-view')}')`, 'the mode view');
    await p.across(() => p.evaluate(`document.querySelector('${T('mode-start')}').click(); document.querySelector('${T('mode-start')}')?.click()`));
    await p.quiet();
    h = await p.held();
    check(Object.keys(h.games).length === 3, 'Start pressed twice begins one game', Object.keys(h.games));
    await p.title();
    await d.click(T('slot-delete-2'));
    await p.evaluate(`(() => { const c = document.querySelector('${T('slot-delete-confirm')}'); c.click(); c.click(); })()`);
    await sleep(900);
    h = await p.held();
    check(!h.games[2] && !!h.games[1] && !!h.games[3] && !h.rows.some((r) => r.slot === 2), 'Delete confirmed twice takes one slot', await d.noticeText());
    // A refresh on the splash, a visit back from another page.
    await p.visit();
    await p.across(() => p.send('Page.reload'), `(${SPLASH}) || (${GAME})`);
    say(`a refresh on the splash lands ${(await p.evaluate(GAME)) ? 'in the game' : 'on the splash'}`);
    await p.send('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-reduced-motion', value: 'reduce' }] });
    await p.visit();
    const still = await p.evaluate(`new Promise((ok) => { const s = document.querySelector('.splash-stage').innerHTML; setTimeout(() => ok(s === document.querySelector('.splash-stage').innerHTML), 3000); })`);
    check(still, 'nothing moves under reduced motion');
  },
};

try {
  if (!steps[STEP]) throw new Error(`a step: ${Object.keys(steps).join(', ')}`);
  await steps[STEP]();
} catch (e) {
  check(false, `stopped: ${e.message}`);
  await capture(b, resolve(out, `stopped-${STEP}.png`)).catch(() => {});
}
if (b.errors.length) check(false, 'page errors', b.errors.slice(0, 5).join(' | ').slice(0, 1200));
say(failures ? `${failures} FAILED` : 'all ok');
b.close();
process.exitCode = failures ? 1 : 0;
