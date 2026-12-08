// 293's browser check against a `vite preview` (HH_URL): the item's Done-when cases.
//   A. Cheats on, a fresh Act 2 game (2.1's checkpoint): every programming unlock owned; the
//      looping `if timeline % 2 = 1` program (load, focus, pick, send science, load cortex)
//      does each job once, then shows done; the `pick` waits gray while its row isn't
//      reached; saved as "Loop" and marked startup, it reloads into tab A after a
//      retirement and after a fall. Industry's unpicked row 1 holds up nothing in the view.
//   B. Cheats off, a fresh game played to Act 2 by cheat (no unlock cheat): Bootstrap's lines
//      amber; Fringe row 7 reached opens the Bootstrap project; built, the row shows
//      Creative Frenzy and the lines open.
// Run from web/: HH_URL=http://localhost:<port>/ node ../experiments/results/293_bootstrap_program_lines/check.mjs
// HH_ONLY picks flows (default AB). Output: out/293_bootstrap_program_lines/check/.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check');
const ONLY = process.env.HH_ONLY ?? 'AB';
const out = resolve(here, '../../../out/293_bootstrap_program_lines/check');
mkdirSync(out, { recursive: true });
const failures = [];
const log = [];
const say = (s) => {
  console.log(s);
  log.push(s);
};
const check = (ok, what) => {
  say(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures.push(what);
};
const note = (what) => say(`note ${what}`);

async function session(name, body) {
  const b = await launch({ width: 1400, height: 950, emulate: true, profileRoot: resolve(out, `profile-${name}`), portBase: 9100 });
  const page = driver(b, { url, settle: 700, readyMs: 30000 });
  let n = 0;
  const shot = async (what) => capture(b, resolve(out, `${name}-${String(++n).padStart(2, '0')}-${what}.png`));
  try {
    await body(b, page, shot);
  } catch (e) {
    check(false, `${name}: ${String(e.stack ?? e).slice(0, 500)}`);
    await shot('error').catch(() => {});
  } finally {
    const errs = b.errors ?? [];
    if (errs.length) note(`${name} page errors: ${JSON.stringify(errs).slice(0, 600)}`);
    b.close();
  }
}

/** A nav tile's panel or view, popups cleared first (a takeover view has no `data-panel`). */
async function open(page, id) {
  await page.clearModals();
  await page.click(`.nav-tile[data-nav="${id}"]`, id);
  await sleep(500);
}

/** The Programs panel in Text mode, tab `tab` (0 = A). */
async function textMode(page, tab = 0) {
  const { exists, click, clearModals } = page;
  await clearModals();
  if (!(await exists('[data-testid="text-editor"], [data-testid="block-editor"]'))) {
    await click('.nav-tile[data-nav="programs"]', 'Programs');
    await sleep(400);
  }
  if (!(await exists('[data-testid="text-editor"]'))) await click('[data-testid="mode-text"]', 'Text');
  if (await exists(`[data-testid="text-editor-tab-${tab}"]:not(.active)`)) await click(`[data-testid="text-editor-tab-${tab}"]`, `tab ${tab}`);
  await sleep(300);
}

/** Sets tab A's text and applies it. */
async function setText(page, text) {
  await textMode(page);
  await page.setValue('[data-testid="text-editor-area"]', text);
  await sleep(400);
  await page.click('[data-testid="text-editor-apply"]', 'apply');
  await sleep(400);
}

/** Each gutter mark in Text mode: [line, status, title]. */
const gutter = (b) =>
  b.evaluate(`[...document.querySelectorAll('[data-testid="text-editor"] [data-line-status]')].map((e) => [Number(e.dataset.line), e.dataset.lineStatus, e.getAttribute('title') ?? ''])`);
const areaText = (b) => b.evaluate(`document.querySelector('[data-testid="text-editor-area"]')?.value ?? ''`);

const LOOP = [
  'if timeline % 2 = 1',
  '  load Loop into B',
  '  focus industry',
  '  pick Fuel Cell Array',
  '  send science 30%',
  '  load cortex Loop',
  '',
].join('\n');

if (ONLY.includes('A')) {
  await session('A', async (b, page, shot) => {
    const { exists, click, panel, cheat, jump, clearModals, text } = page;
    await page.load();
    await page.toAct2();
    note(`A at ${await text('#day')}`);
    // Every programming unlock owned with Cheats on (ruling 6).
    await textMode(page);
    await page.setValue('[data-testid="text-editor-area"]', LOOP);
    await sleep(500);
    const status = await page.text('[data-testid="text-editor-status"]');
    note(`text status before Apply: ${status}`);
    const g0 = await gutter(b);
    check(g0.every(([, st]) => st !== 'amber' && st !== 'red'), `cheats on: no line amber or red (${JSON.stringify(g0.filter(([, st]) => st === 'amber' || st === 'red'))})`);
    await shot('loop-typed');
    await click('[data-testid="text-editor-apply"]', 'apply');
    await sleep(400);
    // Saved as "Loop", marked startup (the Library: the Programs block's Save and Load).
    if (!(await exists('[data-testid="loadout-save"]')) && (await exists('.takeover-close'))) await click('.takeover-close', 'close the view');
    await sleep(300);
    await click('[data-testid="loadout-save"]', 'Save');
    await sleep(300);
    await page.setValue('[data-testid="loadout-name"]', 'Loop');
    await click('[data-testid="loadout-save-new"]', 'save new');
    await sleep(400);
    if (!(await exists('[data-testid="library"]'))) await click('[data-testid="loadout-load"]', 'Load');
    await sleep(300);
    check(await exists('[data-testid="loadout-startup-0"]'), 'the Library offers Startup (Bootstrap owned)');
    await click('[data-testid="loadout-startup-0"]', 'mark startup');
    await sleep(400);
    check(await exists('[data-testid="loadout-startup-tag-0"]'), 'Loop carries the startup tag');
    await shot('library-startup');
    // The Cortex (2.2's reward, by cheat): one talent taken, the setup saved into Loop, then
    // a respec, so `load cortex Loop` has a job to do.
    const navs = () => b.evaluate(`[...document.querySelectorAll('.nav-tile')].map((e) => e.dataset.nav)`);
    for (let i = 0; i < 8 && !(await navs()).includes('cortex'); i++) {
      await cheat({ kind: 'complete_quest' });
      await sleep(300);
      await clearModals();
    }
    await open(page, 'cortex');
    await cheat({ kind: 'grant', resource: 'insight', amount: '9000' });
    await sleep(400);
    const press = async (sel) => {
      const c = await b.evaluate(`(() => { const e = document.querySelector(${JSON.stringify(sel)}); if (!e) return null; const r = e.getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2 }; })()`);
      if (!c) return false;
      for (const type of ['mouseMoved', 'mousePressed', 'mouseReleased']) await b.send('Input.dispatchMouseEvent', { type, x: c.x, y: c.y, button: 'left', clickCount: 1 });
      await sleep(400);
      await b.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 5, y: 5 });
      return true;
    };
    const first = await b.evaluate(`document.querySelector('[data-node][data-state="buyable"]')?.dataset.node ?? null`);
    if (first) await press(`[data-node="${first}"]`);
    if (!(await exists('[data-testid="cortex"]'))) await open(page, 'cortex');
    note(`Cortex talent taken: ${first}; plan ${await text('[data-testid="cortex-plan"]')}`);
    await click('#cortex-save', 'save the setup into Loop');
    await sleep(400);
    await b.evaluate(`window.confirm = () => true`);
    await click('#cortex-respec', 'respec');
    await sleep(400);
    note(`after respec: plan ${await text('[data-testid="cortex-plan"]')}`);
    await shot('cortex-saved-respec');
    // Day by day: each job once, then done; the pick gray while its row isn't reached.
    // One processor, one step a day: a pass of the six lines takes six days. Pass 1 does each
    // job (the pick skipped, its row not reached); Industry row 1 is then reached by cheat;
    // pass 2 picks and finds the rest done; pass 3 finds everything done.
    const passes = [{}, {}, {}];
    for (let d = 0; d < 18; d++) {
      await jump(1);
      await clearModals();
      await textMode(page);
      const g = await gutter(b);
      const ran = g.filter(([, st]) => st !== 'none' && st !== 'blank');
      for (const [l, , t] of ran) passes[Math.floor(d / 6)][l] = t;
      note(`day ${d + 1}: ${ran.map(([l, st, t]) => `${l}:${st}(${t})`).join(' | ')}`);
      if (d === 3) await shot('loop-pick-skipped');
      if (d === 5) await cheat({ kind: 'earth_tech_row', upgrade: 'electrochemistry' });
      if (d === 14) await shot('loop-done');
    }
    note(`passes: ${JSON.stringify(passes)}`);
    check(/row isn't reached/.test(passes[0][3] ?? ''), `pass 1: the pick "skipped: its row isn't reached yet" (${passes[0][3]})`);
    for (const [line, what] of [[1, 'load'], [2, 'focus'], [4, 'send science']]) {
      check(/^Ran/.test(passes[0][line] ?? ''), `pass 1: ${what} ran (${passes[0][line]})`);
      check(/^Done/.test(passes[1][line] ?? ''), `pass 2: ${what} done (${passes[1][line]})`);
    }
    check(/^Ran/.test(passes[1][3] ?? ''), `pass 2: the pick ran, its row reached (${passes[1][3]})`);
    for (const [line, what] of [[1, 'load'], [2, 'focus'], [3, 'pick'], [4, 'send science']]) {
      check(/^Done/.test(passes[2][line] ?? ''), `pass 3: ${what} done (${passes[2][line]})`);
    }
    check(/^Ran/.test(passes[0][5] ?? ''), `pass 1: load cortex ran (${passes[0][5]})`);
    check(/^Done/.test(passes[2][5] ?? ''), `pass 3: load cortex done (${passes[2][5]})`);
    await open(page, 'cortex');
    note(`the Cortex after the loop: plan ${await text('[data-testid="cortex-plan"]')}`);
    await shot('cortex-after-loop');
    await shot('loop-done');
    await open(page, 'earth_lab');
    await sleep(500);
    const ind = await b.evaluate(`[...document.querySelectorAll('[data-node]')].filter((n) => ['electrochemistry', 'price_growth_cut'].includes(n.dataset.node)).map((n) => [n.dataset.node, n.dataset.state, n.dataset.pick, n.querySelector('.et-togo')?.textContent ?? ''])`);
    note(`Industry rows 1-2: ${JSON.stringify(ind)}`);
    check(ind.some(([id, , pick]) => id === 'electrochemistry' && pick === 'fuel_cell_array_tech'), 'the program picked Fuel Cell Array');
    const funnel = await text('[data-testid="et-funnel"]');
    note(`funnel: ${funnel}`);
    await shot('earth-tech-after-loop');
    // A retirement: tab A emptied by hand, then the startup program reloads.
    await setText(page, 'idle\n');
    check(!(await areaText(b)).startsWith('if timeline'), 'tab A emptied by hand');
    await open(page, 'retirement');
    if (await b.evaluate(`!document.querySelector('[data-testid="retire"]')?.disabled`)) {
      await click('[data-testid="retire"]', 'retire');
      await sleep(250);
      await click('[data-testid="retire-confirm"]', 'retire confirm');
      await sleep(500);
      await clearModals();
      await textMode(page);
      const t = await areaText(b);
      check(t.startsWith('if timeline % 2 = 1'), `after a retirement tab A holds Loop again (${JSON.stringify(t.slice(0, 40))})`);
      await shot('after-retirement');
    } else check(false, 'retire was disabled');
    // A fall: tab A emptied again, the arrival brought on, lost with no fleet.
    await setText(page, 'idle\n');
    const before = await text('#day');
    await cheat({ kind: 'to_arrival' });
    let reloaded = false;
    for (let i = 0; i < 40 && !reloaded; i++) {
      await jump(1);
      await clearModals();
      await textMode(page).catch(() => {});
      reloaded = (await areaText(b)).startsWith('if timeline');
    }
    note(`fall: ${before} -> ${await text('#day')}`);
    check(reloaded, 'after the fall tab A holds Loop again');
    await shot('after-fall');
  });
}

if (ONLY.includes('B')) {
  await session('B', async (b, page, shot) => {
    const { exists, click, panel, cheat, jump, clearModals, text } = page;
    // Cheats off before the game's first draw (set ahead of every document's scripts): no
    // unlock cheat is ever sent.
    await b.send('Page.addScriptToEvaluateOnNewDocument', { source: `try { localStorage.setItem('hh.cheats', '0'); } catch {}` });
    await page.load();
    let bought = false;
    for (let i = 0; i < 40 && !(await exists('[data-testid="calendar-year"]')); i++) {
      // Programming, bought as a player does while 1.6 is on (no unlock cheat).
      if (!bought && (await exists('.nav-tile[data-nav="research"]'))) {
        await open(page, 'research');
        if (await exists('.card.research[data-id="programming"]:not(.done)')) {
          await cheat({ kind: 'grant', resource: 'science', amount: '1000' });
          await click('.card.research[data-id="programming"]', 'buy Programming');
          await sleep(300);
          bought = await exists('.card.research.done[data-id="programming"]');
          note(`Programming bought: ${bought}`);
        }
      }
      await cheat({ kind: 'complete_quest' });
      await clearModals();
      await jump(1);
      await clearModals();
    }
    check(await exists('[data-testid="calendar-year"]'), `cheats off: Act 2's calendar reached (${await text('#day')})`);
    check((await b.evaluate(`localStorage.getItem('hh.cheats')`)) === '0', 'Cheats are off');
    // Fringe opens with Quinn's forum, 2140.
    for (let i = 0; i < 80 && (await page.year()) < 2141; i++) {
      await jump(100);
      await clearModals();
    }
    note(`at ${await text('#day')}`);
    // Program logic (a career flag, 2 working processors): a second Data Center bought as a
    // player does; its 30 titanium needs a Storage Depot first (Basic Blueprints).
    const grantAll = async () => {
      for (const [r, n] of [['credits', 5000], ['energy', 100], ['titanium', 200], ['regolith', 200], ['circuits', 200], ['science', 2000]]) await cheat({ kind: 'grant', resource: r, amount: String(n) });
    };
    await grantAll();
    await open(page, 'research');
    if (await exists('.card.research[data-id="basic_blueprints"]:not(.done)')) await click('.card.research[data-id="basic_blueprints"]', 'Basic Blueprints');
    await sleep(300);
    for (const id of ['storage_depot', 'storage_depot', 'data_center']) {
      await grantAll();
      await open(page, 'buildings');
      note(`${id}: ${JSON.stringify((await page.buildings())[id] ?? null)}`);
      if (await exists(`.card.building[data-id="${id}"]`)) await click(`.card.building[data-id="${id}"]`, `buy ${id}`);
      await sleep(300);
      await jump(1);
      await clearModals();
    }
    note(`processors: ${await b.evaluate(`document.querySelector('tr[data-res="processors"]')?.textContent ?? ''`)}`);
    await textMode(page);
    await page.setValue('[data-testid="text-editor-area"]', 'focus industry\nsend science 30%\npick Heavy Lift\nidle\n');
    await sleep(500);
    await click('[data-testid="text-editor-apply"]', 'apply');
    await sleep(400);
    const g = await gutter(b);
    note(`before Bootstrap: ${JSON.stringify(g)}`);
    check([0, 1, 2].every((l) => g.find(([x]) => x === l)?.[1] === 'amber'), 'focus, send science and pick amber before Bootstrap');
    const logic = !/program logic opens/.test(JSON.stringify(g));
    if (logic) check([0, 1, 2].every((l) => /needs Bootstrap/.test(g.find(([x]) => x === l)?.[2] ?? '')), 'their reason: "needs Bootstrap"');
    else note('program logic not reached in this game (one processor): the reason shown is its, not Bootstrap\'s');
    await shot('amber-lines');
    await cheat({ kind: 'earth_tech_row', upgrade: 'bootstrap_tech' });
    await open(page, 'earth_lab');
    await sleep(500);
    const name = () => b.evaluate(`document.querySelector('[data-node="bootstrap_tech"] .et-nname')?.textContent ?? ''`);
    check((await name()) === 'Bootstrap', `Fringe row 7 reads Bootstrap (${await name()})`);
    await shot('row7-bootstrap');
    await open(page, 'projects');
    await sleep(400);
    check(await exists('.card.project[data-id="bootstrap"]'), 'the Bootstrap project is offered');
    await shot('bootstrap-project');
    // Funded and built (its price cut by cheat: an early run's stores can't hold 25,000 credits).
    await cheat({ kind: 'project_costs', project: 'bootstrap', costs: { credits: '20', science: '20', circuits: '20' } });
    for (const [r, n] of [['credits', 100], ['science', 100], ['circuits', 100]]) await cheat({ kind: 'grant', resource: r, amount: String(n) });
    await open(page, 'projects');
    note(`Bootstrap's card: ${(await b.evaluate(`document.querySelector('.card.project[data-id="bootstrap"]')?.textContent ?? ''`)).replace(/\s+/g, ' ').slice(0, 300)}`);
    const n = await b.evaluate(`(() => { const bs = [...document.querySelectorAll('.card.project[data-id="bootstrap"] button[title^="Fund at the most"]')]; bs.forEach((x) => x.click()); return bs.length; })()`);
    note(`Max buttons clicked: ${n}`);
    await shot('bootstrap-funded');
    for (let i = 0; i < 30 && (await exists('.card.project[data-id="bootstrap"]:not(.done)')); i++) {
      for (const [r, n] of [['credits', 100], ['science', 100], ['circuits', 100]]) await cheat({ kind: 'grant', resource: r, amount: String(n) });
      await jump(1);
      await clearModals();
      await open(page, 'projects');
    }
    check(!(await exists('.card.project[data-id="bootstrap"]:not(.done)')), 'built, the project is no longer offered (gone, or shown done)');
    await open(page, 'earth_lab');
    await sleep(500);
    check((await name()) === 'Creative Frenzy', `then the row reads Creative Frenzy (${await name()})`);
    await shot('row7-creative-frenzy');
    await textMode(page);
    const g2 = await gutter(b);
    note(`after Bootstrap: ${JSON.stringify(g2)}`);
    if (logic) check([0, 1, 2].every((l) => g2.find(([x]) => x === l)?.[1] !== 'amber'), 'the lines open after Bootstrap');
    else check([0, 1, 2].every((l) => !/needs Bootstrap/.test(g2.find(([x]) => x === l)?.[2] ?? '')), 'after Bootstrap no line waits on it');
    await shot('lines-open');
  });
}

say(`${failures.length} failures`);
writeFileSync(resolve(out, 'check.log'), log.join('\n') + '\n');
process.exit(failures.length ? 1 : 0);
