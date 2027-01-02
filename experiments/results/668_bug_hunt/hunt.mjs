// 668's hunt over 657-667, against a `vite preview` (HH_URL), a step a browser:
//   A   CIPHER (666): the processors he holds wherever the page counts them, as processors are added, switched off
//       and reassigned; a reload, a retirement and a ransom's end; every panel audited at two widths
//   B   Chorus Tech (664, 665) from "Act 3 start": every pick by its button, a retirement, the next timeline;
//       nothing naming cores or the Chorus on any panel before the first win
//   C   the Reserve panel (663): numbers typed and dragged, odd ones, the switch, keys, a narrow window
//   D   ship popups (667): two classes on one day, one on a run's last day, a reload under one, at 200x
//   E   the red startup notice (667) and every way it ends
//   F   Warn Earth and the alert bar (658): the bar near full on Space and its card
//   G   CIPHER to his end: his card over a base he takes nothing from, Autopay against a Credits reserve, his three
//       projects and their popups before Chorus Tech opens, a fall while he holds some
//   H   short numbers typed in every box of Blocks; the startup notice as another game loads
// Run from web/: HH_URL=http://localhost:<port>/ node ../experiments/results/668_bug_hunt/hunt.mjs <step>
// HH_THEME=dark plays it in the dark theme. Output: out/668_bug_hunt/hunt/.
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, q, sleep } from '../../../web/scripts/cdp.mjs';
import { AUDIT } from '../../../web/scripts/audit.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const out = resolve(here, '../../../out/668_bug_hunt/hunt');
mkdirSync(out, { recursive: true });
const STEP = process.argv[2] ?? '';
let failures = 0;
const say = (s) => console.log(`${STEP}: ${s}`);
const check = (ok, what, got = '') => {
  say(`${ok ? 'ok  ' : 'FAIL'} ${what}${got === '' || ok ? '' : ` (${typeof got === 'string' ? got : JSON.stringify(got)})`}`);
  if (!ok) failures++;
};
const T = (id) => `[data-testid="${id}"]`;
const PORTS = { A: 9300, B: 9500, C: 9700, D: 9900, E: 10100, F: 10300, G: 10500, H: 10700 };
if (!(STEP in PORTS)) throw new Error(`a step: ${Object.keys(PORTS).join(' ')}`);
const b = await launch({ width: 1400, height: 950, emulate: true, profileRoot: resolve(out, `profile-${STEP}`), portBase: PORTS[STEP] });
const d = driver(b, { url: pageUrl('hunt'), settle: 500, readyMs: 30000 });
const { evaluate, send } = b;
if (process.env.HH_THEME) await send('Page.addScriptToEvaluateOnNewDocument', { source: `localStorage.setItem('hh.theme', ${q(process.env.HH_THEME)})` });
const act = (action) => evaluate(`window.hhDebug.act(${JSON.stringify(action)})`);
const cheat = (c) => act({ type: 'cheat', cheat: c });
const grant = (resource, amount) => cheat({ kind: 'grant', resource, amount: String(amount) });
const view = (x = 'v') => evaluate(`(() => { const v = window.hhDebug.view(); return ${x}; })()`);
const shot = (name) => capture(b, resolve(out, `${STEP}-${name}.png`));
const size = (w, h) => send('Emulation.setDeviceMetricsOverride', { width: w, height: h, deviceScaleFactor: 1, mobile: false });
const text = (sel) => evaluate(`document.querySelector(${q(sel)})?.innerText.replace(/\\s+/g, ' ').trim() ?? null`);
const audit = async (where) => {
  const found = (await evaluate(AUDIT)).filter((x) => x.kind !== 'assets');
  check(found.length === 0, `${where}: no audit finding`, found.slice(0, 6));
};
const open = async (id) => {
  await d.panel(id);
  await sleep(250);
};
const from = async (id) => {
  await d.load();
  await d.namedCheckpoint(id);
  await d.clearModals();
  await d.speed(0);
};
const project = (id, what) => view(`v.projects.find((p) => p.id === ${JSON.stringify(id)})${what}`);
const MODAL = T('story-modal');
const NOTICE = T('startup-notice');

/** Each `ids` project paid but for a last bit, all its rates at the most, so the next day completes them all. */
const nearlyDone = async (ids) => {
  for (const id of ids) {
    const costs = Object.fromEntries(Object.keys(await project(id, '.costs')).map((r) => [r, '1.000000']));
    await cheat({ kind: 'project_costs', project: id, costs });
    for (const r of Object.keys(costs)) {
      await grant(r, 5);
      await act({ type: 'set_project_rate', project: id, resource: r, rate: '1.000000' });
    }
  }
};

// ---- A
/** Every place the page counts processors, beside the view's own. */
const counts = async (where) => {
  const v = await view(`({ free: v.processors_free, hacked: v.processors_hacked, on: v.programs.map((p) => p.processors), took: v.programs.map((p) => p.hacked), cipher: v.cipher?.hacked, all: v.cipher?.processors })`);
  const sum = (a) => a.reduce((x, y) => x + y, 0);
  check(sum(v.on) + v.free + v.hacked === v.all, `${where}: on programs + free + held = all`, v);
  const dom = await evaluate(`(() => {
    const n = (s) => { const e = document.querySelector(s); return e ? Number(e.dataset.hacked) : 0; };
    return { tabs: ${JSON.stringify(v.took)}.map((_, i) => n('[data-testid="hacked-' + i + '"]')), ctl: [...document.querySelectorAll('[data-testid$="-hacked"]')].map((e) => e.innerText.replace(/\\s+/g, ' ').trim() + '|' + e.dataset.hacked) };
  })()`);
  check(JSON.stringify(dom.tabs) === JSON.stringify(v.took), `${where}: each tab's held count`, { dom, v });
  check(dom.ctl.every((x) => Number(x.split('|')[1]) === v.hacked), `${where}: the other counts say ${v.hacked}`, dom);
  return v;
};
const A = async () => {
  await from('mid_act2');
  await d.own({ data_center: 9, solar_panel: 90 });
  await d.editSave(`(g) => { g.saga.timeline.credits_earned = '5000000.000000'; }`);
  for (const [program, processors] of [[0, 3], [1, 3], [2, 2]]) await act({ type: 'set_processors', program, processors });
  await d.heldJump(1);
  await sleep(400);
  say(`met: ${await text(MODAL)}`);
  await d.clearModals();
  await counts('met');
  await grant('credits', 500000);
  await grant('titanium', 5000);
  await act({ type: 'buy', building: 'data_center' });
  await counts('a Data Center bought');
  await act({ type: 'set_active', building: 'data_center', active: 5 });
  await counts('some switched off');
  await act({ type: 'set_active', building: 'data_center', active: await view(`v.buildings.find((x) => x.id === 'data_center').owned`) });
  await counts('on again');
  await open('programs');
  await d.click(T('hacked-1')).catch(() => {});
  await counts('the Programs view');
  for (const id of ['programs', 'adversaries', 'retirement', 'projects', 'buildings', 'stats']) {
    await open(id).catch((e) => check(false, `${id} opens`, String(e)));
    for (const [w, h] of [[1280, 720], [1920, 1080]]) {
      await size(w, h);
      await sleep(250);
      await audit(`${id} at ${w}`);
      await shot(`${id}-${w}`);
    }
    await size(1400, 950);
    if (id === 'programs') await d.closeTakeover('programs');
  }
  const before = await counts('before a reload');
  await sleep(1500);
  await d.load();
  await d.speed(0);
  check(JSON.stringify(await counts('after a reload')) === JSON.stringify(before), 'a reload keeps them');
  await open('retirement');
  say(`the next base: ${await text('[data-start="resource:processors"]')} / ${await text(T('next-hacked'))}`);
  const next = await text(T('next-hacked'));
  await act({ type: 'retire' });
  await sleep(400);
  await shot('summary');
  await d.clearModals();
  await d.speed(0);
  const after = await counts('the next run');
  // He leaves 2 (`cipher_leaves`), so a small base loses none, and the page says nothing of him.
  check(after.hacked === 0 ? next === null && after.all <= 2 : (next ?? '').includes(String(after.hacked)), `the Retirement page said ${next}, he holds ${after.hacked} of ${after.all}`);
  // A ransom that ends inside a retirement gap.
  await grant('credits', 500000);
  await open('adversaries');
  await d.click(T('cipher-pay'));
  await sleep(200);
  check((await counts('paid')).hacked === 0, 'paid: none held');
  await shot('paid');
  for (let i = 0; i < 60 && (await view('v.cipher.ransom_left')) > 20; i++) await d.heldJump(Math.min(20, (await view('v.cipher.ransom_left')) - 20));
  await d.clearModals();
  await act({ type: 'retire' });
  await sleep(300);
  await d.clearModals();
  await d.speed(0);
  check((await view('v.cipher.ransom_left')) === 0, 'the gap outlasts it');
  await counts('after the gap');
  // With more to hold, he is back at once.
  await d.own({ data_center: 9, solar_panel: 90 });
  await d.heldJump(1);
  check((await counts('after the gap, nine Data Centers')).hacked > 0, 'his hold is back');
  // The processor buttons stay side by side at 1280 (668).
  await act({ type: 'set_processors', program: 0, processors: 3 });
  await size(1280, 720);
  await open('buildings');
  const tops = await evaluate(`[...document.querySelectorAll('.prog-count-step')].map((e) => [...e.querySelectorAll('button')].map((x) => Math.round(x.getBoundingClientRect().top)))`);
  check(tops.length > 0 && tops.every(([x, y]) => x === y), 'the − and + share a line at 1280', tops);
  await shot('steps-1280');
};

// ---- B
const NAMES = /\bcores?\b|chorus/i;
/** Every panel's words and hovers, but the Buildings panel's Core group. */
const named = async (where) => {
  const tiles = await evaluate(`[...document.querySelectorAll('.nav-tile')].map((e) => e.dataset.nav)`);
  for (const id of tiles) {
    await open(id).catch((e) => say(`${id}: ${e}`));
    const hit = await evaluate(`(() => {
      const all = [document.body.innerText, ...[...document.querySelectorAll('[data-tip], [title], [aria-label]')].map((e) => [e.dataset.tip, e.title, e.getAttribute('aria-label')].join(' '))];
      return all.flatMap((t) => t.split('\\n')).filter((t) => ${NAMES}.test(t) && !/^[▼►▶▾▸\\s]*core\\s*(\\d.*)?$/i.test(t.trim())).slice(0, 4);
    })()`);
    check(hit.length === 0, `${where}, ${id}: names neither`, hit);
    await d.closeTakeover(id).catch(() => {});
  }
};
const B = async () => {
  await from('mid_act2');
  await named('before the first win');
  await from('act3_start');
  await open('chorus');
  await shot('start');
  await audit('chorus at the start');
  await d.editSave(`(g) => { g.career.projects ??= {}; }`);
  const picks = await view('v.chorus.picks.map((p) => p.id)');
  say(`picks ${picks}; sources ${JSON.stringify(await view('v.chorus.sources.map((x) => [x.id, x.kind, x.done, x.waits])'))}`);
  // Cores enough for every pick: the param the page's game plays by.
  await d.editSave(`(g) => { const c = typeof g.config === 'string' ? JSON.parse(g.config) : g.config; c.modules.chorus.params.start_cores = 20; if (typeof g.config === 'string') g.config = JSON.stringify(c); }`);
  check((await view('v.chorus.free')) >= 7, 'cores for every pick', await view('v.chorus.free'));
  await open('chorus');
  for (const p of picks) {
    const card = `.ch-card[data-pick="${p}"]`;
    const says = await text(card);
    await d.click(`${card} ${T('chorus-take')}`);
    await sleep(120);
    const tracks = await evaluate(`[...document.querySelectorAll('${card} label[data-track] input')].length`);
    if (tracks) await d.click(`${card} label[data-track] input`);
    await sleep(120);
    await shot(`ask-${p}`);
    await d.click(T('chorus-take-confirm'));
    await sleep(250);
    check((await view(`v.chorus.picks.find((x) => x.id === '${p}').state`)) === 'taken', `${p} is taken`);
    say(`${p}: ${says} => ${await text(card)}`);
  }
  await audit('every pick taken');
  await shot('all');
  await d.closeTakeover('chorus');
  for (const id of ['earth_lab', 'cortex', 'adversaries', 'retirement', 'buildings', 'research', 'projects', 'stats']) {
    await open(id).catch((e) => check(false, `${id} opens`, String(e)));
    await audit(`${id} with every pick`);
    await shot(`with-${id}`);
    await d.closeTakeover(id).catch(() => {});
  }
  const spent = await view('v.chorus.spent');
  await act({ type: 'retire' });
  await sleep(300);
  await d.clearModals();
  await d.speed(0);
  check((await view('v.chorus.spent')) === spent, 'a retirement keeps every pick');
  const n = await view('v.saga.timeline.number');
  await d.toArrival({ warships: 0 });
  await d.clearModals({ max: 200 });
  for (let i = 0; i < 20 && (await view('v.saga.timeline.number')) === n; i++) {
    await d.heldJump(1);
    await d.clearModals({ max: 200 });
  }
  await d.speed(0);
  check((await view('v.saga.timeline.number')) === n + 1 && (await view('v.chorus.spent')) === 0, 'the next timeline has none');
  await open('chorus');
  await shot('next-timeline');
  await audit('the next timeline');
  await d.closeTakeover('chorus');
  await open('cortex');
  await audit('the Cortex after Clear Mind is gone');
  await shot('next-cortex');
};

// ---- C
const C = async () => {
  await from('mid_act2');
  await size(1280, 720);
  await open('projects');
  if (!(await d.exists('.reserves-rows'))) await d.click(T('reserves-open'));
  await sleep(200);
  await audit('the Reserve panel at 1280');
  const set = (id) => view(`v.reserves.rows.find((x) => x.id === '${id}').set`);
  const type = async (id, words, key = 'Enter') => {
    const at = await evaluate(`(() => { const e = document.querySelector('[data-reserve="${id}"] .reserve-number'); e.scrollIntoView({ block: 'center' }); const r = e.getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; })()`);
    await d.clickAt(...at);
    await sleep(60);
    await send('Input.insertText', { text: words });
    await d.press(key);
    await sleep(200);
    return { set: await set(id), shown: await evaluate(`document.querySelector('[data-reserve="${id}"] .reserve-number').value`), notice: await text('#notice') };
  };
  const ids = await view('v.reserves.rows.map((x) => x.id)');
  say(`rows ${ids}`);
  for (const [id, words] of [['credits', '1.5k'], ['credits', '2M'], ['credits', '1,234'], ['credits', '20%'], ['credits', '-5'], ['credits', '1.5'], ['credits', '0.5k'], ['credits', '3 k'], ['credits', '1e3'], ['credits', '999B'],
    ['titanium', '150%'], ['titanium', '12.5%'], ['titanium', '100%'], ['titanium', '5k'], ['titanium', ''], ['titanium', '0%'], ['titanium', '33%']])
    say(`${id} "${words}" -> ${JSON.stringify(await type(id, words))}`);
  check(JSON.stringify((await type('credits', '1,234')).set) === '{"n":1234}', 'a number typed as the box shows it is read (668)', await set('credits'));
  say(`Escape:${JSON.stringify(await type('titanium', '77%', 'Escape'))}`);
  // The slider by keys, past both ends.
  await evaluate(`document.querySelector('[data-reserve="titanium"] input[type="range"]').focus()`);
  const seen = [];
  for (let i = 0; i < 24; i++) {
    await d.press('ArrowRight');
    seen.push(JSON.stringify(await set('titanium')));
  }
  say(`right x24: ${[...new Set(seen)].join(' ')}`);
  for (let i = 0; i < 30; i++) await d.press('ArrowLeft');
  check(/^\{"(n|percent)":0\}$/.test(JSON.stringify(await set('titanium'))), 'left to none', await set('titanium'));
  // A drag.
  const r = await evaluate(`(() => { const x = document.querySelector('[data-reserve="titanium"] input[type="range"]').getBoundingClientRect(); return [x.x, x.y + x.height / 2, x.width]; })()`);
  const mouse = (t, x, y) => send('Input.dispatchMouseEvent', { type: t, x, y, button: 'left', buttons: 1, clickCount: 1 });
  await mouse('mousePressed', r[0] + 6, r[1]);
  for (let i = 1; i <= 10; i++) await mouse('mouseMoved', r[0] + (r[2] * i) / 20, r[1]);
  await mouse('mouseReleased', r[0] + r[2] / 2, r[1]);
  await sleep(200);
  say(`dragged halfway: ${JSON.stringify(await set('titanium'))}, shown ${await evaluate(`document.querySelector('[data-reserve="titanium"] .reserve-number').value`)}`);
  for (const id of ids) await act({ type: 'set_reserve', resource: id, reserve: { n: 1234567 } });
  await sleep(200);
  await audit('every reserve set to 1,234,567, open');
  await shot('all-open');
  await d.click(T('reserves-open'));
  await sleep(200);
  await audit('every reserve set to 1,234,567, closed');
  await shot('all-closed');
  // With everything held back: what Projects, Launch Pads and the hovers say.
  for (const id of await view('v.projects.filter((p) => !p.locked && !p.completed).slice(0, 3).map((p) => p.id)'))
    for (const [res, max] of Object.entries(await project(id, '.max_rates'))) await act({ type: 'set_project_rate', project: id, resource: res, rate: max });
  await d.heldJump(1);
  await d.clearModals();
  await shot('held');
  await audit('projects held back');
  say(`held: ${JSON.stringify(await evaluate(`[...document.querySelectorAll('.card.project')].map((e) => e.innerText.match(/Stalled[^\\n]*/)?.[0]).filter(Boolean)`))}`);
  await open('launch_pads').catch(async () => open('pads'));
  await shot('pads');
  await audit('pads held back');
  // Numbers typed elsewhere: a variable and a condition in Blocks.
  await d.writeProgram(0, 'if credits > 1.5M:\n  reserve credits 50k\nfund orbital drydock 2k\nreserve titanium 20%\nidle');
  await sleep(300);
  say(`text: ${JSON.stringify(await evaluate(`document.querySelector(${q(T('text-editor-area'))}).value`))}`);
  await d.click(T('mode-blocks'));
  await sleep(300);
  await audit('reserve lines in Blocks');
  await shot('blocks');
  await d.click(T('mode-text'));
  await sleep(300);
  say(`back: ${JSON.stringify(await evaluate(`document.querySelector(${q(T('text-editor-area'))}).value`))}`);
};

// ---- D
const D = async () => {
  await from('mid_act2');
  for (const u of ['tender_yards', 'hornet_yards', 'cutter_yards', 'dreadnought_yards', 'aegis_program']) await cheat({ kind: 'earth_tech_row', upgrade: u });
  await d.clearModals();
  // Two classes on one day, each its own popup; the strengths chain.
  await nearlyDone(['ship_hornet', 'ship_tender']);
  await d.heldJump(1);
  await sleep(500);
  const seen = [];
  const read = async () => {
    for (let i = 0; i < 6 && (await d.exists(MODAL)); i++) {
      seen.push(await evaluate(`({ ship: document.querySelector('[data-testid="ship-scene"]')?.dataset.ship ?? null, strength: document.querySelector('[data-testid="ship-done-strength"]')?.innerText ?? null, fleet: document.querySelector('[data-testid="ship-done-fleet"]')?.innerText ?? null, title: document.querySelector('[data-testid="story-modal"] h2')?.innerText ?? null })`));
      if (i === 0) {
        // A reload under the first popup.
        await sleep(1500);
        await d.load();
        say(`after a reload under it: ${await text(MODAL)}; speed ${await evaluate('window.hhDebug.screens().speed')}`);
        if (!(await d.exists(MODAL))) break;
      }
      await d.click(T('story-next'));
      await sleep(300);
    }
  };
  await read();
  say(`two on one day: ${JSON.stringify(seen)}`);
  check(seen.length >= 2, 'both popups are read across a reload', seen);
  say(`done: ${JSON.stringify(await view('v.project_done.map((p) => [p.id, p.completion, p.ship?.before, p.ship?.after, p.ship?.ships])'))}, strength ${await view('v.swarm.fleet_strength')}`);
  await d.clearModals();
  // On the run's last day: done, then retired at once.
  await nearlyDone(['ship_cutter']);
  await d.setBoredom(99999).catch(() => {});
  await d.jump(1);
  await sleep(500);
  say(`on the last day: summary ${await d.exists(T('summary'))}, popup ${await text(MODAL)}`);
  await shot('last-day');
  const kinds = [];
  await d.clearModals({ on: async (kind, x) => kinds.push(`${kind} ${x.quest ?? ''}`) });
  say(`read: ${JSON.stringify(kinds)}`);
  check((await project('ship_cutter', '.completions')) === 1, 'the Cutter is built');
  check(kinds.some((k) => /ship_cutter/.test(k)), 'its popup was shown', kinds);
  await d.speed(0);
  // At 200x.
  await nearlyDone(['ship_dreadnought']);
  await d.setBoredom(0);
  await d.speed(200);
  for (let i = 0; i < 30 && !(await d.exists(MODAL)); i++) await sleep(100);
  say(`200x: ${await text(MODAL)}`);
  check(await d.exists(`${MODAL} ${T('ship-scene')}`), 'at 200x its scene opens');
  await shot('200x');
  const day = await view('v.day');
  await sleep(600);
  check((await view('v.day')) === day, 'and the game waits');
  await d.clearModals();
  await d.speed(0);
};

// ---- E
const E = async () => {
  await from('mid_act2');
  const lib = async (name) => view(`v.library.findIndex((l) => l && l.name === ${JSON.stringify(name)})`);
  const miss = async () => {
    await act({ type: 'set_program', program: 0, entries: [{ op: 'run', command: 'idle', count: 1 }] }).catch(() => {});
    await d.writeProgram(0, `idle\n${Math.floor(Math.random() * 90) + 2}x idle`);
    await act({ type: 'retire' });
    await sleep(300);
    await d.clearModals();
    await sleep(300);
    return text(NOTICE);
  };
  await d.writeProgram(0, 'idle');
  await act({ type: 'save_loadout', program: 0, slot: null, name: 'First' });
  await act({ type: 'save_loadout', program: 0, slot: null, name: 'Second' });
  await act({ type: 'set_startup', loadout: await lib('First') });
  say(`missed: ${await miss()}`);
  check((await text(NOTICE)) !== null, 'it is up');
  const state = async (what) => say(`${what}: ${await text(NOTICE)}; missed ${await view('v.startup_missed')}`);
  await act({ type: 'set_startup', loadout: await lib('Second') });
  await sleep(200);
  await state('another program made the startup');
  await miss();
  await act({ type: 'rename_loadout', loadout: await lib('Second'), name: 'Renamed' });
  await sleep(200);
  await state('renamed');
  await act({ type: 'set_startup', loadout: null });
  await sleep(200);
  await state('no startup program');
  await act({ type: 'set_startup', loadout: await lib('First') });
  await miss();
  await act({ type: 'load_loadout', loadout: await lib('First'), program: 0 });
  await sleep(200);
  await state('loaded by hand');
  check((await text(NOTICE)) === null, 'loaded by hand, it goes');
  await miss();
  await d.writeProgram(0, 'idle\nidle\nidle');
  await state('edited further');
  await act({ type: 'delete_loadout', loadout: await lib('First') });
  await sleep(200);
  await state('the startup program deleted');
  check((await text(NOTICE)) === null, 'deleted, it goes');
  await act({ type: 'set_startup', loadout: await lib('Renamed') });
  await miss();
  await d.heldJump(400);
  await d.clearModals();
  await state('400 days on');
  for (const [w, h] of [[1280, 720], [900, 700]]) {
    await size(w, h);
    await sleep(200);
    await shot(`notice-${w}`);
    if (w === 1280) await audit('with the notice');
  }
  await size(1400, 950);
  for (const id of ['programs', 'space', 'cortex', 'chorus', 'earth_lab']) {
    if (!(await d.exists(`.nav-tile[data-nav="${id}"]`))) continue;
    await open(id);
    check(await d.exists(NOTICE), `${id}: the notice shows over it`);
    await d.closeTakeover(id).catch(() => {});
  }
};

// ---- F
const F = async () => {
  await from('mid_act2');
  // A day short of full, so the program's runs fill the bar mid-pass.
  await d.editSave(`(g) => { const s = g.saga.timeline.swarm; const by = 9999 - Number(s.concern); s.concern = '9999.000000'; for (const k of Object.keys(s.concern_from ?? {}).slice(0, 1)) s.concern_from[k] = (Number(s.concern_from[k]) + by).toFixed(6); }`);
  const alert = () => view('[v.swarm.concern, v.swarm.concern_fill, v.swarm.concern_per_day, v.swarm.concern_built.map((p) => [p.name ?? p.label, p.amount ?? p.value])]');
  await open('space');
  await shot('space');
  check(!/100%/.test(await text('.space-ov-alert, [data-testid="space-alert"]')) , 'a day short of full, the bar is under 100% (668)', await text('.space-ov-alert, [data-testid="space-alert"]'));
  say(`alert: ${JSON.stringify(await alert())}`);
  await d.closeTakeover('space');
  await open('commands');
  await shot('commands');
  await audit('commands');
  const id = await view(`v.commands.find((c) => /warn/i.test(c.id + c.name))?.id ?? null`);
  say(`the command: ${id} ${JSON.stringify(await view(`v.commands.find((c) => /warn/i.test(c.id + c.name))`))}`);
  await d.writeProgram(0, '20x warn earth\nidle');
  await act({ type: 'set_processors', program: 0, processors: 3 });
  for (let i = 0; i < 30; i++) {
    await grant('credits', 20000);
    await grant('energy', 500);
    await grant('propellant', 500);
    await d.heldJump(5);
    await d.clearModals();
  }
  await open('space');
  await shot('space-after');
  await audit('space with the bar raised');
  say(`alert after: ${JSON.stringify(await alert())}; outcomes ${JSON.stringify(await view('v.programs[0].outcomes'))}`);
  check(Number(await view('v.swarm.concern')) === 10000, 'the bar stops at full', await view('v.swarm.concern'));
  await d.closeTakeover('space');
  await open('commands');
  say(`its card with the bar full: ${await evaluate(`[...document.querySelectorAll('[data-panel="commands"] .card')].find((e) => /Warn Earth/.test(e.innerText))?.innerText.replace(/\\s+/g, ' ')`)}`);
};

// ---- G
const G = async () => {
  await from('mid_act2');
  await d.editSave(`(g) => { g.saga.timeline.credits_earned = '10000000.000000'; }`);
  await d.heldJump(1);
  await d.clearModals();
  const card = () => text(T('adversary-cipher'));
  await open('adversaries');
  say(`over one processor: ${await card()}`);
  check((await view('v.cipher.hacked')) === 0 && !/He holds 80%/.test(await card()), 'his card claims no more than he takes (668)');
  await d.own({ data_center: 9, solar_panel: 90 });
  await act({ type: 'set_processors', program: 0, processors: 2 });
  await d.heldJump(1);
  await counts('nine Data Centers at 80%');
  // Autopay: what is over the reserve must cover the price.
  await grant('credits', 20000);
  const have = Math.floor(Number(await view(`v.resources.find((x) => x.id === 'credits').amount`)));
  await act({ type: 'set_reserve', resource: 'credits', reserve: { n: have - 5000 } });
  await open('adversaries');
  await d.click(T('cipher-autopay'));
  await d.heldJump(3);
  check((await view('v.cipher.ransom_left')) === 0, 'Autopay leaves the reserve alone');
  say(`autopay: ${await text('.cipher-autopay')}`);
  await act({ type: 'set_reserves_on', on: false });
  await d.heldJump(1);
  check((await view('v.cipher.ransom_left')) > 0, 'reserves off, it pays');
  await open('adversaries');
  await shot('paid');
  say(`paid: ${await card()}`);
  for (const id of ['trace_cipher', 'infiltrate_cipher', 'dismantle_cipher']) {
    await open('projects');
    say(`${id}: ${await text(`.card.project[data-id="${id}"]`)}`);
    await nearlyDone([id]);
    await d.heldJump(1);
    await sleep(400);
    const popup = await text(MODAL);
    say(`${id} done: ${popup}`);
    check(popup !== null && !NAMES.test(popup), `${id}: its popup names no core`, popup);
    await shot(id);
    await d.clearModals();
    await counts(`after ${id}`);
  }
  check((await view('v.cipher.ended')) && (await view('v.cipher.hacked')) === 0, 'dismantled: none held, the ransom with him');
  await open('adversaries');
  await audit('his card at the end');
  say(`ended: ${await card()}`);
  const n = await view('v.saga.timeline.number');
  await d.toArrival({ warships: 0 });
  await d.clearModals({ max: 200 });
  for (let i = 0; i < 20 && (await view('v.saga.timeline.number')) === n; i++) {
    await d.heldJump(1);
    await d.clearModals({ max: 200 });
  }
  await d.speed(0);
  await open('adversaries');
  say(`the next timeline: ${await card()}`);
  check(!(await view('v.cipher.noticed')) && (await view('v.processors_hacked')) === 0, 'the next timeline starts without him');
};

// ---- H
const H = async () => {
  await from('mid_act2');
  const lines = ['if credits > 5:', '  reserve credits 5', '3x idle', 'fund orbital drydock 5 up to 3', 'buy land up to 5', 'build data center up to 4', 'X = 5', 'reserve titanium 5%'];
  await d.writeProgram(0, ['var X = 1', ...lines].join('\n'));
  await d.click(T('mode-blocks'));
  await sleep(300);
  const boxes = `[...document.querySelectorAll('[data-testid="block-editor"] .block-main input:not([type="checkbox"]), .block-main input[type="text"], .block-main input:not([type])')]`;
  const count = await evaluate(`new Set(${boxes}).size`);
  say(`${count} boxes: ${JSON.stringify(await evaluate(`[...new Set(${boxes})].map((e) => [e.getAttribute('aria-label'), e.value])`))}`);
  for (const typed of ['1.5k', '2M', '1k%', '1,500', '0', '', 'junk']) {
    for (let i = 0; i < count; i++) {
      const at = await evaluate(`(() => { const e = [...new Set(${boxes})][${i}]; if (!e || e.disabled) return null; e.scrollIntoView({ block: 'center' }); const r = e.getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; })()`);
      if (!at) continue;
      await d.clickAt(...at);
      await evaluate(`document.activeElement?.select?.()`);
      if (typed) await send('Input.insertText', { text: typed });
      else await d.press('Backspace');
      await d.press('Enter');
      await sleep(80);
    }
    check((await text('#notice')) === null, `"${typed}" in each box: no notice (668)`, await text('#notice'));
    say(`"${typed}" in each: ${JSON.stringify(await evaluate(`[...new Set(${boxes})].map((e) => e.value)`))}; notice ${await text('#notice')}`);
    await d.click(T('mode-text'));
    await sleep(250);
    say(`as text: ${JSON.stringify(await evaluate(`document.querySelector(${q(T('text-editor-area'))}).value`))}`);
    await d.click(T('mode-blocks'));
    await sleep(250);
  }
  await audit('Blocks with short numbers');
  await shot('blocks');
  // The startup notice belongs to its game.
  await d.writeProgram(0, 'idle');
  await act({ type: 'save_loadout', program: 0, slot: null, name: 'First' });
  await act({ type: 'set_startup', loadout: await view(`v.library.findIndex((l) => l && l.name === 'First')`) });
  await d.writeProgram(0, 'idle\n7x idle');
  await act({ type: 'retire' });
  await sleep(300);
  await d.clearModals();
  await sleep(300);
  check(await d.exists(NOTICE), 'the notice is up');
  await d.namedCheckpoint('act2_start');
  await d.clearModals();
  await sleep(300);
  check(!(await d.exists(NOTICE)), 'another game opens without it', await text(NOTICE));
  check((await evaluate(`document.querySelectorAll('.startup-flash').length`)) === 0, 'and without the flash');
};

try {
  await { A, B, C, D, E, F, G, H }[STEP]();
} catch (e) {
  check(false, String(e?.stack ?? e));
  await shot('failed').catch(() => {});
}
say(`page errors: ${JSON.stringify(b.errors).slice(0, 800)}`);
await b.close();
say(`${failures} failed. DONE`);
process.exit(failures ? 1 : 0);
