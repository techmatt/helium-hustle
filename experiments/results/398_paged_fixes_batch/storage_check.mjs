// 398's browser check of the game in play's storage (part 3): the action list moved to
// IndexedDB (web/src/gameActions.ts), `hh.save` keeping the state, the small fields and the
// actions not yet stored. Done when a career several times Timeline 4's size still autosaves.
// Against `vite preview` (HH_URL):
//   HH_URL=<vite preview> node experiments/results/398_paged_fixes_batch/storage_check.mjs
// HH_ACTIONS: the action count to build to (default 5 x 11,236, the strong sim player's
// count at Act 2 Timeline 4). Output (the profile, result.json, sizes.json) goes to
// out/398_paged_fixes_batch/storage_check/.
//
// What it does:
//  1. A save written by the build before 398 (the whole list inline in `hh.save`) loads with
//     the same action count and fingerprint, and its next save moves the list to IndexedDB.
//  2. New game from Act 2 Timeline 4, then cheap legal actions (a grant of 1 credit through
//     the page's debug hook, each through `act`, so recorded, logged and saved as any) until
//     the list is HH_ACTIONS long. Every action writes `hh.save`: no "Autosave failed".
//  3. `hh.save`'s size (reported), the action count and fingerprint, then a reload: the same
//     count and fingerprint, no notice, nothing set aside. A few days played after it.
//  4. That big game saved in the Menu and loaded back (a load writes its whole list to
//     IndexedDB before the page reloads): the same count and fingerprint.
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { launch, driver, sleep, q } from '../../../web/scripts/cdp.mjs';

const here = resolve(dirname(fileURLToPath(import.meta.url)), '../../../out/398_paged_fixes_batch/storage_check');
mkdirSync(here, { recursive: true });
const url = process.env.HH_URL;
if (!url) throw new Error('HH_URL');
const TARGET = Number(process.env.HH_ACTIONS ?? 5 * 11236);
const b = await launch({ width: 1600, height: 900, profileRoot: resolve(here, 'profile') });
const { evaluate, send } = b;
const d = driver(b, { url: `${url}?dev`, settle: 700 });
const { waitFor, click, menuTab, clearModals, speed, text, load, debugMenu, namedCheckpoint } = d;

const results = [];
const say = (...a) => console.log(a.map((x) => (typeof x === 'string' ? x : JSON.stringify(x))).join(' '));
const check = (name, ok, detail = '') => {
  results.push({ name, ok: !!ok, detail: typeof detail === 'string' ? detail : JSON.stringify(detail) });
  say(ok ? 'PASS' : 'FAIL', name, detail);
};

/** The page's own reading (Settings' Developer line): `N actions · fingerprint F`. */
const debugInfo = async () => {
  await debugMenu();
  const t = (await text('#debug-info')) ?? '';
  const m = /(\d+) actions · fingerprint (\S+)/.exec(t);
  return m ? { actions: Number(m[1]), fingerprint: m[2] } : { actions: -1, fingerprint: `unread: ${t}` };
};
/** What storage holds: `hh.save`'s length and form, and the action count it names (the
 * stored count, checked against the chunks in IndexedDB, plus the tail). */
const stored = () =>
  evaluate(`new Promise((done) => {
    const raw = localStorage.getItem('hh.save') ?? '';
    const s = raw ? JSON.parse(raw) : null;
    const out = { chars: raw.length, paged: !!s && typeof s.actionsKey === 'string', inline: !!s && Array.isArray(s.actions) };
    if (!out.paged) return done(JSON.stringify({ ...out, actions: out.inline ? s.actions.length : -1 }));
    const open = indexedDB.open('helium-hustle');
    open.onerror = () => done(JSON.stringify({ ...out, error: String(open.error) }));
    open.onsuccess = () => {
      const st = open.result.transaction(['actions'], 'readonly').objectStore('actions');
      const range = IDBKeyRange.bound(s.actionsKey + '#', s.actionsKey + '#\\uffff');
      const all = st.getAll(range);
      all.onsuccess = () => {
        const inStore = all.result.reduce((n, t) => n + JSON.parse(t).length, 0);
        open.result.close();
        done(JSON.stringify({ ...out, stored: s.actionsStored, tail: s.actionsTail.length, inStore, actions: s.actionsStored + s.actionsTail.length }));
      };
    };
  })`).then(JSON.parse);
const notice = async () => ((await text('#notice')) ?? '').trim();
const asideCount = () => evaluate(`JSON.parse(localStorage.getItem('hh.save.aside') ?? '[]').length`);
const reloaded = async (go, what, ms = 120000) => {
  await evaluate('window.__stale = true');
  await go();
  for (const end = Date.now() + ms; ; await sleep(200)) {
    if (Date.now() > end) throw new Error(`timed out waiting for ${what}: ${await notice().catch(() => '')}`);
    const ok = await evaluate(`!window.__stale && !!document.querySelector('.nav-tile') && !!document.getElementById('day')`).catch(() => false);
    if (ok) break;
  }
  await sleep(1000);
};
/** `n` grants of 1 credit in the page, in batches; returns how many the page took. */
const addActions = async (n) => {
  let took = 0;
  const t0 = Date.now();
  while (took < n) {
    const batch = Math.min(500, n - took);
    const got = await evaluate(`(() => { let k = 0; for (let i = 0; i < ${batch}; i++) { if (!window.hhDebug.cheat({ kind: 'grant', resource: 'credits', amount: '1' })) break; k++; } return k; })()`);
    took += got;
    if (got < batch) throw new Error(`a grant was refused after ${took}: ${await notice()}`);
    if (took % 5000 < batch) say(`  ${took}/${n} actions added, ${((Date.now() - t0) / took).toFixed(2)} ms each; notice: ${await notice()}`);
  }
  return took;
};
const sizes = {};

try {
  await load();
  await clearModals();

  // ---- 1: a save from before 398 (inline) loads and migrates ------------------------------
  // Paused, so no day passes between the readings (a save reloads at its speed).
  await speed(0);
  await addActions(30);
  await sleep(1500);
  const before1 = await debugInfo();
  const s1 = await stored();
  // Rebuild hh.save as the build before 398 wrote it: the whole list inline.
  const full = await evaluate(`new Promise((done) => {
    const s = JSON.parse(localStorage.getItem('hh.save'));
    if (!s.actionsKey) return done(JSON.stringify(s));
    const open = indexedDB.open('helium-hustle');
    open.onsuccess = () => {
      const all = open.result.transaction(['actions'], 'readonly').objectStore('actions').getAll(IDBKeyRange.bound(s.actionsKey + '#', s.actionsKey + '#\\uffff'));
      all.onsuccess = () => {
        const actions = all.result.flatMap((t) => JSON.parse(t)).slice(0, s.actionsStored).concat(s.actionsTail);
        const { actionsKey, actionsStored, actionsTail, ...rest } = s;
        open.result.close();
        done(JSON.stringify({ ...rest, actions }));
      };
    };
  })`);
  // The page stands down (as if another tab took the game) and writes nothing more, so the
  // reload reads the patch (web/TESTING.md).
  await evaluate(`window.dispatchEvent(new StorageEvent('storage', { key: 'hh.save' })); localStorage.setItem('hh.save', ${q(full)});`);
  await load();
  await clearModals();
  const after1 = await debugInfo();
  check('a pre-398 inline save loads with the same action count and fingerprint', after1.actions === before1.actions && after1.fingerprint === before1.fingerprint, { before1, after1, wasPaged: s1.paged });
  await addActions(1);
  await sleep(1500);
  const m1 = await stored();
  check('its next saves move the list to IndexedDB', m1.paged && m1.actions === after1.actions + 1 && m1.inStore >= m1.stored, m1);

  // ---- 2: Act 2 Timeline 4, built up to HH_ACTIONS actions --------------------------------
  await namedCheckpoint('act2_timeline4', { ms: 60000 });
  await clearModals();
  await speed(0);
  const start = await debugInfo();
  sizes.t4 = await stored();
  say('Timeline 4 start', start, sizes.t4);
  const want = Math.max(0, TARGET - start.actions);
  say(`adding ${want} actions to reach ${TARGET}`);
  await addActions(want);
  await sleep(2500);
  const big = await debugInfo();
  sizes.big = await stored();
  sizes.estimate = JSON.parse(await evaluate(`navigator.storage.estimate().then((e) => JSON.stringify({ quota: e.quota, usage: e.usage }))`));
  sizes.localStorageChars = await evaluate(`Object.keys(localStorage).reduce((n, k) => n + k.length + (localStorage.getItem(k) ?? '').length, 0)`);
  say('built', big, sizes.big);
  check(`the career reached ${TARGET} actions`, big.actions >= TARGET, big);
  check('no "Autosave failed" while building it', !/Autosave failed/.test(await notice()), await notice());
  check("hh.save names every action (stored count + tail = the page's count)", sizes.big.paged && sizes.big.actions === big.actions, sizes.big);
  check('the store holds at least the stored count', sizes.big.inStore >= sizes.big.stored, sizes.big);
  check('hh.save stays small (under 0.5 M characters)', sizes.big.chars < 500000, `${sizes.big.chars} chars`);

  // ---- 3: reload ---------------------------------------------------------------------------
  const aside0 = await asideCount();
  await load();
  await clearModals();
  const again = await debugInfo();
  check('after a reload: the same action count', again.actions === big.actions, { big, again });
  check('after a reload: the same fingerprint', again.fingerprint === big.fingerprint, { big, again });
  check('after a reload: no notice, nothing set aside', !/could not|set aside|failed/i.test(await notice()) && (await asideCount()) === aside0, await notice());
  await speed(10);
  await sleep(4000);
  await speed(0);
  await sleep(1500);
  const played = await debugInfo();
  const s3 = await stored();
  check('days played after it still autosave', !/Autosave failed/.test(await notice()) && s3.paged && s3.actions === played.actions, { played, s3 });

  // ---- 4: the big game through the Menu: saved, loaded back ------------------------------
  await menuTab('saves');
  await evaluate(`(() => { const el = document.querySelector('[data-testid="save-name"]'); el.value = 'big'; el.dispatchEvent(new Event('input', { bubbles: true })); })()`);
  await click('[data-testid="save-new"]', 'save as big');
  await waitFor(`!!document.querySelector('[data-save-name="big"]')`, "big's row", 30000);
  const atSave = await debugInfo();
  await addActions(5);
  await menuTab('saves');
  await reloaded(() => click('[data-save-name="big"] [data-testid="save-load"]', 'load big'), 'the load of big');
  await clearModals();
  const loadedBig = await debugInfo();
  const s4 = await stored();
  check('the Menu save of the big game loads back: same count and fingerprint', loadedBig.actions === atSave.actions && loadedBig.fingerprint === atSave.fingerprint, { atSave, loadedBig });
  check('the load wrote its list to IndexedDB first (no long tail)', s4.paged && s4.tail <= 1 && s4.actions === loadedBig.actions, s4);
  check('no notice after the load', !/could not|failed/i.test(await notice()), await notice());
  sizes.afterLoad = s4;
} catch (e) {
  check('the check ran to its end', false, e?.stack ?? String(e));
}
check('no page error', b.errors.length === 0, b.errors.join(' | ').slice(0, 600));
writeFileSync(resolve(here, 'sizes.json'), JSON.stringify(sizes, null, 1));
writeFileSync(resolve(here, 'result.json'), JSON.stringify(results, null, 1));
const failed = results.filter((r) => !r.ok);
say(`${results.length - failed.length}/${results.length} passed`);
await b.close();
process.exit(failed.length ? 1 : 0);
