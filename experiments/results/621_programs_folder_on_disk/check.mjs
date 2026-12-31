// 621's browser check, on this tree's builds (`npm run build`, and the deploy build in out/pages-build:
// `HH_DEPLOY=1 npx vite build` in web/), from the repo root:
//
//   PORT=51805 node experiments/results/621_programs_folder_on_disk/check.mjs
//
// It starts its own `vite preview` for each part: the libraries' files in a folder of its own
// (`HH_LIBRARY_DIR`), an automated page without that override, and the deploy build.
import { spawn, spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, q, sleep } from '../../../web/scripts/cdp.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const out = resolve(root, 'out/621_programs_folder_on_disk');
const lib = join(out, 'library');
const SYNCED = 'C:/Code/gdrive-sync/helium-hustle';
const port = Number(process.env.PORT ?? 51805);
mkdirSync(out, { recursive: true });
rmSync(lib, { recursive: true, force: true });
let failed = false;
const check = (name, ok, note = '') => {
  if (!ok) failed = true;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note === '' ? '' : `: ${note}`}`);
};
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);

/** Runs `f(url)` against a `vite preview` with `env`. */
const served = async (env, base, f) => {
  const clean = { ...process.env, ...env };
  if (!('HH_LIBRARY_DIR' in env)) delete clean.HH_LIBRARY_DIR;
  const p = spawn(process.execPath, ['node_modules/vite/bin/vite.js', 'preview', '--port', String(port), '--strictPort'], { cwd: join(root, 'web'), env: clean, stdio: 'ignore' });
  const url = `http://localhost:${port}${base}`;
  try {
    for (let i = 0; i < 100; i++) {
      if (await fetch(url).then((r) => r.ok, () => false)) break;
      await sleep(200);
    }
    await f(url);
  } finally {
    if (process.platform === 'win32') spawnSync('taskkill', ['/T', '/F', '/PID', String(p.pid)], { stdio: 'ignore' });
    else p.kill();
    await sleep(500);
  }
};
const list = (dir) => (existsSync(dir) ? readdirSync(dir, { withFileTypes: true }).filter((f) => f.isFile()).map((f) => f.name).sort() : []);
const file = (kind, name) => readFileSync(join(lib, kind, name), 'utf8');
const old = (kind, stem) => list(join(lib, kind, 'old')).filter((f) => new RegExp(`^${stem} \\d{4}-\\d\\d-\\d\\d_\\d\\d-\\d\\d-\\d\\d( \\d+)?\\.`).test(f));
/** Every file under the synced folder's two folders, with its time. */
const synced = () => ['programs', 'talents'].map((k) => join(SYNCED, k)).map((d) => (existsSync(d) ? readdirSync(d, { recursive: true }).map((f) => [f, statSync(join(d, f)).mtimeMs]) : null));

const b = await launch({ width: 1600, height: 1000, emulate: true, profileRoot: resolve(out, 'profile') });
const { evaluate, send } = b;
const before = synced();
/** Requests the page makes, by URL. */
await send('Page.addScriptToEvaluateOnNewDocument', { source: `window.__asked = []; const f = window.fetch; window.fetch = (u, ...r) => { window.__asked.push(String(u?.url ?? u)); return f(u, ...r); };` });
const view = (path) => evaluate(`window.hhDebug.view().${path}`);
const area = () => evaluate(`document.querySelector('[data-testid="text-editor-area"]').value`);
const rename = async (d, kind, i, name) => {
  const prefix = kind === 'programs' ? 'loadout' : 'talents';
  await d.click(`[data-testid="${prefix}-menu-${i}"]`);
  await sleep(150);
  await d.click(`[data-testid="${prefix}-rename-${i}"]`);
  await sleep(150);
  await d.type(name);
  await d.press('Enter', { text: '\r' });
  await sleep(500);
};
const remove = async (d, kind, i) => {
  const prefix = kind === 'programs' ? 'loadout' : 'talents';
  await d.click(`[data-testid="${prefix}-menu-${i}"]`);
  await sleep(150);
  await d.click(`[data-testid="${prefix}-delete-${i}"]`);
  await sleep(500);
};
const slot = (name) => view(`library.findIndex((l) => l.name === ${q(name)})`);

try {
  await served({ HH_LIBRARY_DIR: lib }, '/', async (url) => {
    // An empty library, with a file already there.
    mkdirSync(join(lib, 'programs'), { recursive: true });
    writeFileSync(join(lib, 'programs', 'Kept.txt'), 'idle\n');
    const d = driver(b, { url });
    await d.load();
    await sleep(500);
    check('2. a page with an empty library leaves the folder as it was', same(list(join(lib, 'programs')), ['Kept.txt']) && !existsSync(join(lib, 'programs', 'old')) && !existsSync(join(lib, 'talents')));
    await d.namedCheckpoint('mid_act2');
    await d.clearModals();
    await d.speed(0);
    await d.editSave(`(g) => { g.run.programs.forEach((p) => { p.entries = []; p.processors = 0; }); if (!g.career.flags.includes('cortex')) g.career.flags = [...g.career.flags, 'cortex'].sort(); }`);
    await d.clearModals();

    // Programs: save, save again, replace, rename, delete.
    await d.writeProgram(0, '# notes stay\nbuy regolith\n\nif energy > 5:\n  idle\n  load "Act2-Basic" into B');
    await d.saveProgram('Act2-Basic');
    await sleep(500);
    const first = file('programs', 'Act2-Basic.txt');
    check("1. save: the file is the editor's text", first.trimEnd() === (await area()).trimEnd(), JSON.stringify(first));
    await d.saveProgram('Act2-Basic');
    await sleep(500);
    check('1. a save that changes nothing makes no old copy', old('programs', 'Act2-Basic').length === 0);
    await d.writeProgram(0, 'idle\nload "Act2-Basic" into B');
    await d.saveProgram('Act2-Basic');
    await sleep(500);
    const olds = old('programs', 'Act2-Basic');
    check('1. replace: the new text, the old one in old/', file('programs', 'Act2-Basic.txt').trimEnd() === (await area()).trimEnd() && olds.length === 1 && file('programs/old', olds[0]) === first, olds.join());
    await rename(d, 'programs', await slot('Act2-Basic'), 'Act2-Resources');
    const files = list(join(lib, 'programs'));
    check('1. rename: the file takes the name, its own line with it, no old copy', same(files, ['Act2-Resources.txt', 'Kept.txt']) && file('programs', 'Act2-Resources.txt').includes('load "Act2-Resources"') && list(join(lib, 'programs/old')).length === 1, files.join());
    const last = file('programs', 'Act2-Resources.txt');
    await d.writeProgram(1, last);
    check('the file pastes back as the same lines', same(await view('programs[1].entries'), await view(`library[${await slot('Act2-Resources')}].entries`)));
    await remove(d, 'programs', await slot('Act2-Resources'));
    const gone = old('programs', 'Act2-Resources');
    check('1. delete: the file moves to old/', same(list(join(lib, 'programs')), ['Kept.txt']) && gone.length === 1 && file('programs/old', gone[0]) === last, gone.join());

    // 3. Names.
    for (const name of ['a/b: c?', 'PhaseB', 'phaseb', '..\\..\\up']) await d.saveProgram(name);
    await sleep(500);
    const named = list(join(lib, 'programs'));
    check('3. each name its own file, inside the folder', same(named, ['..%5C..%5Cup.txt', 'Kept.txt', 'PhaseB.txt', 'a%2Fb%3A c%3F.txt', 'phaseb (%2).txt'].sort()) && !existsSync(join(out, 'up.txt')), named.join());

    // A reload writes what is missing or differs, and nothing else.
    const n = list(join(lib, 'programs/old')).length;
    rmSync(join(lib, 'programs', 'PhaseB.txt'));
    writeFileSync(join(lib, 'programs', 'phaseb (%2).txt'), 'by hand\n');
    const entries = JSON.stringify(await view('library'));
    await d.load();
    await sleep(700);
    check('a load writes the missing file and the one that differs, the old in old/', existsSync(join(lib, 'programs', 'PhaseB.txt')) && file('programs', 'phaseb (%2).txt') === file('programs', 'PhaseB.txt') && list(join(lib, 'programs/old')).length === n + 1);
    check("4 (ruling). a file's edit changes nothing in the game", JSON.stringify(await view('library')) === entries);
    await d.clearModals();

    // The button.
    await d.openText();
    check('the button shows in the Library header', await d.exists('[data-testid="library"] .pv-head [data-testid="open-folder-programs"]'));
    await capture(b, join(out, 'library.png'));

    // 1. Talents.
    await d.panel('cortex');
    await sleep(500);
    const saveTalents = async (name) => {
      await d.setValue('#talents-name', name);
      await sleep(100);
      await d.click('[data-testid="talents-save-new"]');
      await sleep(500);
    };
    const nodes = await evaluate(`[...document.querySelectorAll('[data-node]')].map((x) => x.dataset.node)`);
    /** Any talent that takes a rank now. */
    const take = async () => {
      for (const id of nodes) {
        const was = await evaluate(`Number(document.querySelector('[data-node="${id}"]').dataset.rank)`);
        if ((await d.clickTalent(id).catch(() => was)) > was) return id;
      }
      return null;
    };
    check('the button shows in the Talents library', await d.exists('[data-testid="cortex-talents"] [data-testid="open-folder-talents"]'));
    await capture(b, join(out, 'talents.png'));
    await saveTalents('Plan/1');
    const setup = file('talents', 'Plan%2F1.json');
    const held = JSON.parse(setup);
    check('1. talents, save: one setup in the Export libraries format', held.format === 'hh-libraries/1' && same(held.talents, await view('talents')) && held.programs.length === 0);
    const took = await take();
    await saveTalents('Plan/1');
    const o = old('talents', 'Plan%2F1');
    check('1. talents, replace: the old one in old/', took !== null && file('talents', 'Plan%2F1.json') !== setup && o.length === 1 && file('talents/old', o[0]) === setup, `${took}: ${o.join()}`);
    await rename(d, 'talents', 0, 'Dreaming');
    check('1. talents, rename: no old copy', same(list(join(lib, 'talents')), ['Dreaming.json']) && list(join(lib, 'talents/old')).length === 1);
    const dreaming = JSON.stringify(await view('talents'));
    await remove(d, 'talents', 0);
    const od = old('talents', 'Dreaming');
    check('1. talents, delete: the file moves to old/', list(join(lib, 'talents')).length === 0 && od.length === 1, od.join());

    // Import libraries takes the single file back, and the import writes it out again.
    await d.closeTakeover('cortex');
    await d.menuTab('saves');
    await d.click('[data-testid="import-libraries"]');
    const doc = await send('DOM.getDocument');
    const input = await send('DOM.querySelector', { nodeId: doc.result.root.nodeId, selector: '[data-testid="file-input"]' });
    await send('DOM.setFileInputFiles', { nodeId: input.result.nodeId, files: [join(lib, 'talents', 'old', od[0])] });
    await sleep(800);
    check('5 (ruling). Import libraries takes the file, and writes it back', JSON.stringify(await view('talents')) === dreaming && same(list(join(lib, 'talents')), ['Dreaming.json']), await d.noticeText());

    // Who is answered.
    const ask = (headers, body = '{"kind":"programs","entries":[],"changes":[]}') => fetch(`${url}__libraries`, { method: 'POST', headers, body }).then((r) => r.status);
    const codes = [await ask({ 'Content-Type': 'application/json' }), await ask({ 'Content-Type': 'text/plain' }), await ask({ 'Content-Type': 'application/json', Origin: 'https://example.com' }), await ask({ 'Content-Type': 'application/json' }, '{"kind":"../x","entries":[],"changes":[]}')];
    check('the endpoint refuses another site and another folder', same(codes, [204, 403, 403, 400]), codes.join());

    // A write that fails: the save stands, one notice, and it is written once it can be.
    rmSync(lib, { recursive: true, force: true });
    mkdirSync(lib);
    writeFileSync(join(lib, 'programs'), 'in the way');
    await d.openText();
    await d.saveProgram('Stuck');
    await sleep(700);
    const notice = await d.noticeText();
    check('a failed write is said, and the save stands', (await slot('Stuck')) >= 0 && notice.includes('did not update their files'), notice);
    await d.saveProgram('Stuck2');
    await sleep(700);
    check('it is said once', !(await d.noticeText()).includes('did not update') && (await slot('Stuck2')) >= 0, await d.noticeText());
    rmSync(join(lib, 'programs'));
    await sleep(6000);
    check('it is written once the folder can be', list(join(lib, 'programs')).includes('Stuck.txt') && list(join(lib, 'programs')).includes('Stuck2.txt'), list(join(lib, 'programs')).join());

    // A tab another one took the game from sends nothing more.
    rmSync(join(lib, 'programs'), { recursive: true });
    writeFileSync(join(lib, 'programs'), 'in the way');
    await d.saveProgram('Waiting');
    await sleep(500);
    await evaluate(`window.dispatchEvent(new StorageEvent('storage', { key: 'hh.save' }))`);
    rmSync(join(lib, 'programs'));
    await sleep(6000);
    check('a tab that lost the game writes nothing it had waiting', !existsSync(join(lib, 'programs')));
  });

  // 2. An automated page with no override: out/library/, never the synced folder.
  await served({}, '/', async (url) => {
    const d = driver(b, { url });
    const local = join(root, 'out', 'library', 'programs', 'Stuck.txt');
    rmSync(local, { force: true });
    await d.load();
    await sleep(700);
    check('2. an automated page writes to out/library/', existsSync(local));
  });
  check('2. the synced folder is untouched by all of it', same(synced(), before), JSON.stringify(before));

  // 4. The deploy build, from the page that holds saved programs (its storage is the origin's).
  await served({ HH_DEPLOY: '1' }, '/helium-hustle/', async (url) => {
    const d = driver(b, { url });
    await d.load();
    await d.clearModals();
    await d.openText();
    await d.writeProgram(0, 'idle');
    await d.saveProgram('Public');
    await sleep(700);
    const asked = await evaluate('window.__asked');
    check('4. the deploy build has no button and asks nothing', (await slot('Public')) >= 0 && !(await d.exists('[data-testid^="open-folder"]')) && !asked.some((u) => u.includes('__libraries')), asked.join());
  });
  check('no page errors', b.errors.filter((e) => !e.includes('__libraries')).length === 0, b.errors.join(' | ').slice(0, 400));
} finally {
  b.close();
}
process.exitCode = failed ? 1 : 0;
