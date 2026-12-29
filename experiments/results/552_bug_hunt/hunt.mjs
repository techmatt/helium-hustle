// 552's bug hunt driver: what 536-551 changed, driven through the page's own controls. Against a
// `vite preview` (HH_URL), from the repo root:
//   HH_URL=http://localhost:<port>/ HH_ONLY=ABCDEFGHI node experiments/results/552_bug_hunt/hunt.mjs
// HH_WIDTH (default 1280), HH_THEME (light|dark). Output (shots, result-<steps>.json) goes to
// out/552_bug_hunt/hunt/<width>-<theme>/. Exit 1 on a FAIL. A step loads a saved start whose state
// it changes on the way in (`edited`), so it needs no long play. Steps:
//  A  projects (550, 551): the Orbital Drydock at Max over three copies (the limit follows the
//     price, the days its card says are the days it takes), then a retirement keeps its copies
//     and price, the ship cards and the mix strip
//  B  the ideology cutoff (548): scores that fade to just above and below 5, Ideologies' and
//     Retirement's lines, the run that begins
//  C  the opening (544) in a new game, cheats off: which cards show and what they say they need
//  D  three colors (542): the strip and the Space screen with no fleet, one color, two, an even
//     one; a wave lost and a wave won, their summaries
//  E  every tile late in a timeline, all Earth Tech reached, a Mass Driver with Rapid Cycling
//  F  programs across runs (549, 543): failure notes, a retirement, "New game from…" with a
//     startup program, reloads between
//  G  the same, in the ways 549's own check doesn't end a run: an emptied tab's undo in the next
//     run, a draft that can't be read, a program's own `retire`, a startup program that loads into
//     another tab, one deleted, a wave won
//  H  the Selene stipend above its least and the three timeline projects a first retirement opens
//     (536-541): each completed, its popup, the next run's summary, buildings and research
//  I  a new game at real speed (~1.5 min): 1x and 3x with Cheats off, a shot every few seconds
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { launch, driver, capture, sleep, q, TAKEOVER_TILES } from '../../../web/scripts/cdp.mjs';
import { AUDIT } from '../../../web/scripts/audit.mjs';

const WIDTH = Number(process.env.HH_WIDTH ?? 1280);
const THEME = process.env.HH_THEME ?? 'light';
const ONLY = process.env.HH_ONLY ?? 'ABCDEFGHI';
const here = resolve(`out/552_bug_hunt/hunt/${WIDTH}-${THEME}`);
mkdirSync(here, { recursive: true });
const url = process.env.HH_URL;
if (!url) throw new Error('HH_URL: a vite preview of a static build');
const HEIGHT = WIDTH >= 1920 ? 1080 : 800;
const b = await launch({ width: WIDTH, height: HEIGHT, emulate: true, profileRoot: resolve(here, 'profile'), log: true });
const { evaluate, send } = b;
const d = driver(b, { url: `${url}?dev`, settle: 700, readyMs: 60000 });

const results = [];
const str = (x) => (typeof x === 'string' ? x : JSON.stringify(x)) ?? '';
const check = (step, name, ok, detail = '') => {
  results.push({ step, name, ok: !!ok, detail: str(detail) });
  console.log(ok ? 'PASS' : 'FAIL', `${step}:`, name, ok ? str(detail).slice(0, 300) : str(detail));
};
const note = (step, name, detail) => console.log('NOTE', `${step}:`, name, str(detail));
let shotN = 0;
const shot = async (name) => capture(b, resolve(here, `${ONLY}-${String(++shotN).padStart(2, '0')}-${name}.png`)).catch((e) => console.log('shot failed', name, String(e)));
const audit = async (step, where) => {
  const found = (await evaluate(AUDIT)) ?? [];
  check(step, `audit ${where}`, found.length === 0, found.slice(0, 8));
};
const view = (expr) => evaluate(`(() => { const v = window.hhDebug.view(); return ${expr}; })()`);
const inner = (sel) => evaluate(`document.querySelector(${q(sel)})?.innerText ?? null`);
const flat = (s) => (s ?? '').replace(/\s+/g, ' ').trim();
await send('Page.addScriptToEvaluateOnNewDocument', { source: `try { localStorage.setItem('hh.theme', ${q(THEME)}); } catch {}` });

/** Loads the start `id` with its state changed by `f` (a function's source, given the state). */
let edits = null;
const edited = async (id, f) => {
  if (edits) await send('Page.removeScriptToEvaluateOnNewDocument', { identifier: edits });
  const source = `{ const real = window.__realFetch ??= window.fetch; window.fetch = async (u, o) => {
    const r = await real(u, o);
    if (!String(u).endsWith(${q(`${id}.json`)})) return r;
    const c = await r.json(); const inner = typeof c.state === 'string'; const g = inner ? JSON.parse(c.state) : c.state;
    (${f})(g); c.state = inner ? JSON.stringify(g) : g;
    return new Response(JSON.stringify(c), { headers: { 'Content-Type': 'application/json' } }); }; }`;
  edits = (await send('Page.addScriptToEvaluateOnNewDocument', { source })).result?.identifier;
  await evaluate(source);
  await d.namedCheckpoint(id);
  await d.autoStory();
  await d.clearModals();
  await d.speed(0);
  await d.clearModals();
};
const retire = async () => {
  await d.panel('retirement');
  await d.click('[data-testid="retire"]');
  await sleep(150);
  await d.click('[data-testid="retire-confirm"]');
  await d.waitFor(`!!document.querySelector('[data-testid="summary"]')`, 'the run summary', 8000);
};
/** Opens a tile, waits, shoots and audits it, and closes a takeover again. */
const look = async (step, tile, name = tile) => {
  await d.panel(tile);
  await sleep(500);
  await shot(name);
  await audit(step, name);
  const text = flat(await inner(TAKEOVER_TILES.includes(tile) ? `[data-takeover="${tile}"]` : `[data-panel="${tile}"]`));
  if (TAKEOVER_TILES.includes(tile)) await d.closeTakeover(tile).catch(() => {});
  return text;
};
const steps = {};

const own = `const have = (id, n) => { g.run.buildings[id] = { owned: n, active: n, bonus: 0, free: 0, unpaid: 0 }; };
  const ship = (kind, hull, yours = false) => ({ kind, from: { x: '0.000000', y: '0.000000' }, at: { x: '0.000000', y: '0.000000' }, depart: 0, land: 0, target: null, hull, yours });`;
const base = `${own} have('smelter', 3); have('excavator', 6); have('solar_panel', 60); have('storage_depot', 30); have('research_lab', 2);`;
const project = (id) => view(`v.projects.find((p) => p.id === ${q(id)})`);
const card = async (id) => flat(await inner(`.project[data-id="${id}"]`));

steps.A = async () => {
  await edited('mid_act2', `(g) => { ${base} g.run.resources.credits = '400000.000000'; g.run.resources.titanium = '3000.000000'; g.run.resources.propellant = '3000.000000'; }`);
  await d.panel('projects');
  const maxAll = `[...document.querySelectorAll('.project[data-id="orbital_drydock"] button')].filter((x) => /max/i.test(x.innerText)).forEach((x) => x.click())`;
  await evaluate(maxAll);
  await sleep(300);
  let p = await project('orbital_drydock');
  check('A', 'Max sets every rate to its most', Object.keys(p.costs).every((r) => p.rates[r] === p.max_rates[r]), [p.rates, p.max_rates]);
  const says = await card('orbital_drydock');
  note('A', 'card', says);
  for (let copy = 1; copy <= 3; copy++) {
    let days = 0;
    while ((p = await project('orbital_drydock')).completions < copy && days < 1300) {
      for (const x of ['titanium', 'propellant']) await d.grant(x, 400);
      await d.grant('credits', 5000);
      await d.setBoredom(0);
      await d.jump(25);
      days += 25;
    }
    note('A', `copy ${copy}`, [days, p.completions, p.costs, p.rates, p.max_rates]);
    check('A', `after copy ${copy} a rate at the most is still at the most`, Object.keys(p.costs).every((r) => p.rates[r] === p.max_rates[r]), [p.rates, p.max_rates]);
    note('A', `card after ${copy}`, await card('orbital_drydock'));
    if (copy === 2) await shot('drydock-2');
  }
  await d.clearModals();
  await d.speed(0);
  await audit('A', 'Projects');
  await shot('projects-3');
  const before = await project('orbital_drydock');
  await retire();
  await d.clearModals();
  await d.speed(0);
  const after = await project('orbital_drydock');
  check('A', 'a retirement keeps the copies and the price', after.completions === before.completions && q(after.costs) === q(before.costs), [before.completions, after.completions, after.costs]);
  check('A', 'and starts with no rate', Object.values(after.rates).every((r) => Number(r) === 0), after.rates);
  await d.panel('projects');
  note('A', 'card in the next run', await card('orbital_drydock'));
  await evaluate(`document.querySelector('[data-testid="fleet-mix"]')?.scrollIntoView({ block: 'start' })`);
  await sleep(200);
  await shot('ships');
};

steps.B = async () => {
  await edited('mid_act2', `(g) => { ${base} g.run.resources.credits = '20000.000000'; g.run.ideology = { nationalist: '300.000000', humanist: '30.000000', rationalist: '-40.000000' }; }`);
  await d.jump(3);
  const after = await view('v.next_run.ideology.map((x) => [x.axis, x.score])');
  note('B', 'the next run would start with', after);
  note('B', 'ideologies', (await look('B', 'ideologies')).slice(0, 2500));
  note('B', 'retirement', (await look('B', 'retirement')).slice(0, 3500));
  const shown = await evaluate(`[...document.querySelectorAll('.ret-start')].map((e) => [e.dataset.start, e.dataset.amount])`);
  note('B', 'rows', shown);
  await retire();
  await sleep(400);
  await shot('summary');
  await audit('B', 'the run summary');
  note('B', 'summary', flat(await inner('[data-testid="summary"]')).slice(0, 2000));
  await d.clearModals();
  const now = await view('v.ideology.map((x) => [x.axis, x.score])');
  check('B', 'the run starts with the scores shown', q(now) === q(after), [after, now]);
  check('B', 'none under 5 but 0', now.every(([, s]) => Number(s) === 0 || Number(s) >= 5), now);
};

steps.C = async () => {
  if (edits) await send('Page.removeScriptToEvaluateOnNewDocument', { identifier: edits });
  edits = null;
  for (const quest of ['qpower_boot_sequence', 'qsmelting', 'qfirst_shipment', 'qtrade']) {
    await d.setCheats(true);
    await d.checkpoint(quest);
    await d.setCheats(false);
    await d.clearModals();
    await d.speed(0);
    const cards = await view(`v.buildings.filter((x) => ['excavator', 'refinery', 'smelter', 'solar_panel'].includes(x.id)).map((x) => [x.id, x.visible ?? null, x.unlocked ?? null, x.owned, x.requires ?? null])`);
    note('C', quest, cards);
    note('C', `${quest} buildings`, (await look('C', 'buildings', `buildings-${quest}`)).slice(0, 1800));
    if (await d.exists('.nav-tile[data-nav="research"]')) note('C', `${quest} research`, (await look('C', 'research', `research-${quest}`)).slice(0, 1500));
    note('C', `${quest} story`, (await look('C', 'story', `story-${quest}`)).slice(0, 700));
  }
  await d.setCheats(true);
};

const FLEETS = {
  none: [],
  one: Array(5).fill('tender'),
  two: ['tender', 'tender', 'hornet', 'hornet', 'hornet'],
  picket: ['picket', 'picket', 'tender'],
  even: ['tender', 'hornet', 'cutter', 'dreadnought', 'ranger', 'carrier'],
};
steps.D = async () => {
  for (const [name, kinds] of Object.entries(FLEETS)) {
    await edited('mid_act2', `(g) => { ${base} g.saga.timeline.swarm.ships = ${q(kinds)}.map((k, i) => ship(k, '500.000000', i === 0)); g.run.resources.credits = '50000.000000'; }`);
    const mix = await view('v.fleet_mix');
    note('D', `${name} mix`, [mix.factor, mix.short.map((c) => c.id), mix.parts.map((p) => [p.color?.id ?? null, p.share])]);
    note('D', `${name} strip`, await evaluate(`(() => { const e = document.querySelector('[data-testid="fleet-mix"]'); return e ? [e.innerText, e.dataset.tip] : null; })()`));
    await d.panel('space');
    await sleep(300);
    await evaluate(`document.querySelectorAll('[data-takeover="space"] details').forEach((e) => (e.open = true))`);
    const types = await evaluate(`document.querySelector('[data-testid="space-open-types"]')?.textContent ?? null`);
    check('D', `${name}: the types Earth's yards build`, / types: [A-Z][A-Za-z, ]+\.( Earth Tech opens more\.)?$/.test(types ?? ''), types);
    await d.closeTakeover('space').catch(() => {});
    note('D', `${name} space`, (await look('D', 'space', `space-${name}`)).slice(0, 1600));
    await d.panel('projects');
    await evaluate(`document.querySelector('[data-testid="fleet-mix"]')?.scrollIntoView({ block: 'start' })`);
    await sleep(200);
    await shot(`strip-${name}`);
    note('D', `${name} strip on Projects`, await evaluate(`(() => { const e = document.querySelector('[data-testid="fleet-mix"]'); return e ? [e.innerText, e.dataset.tip] : null; })()`));
    note('D', `${name} needed`, await evaluate(`[...document.querySelectorAll('[data-testid="ship-needed"]')].map((e) => e.closest('.project').dataset.id)`));
  }
  // A weak one-color fleet loses the first wave; a strong even one wins it.
  for (const [name, kinds] of [['lost', Array(6).fill('tender')], ['won', Array.from({ length: 48 }, (_, i) => ['tender', 'hornet', 'cutter'][i % 3])]]) {
    await edited('mid_act2', `(g) => { ${base} g.saga.timeline.swarm.ships = ${q(kinds)}.map((k, i) => ship(k, '900.000000', i % 4 === 0)); }`);
    const at = await d.toArrival({});
    check('D', `${name}: the battle opens`, at);
    await sleep(1200);
    await shot(`battle-${name}`);
    await audit('D', `the battle, ${name}`);
    await d.click('[data-testid="battle-skip"]').catch(() => {});
    await d.waitFor(`!!document.querySelector('[data-testid="battle-ending"]')`, 'the ending', 90000);
    await sleep(800);
    await shot(`summary-${name}`);
    await audit('D', `the battle summary, ${name}`);
    note('D', `${name} summary`, flat(await evaluate(`document.querySelector('[data-testid="battle-ending"]').innerText + ' || ' + (document.querySelector('[data-testid="battle-summary"]')?.innerText ?? '')`)).slice(0, 2500));
    await d.clearModals();
    await d.speed(0);
    note('D', `${name} space after`, (await look('D', 'space', `space-after-${name}`)).slice(0, 1200));
  }
};

const TILES = ['buildings', 'research', 'commands', 'programs', 'launch_pads', 'projects', 'adversaries', 'ideologies', 'timeline', 'earth_lab', 'space', 'cortex', 'retirement', 'achievements', 'story', 'stats', 'menu'];
steps.E = async () => {
  await edited('mid_act2', `(g) => { ${base} have('mass_driver', 3); have('launch_pad', 4); have('battery', 8); have('data_center', 3); have('refinery', 4); have('fabricator', 2); have('electrolysis', 2);
    const t = g.saga.timeline; for (const k of ['industry', 'space', 'society', 'fringe']) t.earth_tech.tracks[k] = '1200000.000000';
    t.day = 12000; t.swarm.ships = ['tender', 'tender', 'hornet', 'dreadnought'].map((k, i) => ship(k, '700.000000', i === 1));
    g.run.research = ['basic_blueprints', 'momentum_tether', 'rapid_cycling', 'trade_promotion', 'market_awareness'].sort(); g.run.resources.credits = '80000.000000'; g.run.resources.he3 = '900.000000'; g.run.resources.science = '9000.000000'; g.run.resources.propellant = '500.000000'; }`);
  await d.jump(12);
  await d.clearModals();
  await d.speed(0);
  note('E', 'driver', await view('v.mass_driver'));
  for (const t of TILES) note('E', t, (await look('E', t)).slice(0, t === 'launch_pads' || t === 'research' ? 3000 : 900));
  await retire();
  await sleep(400);
  await shot('summary');
  await audit('E', 'the run summary');
  await d.clearModals();
};

const tab = (i) => evaluate(`(() => { const p = window.hhDebug.program(${i}); return { n: p.entries.length, unsaved: p.unsaved, draft: p.draft, source: p.source, light: p.status?.light ?? null, tip: p.status?.tip ?? null, kept: p.kept.filter(Boolean).length }; })()`);
steps.F = async () => {
  await edited('mid_act2', `(g) => { ${base} g.run.resources.credits = '5000.000000'; }`);
  await d.writeProgram(0, 'idle\nbuild fusion plant\nsell cloud compute');
  await d.writeProgram(1, '2x idle\nload "Nothing" into C\nidle');
  await d.speed(1);
  await sleep(6000);
  await d.speed(0);
  const was = await tab(0);
  note('F', 'before', [was, await tab(1)]);
  await shot('notes');
  await audit('F', 'Programs with notes');
  await retire();
  await d.clearModals();
  await d.speed(0);
  const next = [await tab(0), await tab(1)];
  check('F', 'the lines stay, their notes go', next[0].n === was.n && next.every((p) => p.kept === 0), next);
  await d.load();
  await d.autoStory();
  await d.clearModals();
  check('F', 'a reload changes neither tab', q([await tab(0), await tab(1)]) === q(next), [await tab(0), await tab(1)]);
  await d.panel('programs');
  await sleep(300);
  await shot('next-run');
  await audit('F', 'Programs, the next run');
  // A saved start with a startup program marked: it opens in Program A.
  await d.writeProgram(0, '3x idle\nsell cloud compute');
  await d.saveProgram('Mine');
  const i = await view(`v.library.findIndex((l) => l.name === 'Mine')`);
  await d.click(`[data-testid="loadout-menu-${i}"]`);
  await d.click(`[data-testid="loadout-startup-${i}"]`);
  await sleep(300);
  await d.writeProgram(0, '7x idle');
  await sleep(1500);
  await d.namedCheckpoint('mid_act2');
  await d.autoStory();
  await d.clearModals();
  await d.speed(0);
  const opened = await tab(0);
  check('F', 'New game from… opens on the startup program, saved', opened.n === 2 && !opened.unsaved, opened);
  await d.panel('programs');
  await sleep(300);
  await shot('new-game');
};

const AREA = '[data-testid="text-editor-area"]';
const text = async (i) => {
  await d.openText();
  await d.programTab(i);
  return (await evaluate(`document.querySelector('${AREA}').value`)).trim();
};
const markStartup = async (name) => {
  const i = await view(`v.library.findIndex((l) => l.name === ${q(name)})`);
  await d.click(`[data-testid="loadout-menu-${i}"]`);
  await d.click(`[data-testid="loadout-startup-${i}"]`);
  await sleep(300);
};
const nextRun = async () => {
  await d.clearModals();
  await d.speed(0);
};
steps.G = async () => {
  await edited('mid_act2', `(g) => { ${base} g.run.resources.credits = '5000.000000'; }`);
  check('G', 'Metaprogramming is open', await view('v.meta_open'));
  // An emptied tab, undone in the next run.
  await d.writeProgram(1, '2x idle\nsell cloud compute');
  await d.saveProgram('Side');
  await d.writeProgram(1, '');
  check('G', 'emptied: no lines, no name', (({ n, source }) => n === 0 && source == null)(await tab(1)), await tab(1));
  // A draft that can't be read stands in Program A as the run ends.
  await d.writeProgram(0, 'idle\nfrobnicate the moon');
  note('G', 'unreadable draft before', [await tab(0), await text(0)]);
  await retire();
  await nextRun();
  const draft = await text(0);
  check('G', 'the unreadable draft is still in the box', draft.includes('frobnicate'), draft);
  await shot('unreadable-draft');
  await audit('G', 'Programs with an unreadable draft');
  await text(1);
  await evaluate(`document.querySelector('${AREA}').focus()`);
  await d.press('z', { modifiers: 2, commands: ['undo'] });
  await sleep(600);
  const back = await tab(1);
  check('G', "Ctrl+Z in the next run brings the emptied tab's program back with its name", back.n === 2 && back.source != null && !back.unsaved, [back, await text(1)]);

  // A startup program that fills another tab and gives it a processor, then a program's own retire.
  await d.writeProgram(0, 'load "Side" into B\nidle');
  await d.saveProgram('Opening');
  await markStartup('Opening');
  await d.writeProgram(1, '9x idle');
  await d.saveProgram('Nine');
  await d.writeProgram(0, 'idle\nretire');
  await d.saveProgram('Ender');
  const was = await view('v.run');
  await d.speed(1);
  await d.waitFor(`!!document.querySelector('[data-testid="summary"]')`, "the program's retirement", 30000);
  await shot('own-retire-summary');
  await audit('G', "the summary after a program's own retire");
  await nextRun();
  check('G', 'a new run', (await view('v.run')) > was, [was, await view('v.run')]);
  note('G', 'opening', [await tab(0), await text(0), await tab(1), await text(1)]);
  check('G', 'the startup program is in A', (await text(0)).startsWith('load'));
  await d.speed(1);
  await sleep(2500);
  await d.speed(0);
  check('G', 'its load reaches B', (await text(1)).startsWith('2x idle'), [await tab(0), await tab(1), await text(1)]);
  await shot('opened');

  // The startup program deleted: the next run keeps A.
  const i = await view(`v.library.findIndex((l) => l.name === 'Opening')`);
  await d.click(`[data-testid="loadout-menu-${i}"]`);
  await d.click(`[data-testid="loadout-delete-${i}"]`);
  await sleep(300);
  await d.writeProgram(0, '5x idle');
  const kept = await text(0);
  await retire();
  await shot('summary-no-startup');
  await nextRun();
  check('G', 'no startup program: A keeps its lines', (await text(0)) === kept, [kept, await text(0)]);

  // A wave won: the run goes on.
  await d.toArrival({ warships: 60 });
  await d.click('[data-testid="battle-skip"]').catch(() => {});
  await d.waitFor(`!!document.querySelector('[data-testid="battle-ending"]')`, 'the ending', 90000);
  note('G', 'the ending', flat(await inner('[data-testid="battle-ending"]')).slice(0, 300));
  await nextRun();
  note('G', 'after the wave', [await view('v.run'), await view('v.saga.ended'), await tab(0), await tab(1)]);
  check('G', 'after the wave A keeps its lines', (await text(0)) === kept, [kept, await text(0)]);
  await d.load();
  await d.autoStory();
  await d.clearModals();
  check('G', 'and after a reload', (await text(0)) === kept, await text(0));
};

const STARTERS = ['foundation_grant', 'blueprint_archive', 'lunar_cartography'];
/** The popups are read here, not clicked away. */
const readPopups = () => evaluate('window.__autoStory?.disconnect(); window.__autoStory = undefined');
steps.H = async () => {
  // The Drydock's third copy, a hair short of paid (each copy 1.3 times the last).
  const costs = JSON.parse(readFileSync('content/projects.json', 'utf8')).find((p) => p.id === 'orbital_drydock').costs;
  const third = Object.fromEntries(Object.entries(costs).map(([r, n]) => [r, (Number(n) * 1.69 - 2).toFixed(6)]));
  await edited('mid_act2', `(g) => { ${base} have('battery', 60); g.career.best_run_credits = '48765.400000'; g.run.resources.credits = '20000.000000'; g.run.resources.science = '900.000000';
    g.career.projects = { completions: { orbital_drydock: 2 }, progress: { orbital_drydock: ${q(third)},
      foundation_grant: { credits: '5990.000000', energy: '3990.000000', regolith: '2990.000000', titanium: '495.000000' },
      blueprint_archive: { credits: '5990.000000', science: '995.000000' }, lunar_cartography: { credits: '3990.000000', propellant: '495.000000', regolith: '1990.000000' } } }; }`);
  for (const r of ['titanium', 'propellant', 'regolith', 'science', 'energy']) await d.grant(r, 60);
  await readPopups();
  const landWas = flat(await inner('[data-testid="land-offer"]'));
  for (const id of ['orbital_drydock', ...STARTERS]) {
    const p = await project(id);
    check('H', `${id} is open, nearly paid`, p?.unlocked && p.completions === (id === 'orbital_drydock' ? 2 : 0), [p?.completions, p?.costs]);
    await d.panel('projects');
    await evaluate(`[...document.querySelectorAll('.project[data-id="${id}"] button')].filter((x) => /max/i.test(x.innerText)).forEach((x) => x.click())`);
    await d.speed(1);
    // The edited state also ends side quests: their popups are read first.
    for (let i = 0; i < 60 && !(await d.exists('[data-testid="project-done"]')); i++) {
      if (await d.exists('[data-testid="story-next"]')) await d.click('[data-testid="story-next"]');
      await sleep(250);
    }
    const popup = flat(await inner('[data-testid="project-done"]'));
    note('H', `${id} popup`, popup);
    if (id === 'orbital_drydock') check('H', "a third copy's popup counts all three", /15% higher/.test(popup), popup);
    await shot(`popup-${id}`);
    await audit('H', `${id}'s popup`);
    await d.clearModals();
    await d.speed(0);
  }
  await d.panel('buildings');
  note('H', 'land', [landWas, flat(await inner('[data-testid="land-offer"]'))]);
  note('H', 'retirement', (await look('H', 'retirement')).slice(0, 2500));
  const next = await view('v.next_run');
  await retire();
  await shot('summary');
  await audit('H', 'the run summary');
  note('H', 'summary', flat(await inner('[data-testid="summary"]')).slice(0, 1500));
  await nextRun();
  const credits = Number(await view('v.resources.find((r) => r.id === "credits").amount'));
  check('H', 'the stipend is a tenth of the best run', credits === 4876, credits);
  const owned = await view(`Object.fromEntries(v.buildings.map((x) => [x.id, x.owned]))`);
  check('H', "the Grant's buildings stand", owned.solar_panel === 3 && owned.excavator === 2 && owned.smelter === 1 && owned.launch_pad === 1, owned);
  note('H', 'research', (await look('H', 'research')).slice(0, 900));
  note('H', 'buildings', (await look('H', 'buildings')).slice(0, 1500));
  note('H', 'next_run said', next);
};

steps.I = async () => {
  if (edits) await send('Page.removeScriptToEvaluateOnNewDocument', { identifier: edits });
  edits = null;
  await d.checkpoint('qpower_boot_sequence');
  await d.setCheats(false);
  await d.clearModals();
  await readPopups();
  await d.panel('commands');
  // Sell Cloud Compute, and Buy Titanium for the panel's price.
  for (const c of ['cloud_compute', 'cloud_compute', 'cloud_compute', 'buy_titanium']) {
    await d.pickCommand(c);
    await d.click(`[data-testid="add-${c}"]`);
  }
  const t0 = Date.now();
  let last = '';
  for (const [s, secs] of [[1, 24], [3, 60]]) {
    await d.speed(s);
    for (const end = Date.now() + secs * 1000; Date.now() < end; ) {
      await sleep(3000);
      // A player's turn: read what opened, then build what the open panel offers.
      const modal = flat(await inner('[data-testid="story-modal"]'));
      if (modal) {
        note('I', `${Math.round((Date.now() - t0) / 1000)} s, a popup`, modal.slice(0, 400));
        await d.clearModals();
        await d.speed(s);
      }
      await d.panel('buildings');
      const now = [await view('[v.day, v.quest?.id ?? null]'), flat(await inner('[data-panel="buildings"]'))];
      if (now[1] !== last) await shot(`real-${s}x`);
      last = now[1];
      for (const id of ['solar_panel', 'excavator', 'smelter'])
        if (await d.exists(`[data-testid="buy-${id}"][aria-disabled="false"]`)) {
          await d.click(`[data-testid="buy-${id}"]`);
          note('I', `${Math.round((Date.now() - t0) / 1000)} s, bought`, id);
          break;
        }
    }
  }
  note('I', 'after', [await view('v.day'), last.slice(0, 700)]);
  await d.speed(0);
  await d.setCheats(true);
};

try {
  await d.load();
  await d.autoStory();
  await d.clearModals();
  await d.setCheats(true);
  for (const s of ONLY) {
    const t = Date.now();
    try {
      await d.setCheats(true);
      await steps[s]();
    } catch (e) {
      check(s, 'step ran', false, String(e?.stack ?? e));
      await shot(`${s}-threw`);
    }
    console.log(`-- ${s} ${Math.round((Date.now() - t) / 1000)} s`);
  }
  check('all', 'no page errors', b.errors.length === 0, b.errors.slice(0, 6));
} finally {
  writeFileSync(resolve(here, `result-${ONLY}.json`), JSON.stringify(results, null, 1));
  b.close();
}
const failed = results.filter((x) => !x.ok);
console.log(`${results.length} checks, ${failed.length} failed`);
process.exit(failed.length ? 1 : 0);
