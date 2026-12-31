// 632's browser checks against a `vite preview` (HH_URL), a part a browser:
//   splash  a first visit, New game, a refresh, a new visit, Skip splash screen, Title screen, no
//           day passing behind the splash screen, a game this build can't read
//   slots   two careers kept apart through switching, refreshing and deleting; both libraries kept
//   act1    Act 1's Saves tab: no mention of a timeline; Keep, Rename, Export, Delete
//   late    a career from Mid-Act 2 (Timeline 4) on through four falls: what the list holds, a jump
//           to a quest and to an earlier run, and back; a kept one through a refresh; the sizes
//   files   export, wipe and import of everything, over two slots
//   old     a browser from the build before; browsers with no IndexedDB or no storage at all
//   size    prints what 20 runs over two timelines and three kept ones take, late in a career
//   looks   screenshots of the splash screen, the mode view and the Saves tab (both sizes, both themes)
// Run from web/: HH_URL=http://localhost:<port>/ node ../experiments/results/632_splash_slots_modes_checkpoints/check.mjs <part>
// Output: out/632_splash_slots_modes_checkpoints/check/. Under a minute a part; run two at a time.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, q, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const out = resolve(here, '../../../out/632_splash_slots_modes_checkpoints/check');
mkdirSync(out, { recursive: true });
const PART = process.argv[2] ?? '';
const url = pageUrl('check');
let failures = 0;
const say = (s) => console.log(`${PART}: ${s}`);
const check = (ok, what, got = '') => {
  say(`${ok ? 'ok  ' : 'FAIL'} ${what}${got === '' ? '' : ` (${typeof got === 'string' ? got : JSON.stringify(got)})`}`);
  if (!ok) failures++;
};

const b = await launch({ width: 1600, height: 950, emulate: true, profileRoot: resolve(out, `profile-${PART}${process.argv[3] ?? ''}`), portBase: { splash: 9000, slots: 9600, act1: 10200, late: 10800, files: 11400, looks: 12000, size: 12600, old: 13200 }[PART] ?? 13800, splash: true });
const d = driver(b, { url, settle: 400, readyMs: 30000 });
const { evaluate, send } = b;
const { click, waitFor, exists, text, view } = d;
const T = (id) => `[data-testid="${id}"]`;
const SPLASH = `document.querySelector('${T('splash')}')?.dataset.started === '1'`;
const GAME = `!!document.querySelector('.nav-tile') && !document.querySelector('${T('splash')}')`;
const shot = (name) => capture(b, resolve(out, `${name}.png`));

/** Opens the page as a new visit does; `until`: what it opens on. */
const visit = async (until = SPLASH) => {
  await evaluate('window.__stale = true');
  await send('Page.navigate', { url });
  await waitFor(`!window.__stale && (${until})`, 'the visit', 30000);
  await sleep(200);
};
/** Runs `go`, which reloads the page, and waits for `until` after. */
const across = async (go, until = GAME) => {
  await evaluate('window.__stale = true');
  await go();
  await waitFor(`!window.__stale && (${until})`, 'the page after its reload', 30000);
  await sleep(300);
};
const refresh = (until) => across(() => send('Page.reload'), until);
const slotRows = () =>
  evaluate(`[...document.querySelectorAll('.splash-slot')].map((r) => ({ empty: r.dataset.empty === '1', text: r.querySelector('.splash-slot-text').textContent }))`);
const newGame = async (slot) => {
  await click(T(`slot-new-${slot}`));
  await waitFor(`!!document.querySelector('${T('mode-view')}')`, 'the mode view');
  // With another slot's game loaded the page reloads to the new one.
  await click(T('mode-start'));
  await waitFor(`(${GAME}) && window.hhDebug?.view()?.run === 1 && window.hhDebug.view().tick < 20`, 'the new game', 30000);
  await sleep(300);
};
const title = () => across(async () => {
  await d.menuTab('saves');
  await click(T('title-screen'));
}, SPLASH);
const quiet = async () => {
  await d.clearModals({ pause: 60 });
  await d.speed(0);
};
const now = () => view('({ tick: v.tick, run: v.run, timeline: v.saga.timeline?.number ?? 0, speed: window.hhDebug.screens().speed })');
/** The Saves tab's list, section by section. */
const list = async () => {
  await d.menuTab('saves');
  await waitFor(`document.querySelector('${T('menu-saves')}')?.dataset.ready === '1'`, 'the list');
  await waitFor(`!!document.querySelector('${T('saves-space')}')`, 'the space used');
  for (const head of await evaluate(`[...document.querySelectorAll('.save-timeline')].filter((t) => !t.querySelector('.list-row, [data-save-kind]')).map((t) => t.dataset.timeline)`)) await click(`.save-timeline[data-timeline="${head}"] .fold-head`);
  return evaluate(`(() => {
    const rows = (el) => [...el.querySelectorAll('[data-save-kind]')].map((r) => ({ id: r.dataset.save ?? r.querySelector('[data-save]')?.dataset.save, label: r.querySelector('.save-name').textContent, name: r.dataset.saveName, kind: r.dataset.saveKind, when: r.querySelector('.loadout-lines').textContent, size: Number(r.querySelector('.loadout-lines').dataset.size) }));
    const of = (id) => { const s = document.querySelector('[data-testid="saves-' + id + '"]'); return s ? rows(s) : null; };
    return { kept: of('kept'), latest: of('latest'), quests: of('quests'), timelines: of('timelines'),
      groups: [...document.querySelectorAll('[data-testid="saves-timelines"] [data-timeline]')].map((g) => ({ timeline: Number(g.dataset.timeline), folded: g.classList.contains('save-timeline'), rows: rows(g).map((r) => r.label) })),
      // Less Cheats' "New game from…", which names its starts.
      text: [...document.querySelector('[data-testid="menu-saves"]').children].filter((c) => c.dataset.testid !== 'new-game-from').map((c) => c.textContent).join(' '), space: Number(document.querySelector('[data-testid="saves-space"]')?.dataset.bytes ?? 0) };
  })()`);
};
const rowSel = (kind, name) => `[data-save-kind="${kind}"][data-save-name=${q(name)}]`;
const loadRow = (kind, name) => across(() => click(`${rowSel(kind, name)} ${T('save-load')}`));
/** Keep on a row: its box, a name, Enter. */
const keepRow = async (kind, name, as) => {
  await click(`${rowSel(kind, name)} ${T('save-keep')}`);
  await waitFor(`!!document.querySelector(${q(`${rowSel(kind, name)} input`)})`, 'the name box');
  await evaluate(`(() => { const i = document.querySelector(${q(`${rowSel(kind, name)} input`)}); i.value = ${q(as)}; i.dispatchEvent(new Event('input', { bubbles: true })); })()`);
  await sleep(60);
  await evaluate(`document.querySelector(${q(`${rowSel(kind, name)} input`)}).dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }))`);
  await waitFor(`!!document.querySelector(${q(rowSel('kept', as))})`, `${as} among the kept`);
};
const libraries = () => evaluate(`JSON.stringify(Object.keys(localStorage).filter((k) => /librar|loadout|talent|startup/i.test(k)).sort().map((k) => [k, localStorage.getItem(k)]))`);
/** Something of the player's in both libraries, and the startup mark. */
const fillLibraries = async () => {
  const took = await evaluate(`[window.hhDebug.act({ type: 'save_loadout', name: 'Mine', program: 0, slot: null }), window.hhDebug.act({ type: 'save_talents', name: 'My talents', slot: null })]`);
  say(`saved a program and a talent setup: ${took}`);
  await sleep(300);
};
/** What a download would have saved: its text. */
const downloads = () =>
  evaluate(`(() => {
    window.__files = [];
    const real = URL.createObjectURL;
    URL.createObjectURL = (blob) => { blob.text().then((t) => window.__files.push(t)); return real.call(URL, blob); };
    HTMLAnchorElement.prototype.click = function () {};
  })()`);
const lastFile = async () => {
  await waitFor('window.__files.length > 0', 'the file', 20000);
  return evaluate('window.__files.pop()');
};
const pick = (testid, body) =>
  evaluate(`(() => {
    const f = document.querySelector('[data-testid="file-input"]');
    f.click = () => {};
    document.querySelector('[data-testid="${testid}"]').click();
    const dt = new DataTransfer();
    dt.items.add(new File([window.__pick ?? ${q(body)}], 'x.json', { type: 'application/json' }));
    f.files = dt.files;
    f.dispatchEvent(new Event('change', { bubbles: true }));
  })()`);

const parts = {
  async splash() {
    await visit();
    let rows = await slotRows();
    check(rows.length === 3 && rows.every((r) => r.empty), 'a first visit shows the splash with three empty slots', rows);
    check(!(await exists(T('splash-continue'))), 'no Continue with nothing to continue');
    await evaluate(`window.dispatchEvent(new PageTransitionEvent('pageshow', { persisted: true }))`);
    check((await d.noticeText()) === '', 'back to the page from another one: no word of another tab');
    await click(T('slot-new-1'));
    await waitFor(`!!document.querySelector('${T('mode-view')}')`, 'the mode view');
    const modes = await evaluate(`[...document.querySelectorAll('.splash-mode')].map((m) => ({ id: m.dataset.mode, on: m.getAttribute('aria-checked'), off: m.disabled, text: m.textContent }))`);
    check(modes.map((m) => m.id).join() === 'relaxed,hands_on,programmer,ultraviolet' && modes.every((m) => m.off === (m.id !== 'programmer') && m.on === String(m.id === 'programmer')), 'four modes, Programmer alone to choose and chosen', modes.map((m) => m.id));
    check(!/soon/i.test(await text(T('mode-view'))), 'no "coming soon"');
    await click(T('mode-start'));
    await waitFor(`!!document.querySelector('${T('scene')}')`, "Act 1's opening scene", 15000);
    check(true, "Start plays Act 1's opening scene");
    check((await evaluate(`JSON.parse(localStorage.getItem('hh.save')).mode`)) === 'programmer', 'the slot records its mode');
    await quiet();
    await d.jump(40);
    await quiet();
    const at = await now();
    await refresh();
    check((await now()).tick === at.tick && (await exists('#day')), 'a refresh lands back in the game', at);
    await d.speed(3);
    await sleep(1200);
    await visit();
    const line = await text(T('splash-continue-line'));
    check(/^Programmer · Year \d+ · Run 1$/.test(line), 'a new visit shows the splash with Continue', line);
    check((await slotRows()).map((r) => r.empty).join() === 'false,true,true', 'one slot in use', (await slotRows())[0].text);
    const t0 = await view('v.tick');
    await sleep(3000);
    check((await view('v.tick')) === t0, 'no game day passes while the splash shows', t0);
    await click(T('splash-continue'));
    await waitFor(GAME, 'the game');
    await sleep(1500);
    const t1 = (await now()).tick;
    check(t1 > t0 && t1 < t0 + 40, 'Continue plays on from there, no days owed', [t0, t1]);
    await d.speed(0);
    await d.panel('menu');
    await click(T('skip-splash'));
    await sleep(100);
    await visit(GAME);
    check(true, 'with Skip splash screen on, a new visit lands in the game');
    await title();
    check(await exists(T('splash-continue')), 'Title screen, with Skip on, still opens the splash');
    check(await evaluate(`document.querySelector('${T('skip-splash')}').checked`), 'the splash has the checkbox too');
    await click(T('slot-delete-1'));
    check(/slot 1/.test(await text('.splash-confirm')) && !(await slotRows())[0].empty, 'Delete asks first', await text('.splash-confirm'));
    await across(() => click(T('slot-delete-confirm')), SPLASH);
    check((await slotRows()).every((r) => r.empty), 'deleted');
    await visit();
    check((await slotRows()).every((r) => r.empty), 'with no game to load, the splash shows with Skip on');
    // The Settings and About panels work with no game in hand.
    await click(T('splash-open-settings'));
    check((await exists(T('hide-seen-popups'))) && (await exists(T('wipe-everything'))) && !(await exists('#cheats-toggle')), 'Settings with no game');
    await click(T('splash-back'));
    await click(T('splash-open-about'));
    check((await text(T('splash-about'))).length > 100, 'About');
    await click(T('splash-back'));
    // A game this build can't read.
    await newGame(2);
    await quiet();
    await sleep(1200);
    await evaluate(`(() => { const s = JSON.parse(localStorage.getItem('hh.save.2')); s.state = '{"tick":3}'; s.revision = 1; localStorage.setItem('hh.save.2', JSON.stringify(s)); window.dispatchEvent(new StorageEvent('storage', { key: 'hh.save.2' })); })()`);
    await refresh(SPLASH);
    check((await slotRows()).every((r) => r.empty) && /could not be/.test(await d.noticeText()), 'a game that cannot be read: set aside, the splash says so', await d.noticeText());
  },

  async slots() {
    await visit();
    await newGame(1);
    await quiet();
    await d.namedCheckpoint('mid_act2');
    await quiet();
    await d.jump(30);
    await fillLibraries();
    await quiet();
    const one = await now();
    const lib = await libraries();
    check(/Mine/.test(lib) && /My talents/.test(lib), 'a program and a talent setup in the libraries');
    await title();
    await newGame(2);
    await quiet();
    check((await now()).tick < one.tick, "slot 2's career is a new one", await now());
    check((await libraries()) === lib, 'a new career leaves the libraries as they are');
    await d.jump(70);
    await quiet();
    const two = await now();
    await refresh();
    check((await now()).tick === two.tick, 'a refresh stays in slot 2', two);
    await title();
    await across(() => click(T('slot-play-1')));
    check((await now()).tick === one.tick, "slot 1 is where it was left", one);
    const l1 = await list();
    check(l1.quests.length > 0 && l1.quests.every((r) => r.id === undefined || r.id.startsWith('1:')), "slot 1's list is its own", l1.quests.length);
    await refresh();
    check((await now()).tick === one.tick, 'a refresh stays in slot 1');
    await title();
    await click(T('slot-delete-2'));
    await click(T('slot-delete-confirm'));
    await waitFor(`document.querySelector('.splash-slot[data-slot="2"]').dataset.empty === '1'`, 'slot 2 empty');
    check(!(await slotRows())[0].empty, 'deleting slot 2 leaves slot 1');
    await click(T('splash-continue'));
    await waitFor(GAME, 'the game');
    await d.speed(0);
    check((await now()).tick === one.tick && (await list()).quests.length === l1.quests.length, "slot 1's game and checkpoints are whole");
    check((await libraries()) === lib, 'both libraries unchanged', lib.slice(0, 90));
    await title();
    await across(async () => {
      await click(T('slot-delete-1'));
      await click(T('slot-delete-confirm'));
    }, SPLASH);
    check((await slotRows()).every((r) => r.empty) && (await libraries()) === lib, 'every slot deleted, the libraries stay');
    await newGame(3);
    await quiet();
    await d.namedCheckpoint('mid_act2');
    await quiet();
    check(JSON.stringify(await view('v.library')).includes('"Mine"') && (await libraries()) === lib, 'and another slot plays with them');
  },

  async act1() {
    await visit();
    await newGame(1);
    await quiet();
    for (let i = 0; i < 3; i++) {
      await d.cheat({ kind: 'complete_quest' });
      await quiet();
      await d.jump(3);
      await quiet();
    }
    let l = await list();
    check(l.quests.length >= 4, 'each main quest opened is listed, and the run', l.quests.map((r) => r.label));
    check(l.timelines === null && !/timeline/i.test(l.text), 'nothing mentions a timeline');
    check(l.quests.some((r) => r.kind === 'run' && r.label === 'Run 1'), 'the one run, plainly');
    const at = await now();
    await d.setValue(T('keep-name'), 'Before the pad');
    await click(T('keep-now'));
    await waitFor(`!!document.querySelector(${q(rowSel('kept', 'Before the pad'))})`, 'the kept one');
    const first = l.quests.find((r) => r.kind === 'quest');
    await keepRow('quest', first.name, 'A quest');
    l = await list();
    check(l.kept.map((r) => r.name).join() === 'A quest,Before the pad' && l.quests.some((r) => r.name === first.name), 'Keep this moment, and Keep on a quest');
    await downloads();
    await click(`${rowSel('kept', 'A quest')} ${T('save-menu')}`);
    await click(T('save-export'));
    const file = JSON.parse(await lastFile());
    check(file.format === 'hh-save/2' && file.meta.name === 'A quest' && !file.body.actions, 'Export on a checkpoint', file.format);
    await click(`${rowSel('kept', 'A quest')} ${T('save-menu')}`);
    await sleep(50);
    if (!(await exists(T('save-delete')))) await click(`${rowSel('kept', 'A quest')} ${T('save-menu')}`);
    await click(T('save-delete'));
    await click(T('save-delete-confirm'));
    await waitFor(`!document.querySelector(${q(rowSel('kept', 'A quest'))})`, 'deleted');
    check((await list()).quests.some((r) => r.name === first.name), "deleting the kept copy leaves the quest's row");
    await d.jump(2);
    await quiet();
    const later = await now();
    await loadRow('quest', first.name);
    const back = await now();
    check(back.tick < at.tick && back.speed === 0, 'a jump to a quest, paused', [at.tick, back]);
    l = await list();
    check(l.latest.length >= 1, 'the present was autosaved');
    await loadRow('auto', l.latest[0].name);
    check((await now()).tick === later.tick, 'and is jumped back to', later);
    await list();
    await loadRow('kept', 'Before the pad');
    check((await now()).tick === at.tick, 'a jump to the kept moment');
  },

  async late() {
    const stamp = Date.now();
    await visit();
    await newGame(1);
    await quiet();
    await d.namedCheckpoint('mid_act2');
    await quiet();
    const born = await now();
    check(born.timeline === 4, 'New game from… in the Saves tab, into the slot in play', born);
    await keepNowAs('Kept early');
    const runs = [];
    for (let f = 0; f < 4; f++) {
      for (let r = 0; r < 2; r++) {
        await d.jump(3);
        await d.endRun();
        const n = await now();
        runs.push([n.timeline, n.run, n.tick]);
      }
      const from = (await now()).timeline;
      if (!(await d.toArrival({ days: 6 }))) say('no battle on screen: the fall played at once');
      for (let i = 0; i < 12 && (await now()).timeline === from; i++) {
        await d.clearModals({ pause: 60 });
        if ((await now()).timeline === from) await d.heldJump(1);
      }
      await quiet();
      const n = await now();
      runs.push([n.timeline, n.run, n.tick]);
    }
    say(`played to ${JSON.stringify(await now())} in ${((Date.now() - stamp) / 1000).toFixed(0)} s: ${JSON.stringify(runs)}`);
    const at = await now();
    let l = await list();
    const g = Object.fromEntries(l.groups.map((x) => [x.timeline, x]));
    say(`groups: ${JSON.stringify(l.groups)}`);
    const T0 = at.timeline;
    check(T0 >= 7, 'past timeline 3', T0);
    check(g[T0 - 1]?.folded && g[T0 - 1].rows.length === 3, 'the previous timeline: every run, folded', g[T0 - 1]);
    check(g[T0 - 2]?.rows.join() === `Timeline ${T0 - 2}` && !g[T0 - 2].folded, 'the one before it: its start only', g[T0 - 2]);
    check(l.groups.filter((x) => x.timeline > 0).length <= 5, 'five timelines at most', l.groups.length);
    check(l.latest.length <= 5, 'at most five autosaves', l.latest.length);
    // Sizes, late in a career.
    const by = (rows) => rows.map((r) => r.size);
    const all = [...l.kept, ...l.latest, ...l.quests, ...l.timelines];
    const total = by(all).reduce((a, x) => a + x, 0);
    say(`sizes: one checkpoint ${Math.min(...by(all))} to ${Math.max(...by(all))} B; ${all.length} rows ${total} B; the site uses ${l.space} B`);
    const parts = await evaluate(`(() => { const s = JSON.parse(localStorage.getItem('hh.save')); const g = JSON.parse(s.state); return { save: JSON.stringify(s).length, state: s.state.length, actions: window.hhDebug.actionCount(), run: JSON.stringify(g.run).length, career: JSON.stringify(g.career).length }; })()`);
    say(`the game in play: ${JSON.stringify(parts)}`);
    check(l.space > 0, 'the space used is shown', await text(T('saves-space')));
    // An earlier run, and back.
    const target = l.timelines.find((r) => r.name === `Timeline ${T0 - 1}, Run 2`);
    const want = runs.find(([t, r]) => t === T0 - 1 && r === 2);
    await loadRow('run', target.name);
    let n = await now();
    check(n.tick === want[2] && n.timeline === want[0] && n.run === 2 && n.speed === 0, 'a jump to an earlier run lands paused on its first day', [want, n]);
    l = await list();
    check(l.groups.some((x) => x.timeline === T0), 'later checkpoints stay after the jump');
    await loadRow('auto', l.latest[0].name);
    n = await now();
    check(n.tick === at.tick && n.run === at.run, 'the present is jumped back to', n);
    // A quest: the list holds those opened since Mid-Act 2 was loaded.
    l = await list();
    if (l.quests.length === 0) {
      await d.cheat({ kind: 'complete_quest' });
      await quiet();
      await d.jump(1);
      await quiet();
      l = await list();
    }
    say(`quests: ${JSON.stringify(l.quests.map((r) => [r.label, r.when]))}`);
    const quest = l.quests.at(-1);
    if (quest) {
      await d.jump(5);
      await quiet();
      const before = await now();
      await loadRow('quest', quest.name);
      n = await now();
      const title0 = await view('v.quest?.title ?? v.quest?.name ?? ""');
      check(n.speed === 0 && n.tick <= before.tick && title0 === quest.name, 'a jump to a quest lands paused where it opened', [quest.name, title0, n]);
      l = await list();
      await loadRow('auto', l.latest[0].name);
      check((await now()).tick === before.tick, 'and back to the present');
    } else check(false, 'a main quest to jump to');
    await refresh();
    check((await list()).kept.some((r) => r.name === 'Kept early'), 'a kept checkpoint outlasts all that rolled off and a refresh');
    // A jump back into Act 1 or an earlier timeline replaces that run's row as it is played again.
    writeFileSync(resolve(out, 'late.json'), JSON.stringify(await list(), null, 1));
    await shot('late');
  },

  async old() {
    // A browser as the build before 632 left it: `hh.save` with no mode or slot, its actions in a
    // version 2 database beside named saves.
    await visit();
    await newGame(1);
    await quiet();
    await d.namedCheckpoint('mid_act2');
    await quiet();
    await d.jump(2);
    await fillLibraries();
    await quiet();
    await sleep(1300);
    const at = await now();
    const actions = await evaluate('window.hhDebug.actionCount()');
    const lib = await libraries();
    await evaluate(`(async () => {
      const ask = (r) => new Promise((ok, no) => { r.onsuccess = () => ok(r.result); r.onerror = () => no(r.error); });
      let db = await ask(indexedDB.open('helium-hustle'));
      const at = db.transaction('actions').objectStore('actions');
      const [keys, chunks] = [await ask(at.getAllKeys()), await ask(at.getAll())];
      db.close();
      const s = JSON.parse(localStorage.getItem('hh.save'));
      delete s.mode; delete s.playedAt; delete s.actionsFrom;
      window.dispatchEvent(new StorageEvent('storage', { key: 'hh.save' }));
      localStorage.setItem('hh.save', JSON.stringify(s));
      localStorage.removeItem('hh.slot');
      await ask(indexedDB.deleteDatabase('helium-hustle'));
      const open = indexedDB.open('helium-hustle', 2);
      open.onupgradeneeded = () => ['meta', 'body', 'kv', 'actions'].forEach((n) => open.result.createObjectStore(n));
      db = await ask(open);
      const t = db.transaction(['meta', 'body', 'kv', 'actions'], 'readwrite');
      t.objectStore('meta').put({ id: 'x', kind: 'named', name: 'Old', at: 1 }, 'x');
      t.objectStore('body').put('{}', 'x');
      t.objectStore('kv').put('{}', 'points');
      keys.forEach((k, i) => t.objectStore('actions').put(chunks[i], k));
      await new Promise((ok) => (t.oncomplete = ok));
      db.close();
    })()`);
    await visit();
    check((await text(T('splash-continue-line'))).startsWith('Programmer · Timeline 4'), 'the game in play is slot 1, a Programmer game', await text(T('splash-continue-line')));
    await click(T('splash-continue'));
    await waitFor(GAME, 'the game');
    await d.speed(0);
    check((await now()).tick === at.tick && (await evaluate('window.hhDebug.actionCount()')) === actions, 'the same day, its whole action list', [at.tick, actions]);
    check((await libraries()) === lib, 'both libraries untouched');
    const l = await list();
    check(l.kept.length === 0 && !/Old/.test(l.text), 'the old saves are gone');
    // Browsers that keep nothing: no IndexedDB, then no storage at all.
    const without = async (source, what) => {
      const id = (await send('Page.addScriptToEvaluateOnNewDocument', { source })).result.identifier;
      await visit();
      await newGame(3);
      await quiet();
      const t0 = (await now()).tick;
      await d.speed(3);
      await sleep(1200);
      await d.speed(0);
      check((await now()).tick > t0, `${what}: a new game plays`, await d.noticeText());
      await d.menuTab('saves');
      check(await exists(T('saves-not-kept')), `${what}: the Saves tab says nothing is kept`);
      await send('Page.removeScriptToEvaluateOnNewDocument', { identifier: id });
    };
    await keepNowAs('Of the deleted career');
    await title();
    // Deleted while the database can't be reached: its checkpoints go on the next visit.
    const shut = (await send('Page.addScriptToEvaluateOnNewDocument', { source: `Object.defineProperty(window, 'indexedDB', { value: undefined });` })).result.identifier;
    await visit();
    await across(async () => {
      await click(T('slot-delete-1'));
      await click(T('slot-delete-confirm'));
    }, SPLASH);
    await send('Page.removeScriptToEvaluateOnNewDocument', { identifier: shut });
    await visit();
    await newGame(1);
    await quiet();
    const next = await list();
    check(next.kept.length === 0 && next.timelines === null, "a slot deleted with no IndexedDB leaves nothing to the slot's next career");
    await title();
    await across(async () => {
      await click(T('slot-delete-1'));
      await click(T('slot-delete-confirm'));
    }, SPLASH);
    await without(`Object.defineProperty(window, 'indexedDB', { value: undefined });`, 'no IndexedDB');
    await without(`for (const k of ['localStorage', 'sessionStorage']) Object.defineProperty(window, k, { get() { throw new DOMException('blocked', 'SecurityError'); } }); Object.defineProperty(window, 'indexedDB', { value: undefined });`, 'no storage');
    b.errors.length = 0; // The blocked pages' own warnings.
  },

  async size() {
    // The most a slot holds: every main quest, two timelines of ten runs, five autosaves, three
    // kept; from Mid-Act 2's base on, so each is a late state.
    await visit();
    await newGame(1);
    await quiet();
    await d.namedCheckpoint('mid_act2');
    await quiet();
    for (let f = 0; f < 2; f++) {
      for (let r = 0; r < 9; r++) {
        await d.jump(1);
        await d.endRun();
      }
      const from = (await now()).timeline;
      if (f === 0) {
        await d.toArrival({ days: 6 });
        for (let i = 0; i < 12 && (await now()).timeline === from; i++) {
          await d.clearModals({ pause: 60 });
          if ((await now()).timeline === from) await d.heldJump(1);
        }
        await quiet();
      }
    }
    for (const n of ['a', 'b', 'c']) {
      await d.jump(1);
      await keepNowAs(n);
    }
    const l = await list();
    const mean = (rows) => Math.round(rows.reduce((a, r) => a + r.size, 0) / Math.max(1, rows.length));
    const quests = await evaluate(`document.querySelectorAll('#set-quest option').length`);
    say(`runs ${l.timelines.length} of mean ${mean(l.timelines)} B, kept ${l.kept.length} of ${mean(l.kept)} B, quests ${l.quests.length} (${quests} in the chain), the site ${l.space} B`);
  },

  async files() {
    await visit();
    await newGame(1);
    await quiet();
    await d.namedCheckpoint('mid_act2');
    await quiet();
    await fillLibraries();
    await keepNowAs('Second act');
    const one = await now();
    await title();
    await newGame(3);
    await quiet();
    await d.jump(25);
    await quiet();
    await keepNowAs('Third slot');
    const three = await now();
    const lib = await libraries();
    const l3 = await list();
    await downloads();
    await click(T('export-everything'));
    const backup = await lastFile();
    const f = JSON.parse(backup);
    check(f.games.map((g) => g.slot).join() === '1,3' && f.slot === 3 && f.checkpoints.length >= 4, 'the backup holds both slots', [f.format, f.games.length, f.checkpoints.length, backup.length]);
    await d.panel('menu');
    await click(T('wipe-everything'));
    await across(() => click(T('wipe-confirm')), SPLASH);
    check((await slotRows()).every((r) => r.empty) && (await evaluate(`Object.keys(localStorage).filter((k) => k.startsWith('hh.save')).length`)) === 0, 'Wipe everything empties every slot', await evaluate('Object.keys(localStorage).join()'));
    await newGame(2);
    await quiet();
    check((await list()).kept.length === 0 && !/Mine/.test(await libraries()), 'and the checkpoints and libraries');
    await d.jump(9);
    await quiet();
    const odd = await now();
    await list();
    await evaluate(`window.__pick = ${q(backup)}`);
    await pick('import-everything', '');
    await waitFor(`!!document.querySelector('${T('backup-replace')}')`, 'the question');
    await across(() => click(T('backup-replace')));
    check((await now()).tick === three.tick && (await now()).speed === 0, "the backup's game, paused", await now());
    let l = await list();
    check(l.kept.map((r) => r.name).join() === 'Third slot' && l.quests.length === l3.quests.length, 'its kept checkpoint and quests are back');
    check((await libraries()) === lib, 'and the libraries');
    check(l.latest.length > 0, 'the game played since joined the autosaves', [odd.tick, l.latest.map((r) => r.when)]);
    await title();
    check((await slotRows()).map((r) => r.empty).join() === 'false,true,false', 'the slots are as they were');
    await across(() => click(T('slot-play-1')));
    check((await now()).tick === one.tick, "slot 1's game too", one);
    l = await list();
    check(l.kept.map((r) => r.name).join() === 'Second act', "and its kept one: it outlasts an export, a wipe, and an import");
  },

  async looks() {
    await visit();
    await newGame(1);
    await quiet();
    await d.namedCheckpoint('mid_act2');
    await quiet();
    await d.jump(3);
    await d.endRun();
    await d.jump(3);
    await d.endRun();
    await keepNowAs('Before the second wave');
    await title();
    await newGame(2);
    await quiet();
    await d.jump(20);
    for (const theme of process.argv[3] ? [process.argv[3]] : ['dark', 'light']) {
      await evaluate(`localStorage.setItem('hh.theme', '${theme}')`);
      for (const [w, h] of [[1280, 720], [2560, 1330]]) {
        const name = `${theme}-${w}`;
        await send('Emulation.setDeviceMetricsOverride', { width: w, height: h, deviceScaleFactor: 1, mobile: false });
        await visit();
        const over = await evaluate(`(() => { const s = document.querySelector('.splash-scroll'); return [s.scrollHeight - s.clientHeight, s.scrollWidth - s.clientWidth]; })()`);
        check(over[0] <= 0 && over[1] <= 0, `${name}: the splash fits with no scroll bar`, over);
        await shot(`splash-${name}`);
        await click(T('slot-delete-1'));
        await sleep(100);
        await shot(`splash-delete-${name}`);
        await click(T('slot-new-3'));
        await sleep(150);
        await shot(`modes-${name}`);
        await click(T('splash-back'));
        await click(T('splash-open-settings'));
        await sleep(150);
        await shot(`settings-${name}`);
        await click(T('splash-back'));
        await click(T('slot-play-1'));
        await waitFor(`${GAME} && window.hhDebug?.view()?.saga.timeline?.number === 4`, 'slot 1');
        await list();
        await sleep(150);
        await shot(`saves-${name}`);
      }
    }
  },
};

async function keepNowAs(name) {
  await d.menuTab('saves');
  await d.setValue(T('keep-name'), name);
  await sleep(60);
  await click(T('keep-now'));
  await waitFor(`!!document.querySelector(${q(rowSel('kept', name))})`, `${name} kept`);
}

try {
  if (!parts[PART]) throw new Error(`a part: ${Object.keys(parts).join(', ')}`);
  await parts[PART]();
} catch (e) {
  check(false, `stopped: ${e.message}`);
  await shot(`stopped-${PART}`).catch(() => {});
}
if (b.errors.length) check(false, 'page errors', b.errors.slice(0, 5).join(' | ').slice(0, 1200));
say(failures ? `${failures} FAILED` : 'all ok');
b.close();
process.exitCode = failures ? 1 : 0;
