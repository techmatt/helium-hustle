// 516's bug hunt driver: what 494-515 changed, driven through the page's own controls. Against a
// `vite preview` (HH_URL), from the repo root:
//   HH_URL=http://localhost:<port>/ HH_ONLY=ABCDEFGH node experiments/results/516_bug_hunt/hunt.mjs
// HH_WIDTH (default 1280), HH_THEME (light|dark). Output (shots, result-<steps>.json) goes to
// out/516_bug_hunt/hunt/<width>-<theme>/. Exit 1 on a FAIL. A step loads a saved start whose state
// it changes on the way in (`edited`: ranks, buildings, projects), so it needs no long play. Steps:
//  A  ideology ranks (515) at +12 / −4 / 0, at −15 and at 0: Ideologies with and without its
//     breakdown, the tools' cards, a resource's breakdown, Earth Tech's sources, land's price
//  B  land and the Mining Charter (515): the price shown is the price paid, the Charter's land
//     granted once
//  C  the Retirement page (514): its rows against the run that begins, a negative score, folds
//  D  launch pads and the Mass Driver (513): the 100% launch, no cargo, no segment working
//  E  Earth Tech's nodes (513): every name fits its slot, every hover card inside the window
//  F  `assign processors` over several tabs (509) in Text and Blocks, program hovers (512)
//  G  project funding (504, 506): a short resource's shares on the cards
//  H  round 5's fixes: Earth Tech's gains named, a drafted talent's notice, the Timeline chart's
//     label, Space's clock under the pointer
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { launch, driver, capture, sleep, q } from '../../../web/scripts/cdp.mjs';
import { AUDIT } from '../../../web/scripts/audit.mjs';

const WIDTH = Number(process.env.HH_WIDTH ?? 1280);
const THEME = process.env.HH_THEME ?? 'light';
const ONLY = process.env.HH_ONLY ?? 'ABCDEFGH';
const here = resolve(`out/516_bug_hunt/hunt/${WIDTH}-${THEME}`);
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
  await d.clearModals();
  await d.speed(0);
  await d.clearModals();
};
const hover = async (sel) => {
  const at = await evaluate(`(() => { const e = document.querySelector(${q(sel)}); if (!e) return null; e.scrollIntoView({ block: 'center' }); const r = e.getBoundingClientRect(); return [r.left + Math.min(r.width / 2, 40), r.top + r.height / 2]; })()`);
  if (!at) return null;
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 3, y: 3 });
  await sleep(60);
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: at[0], y: at[1] });
  await sleep(350);
  return evaluate(`[...document.querySelectorAll('.tooltip, [role="tooltip"], .help-card, #tooltip')].filter((e) => e.getBoundingClientRect().width).map((e) => e.innerText).join('\\n---\\n')`);
};
const steps = {};

const own = `const have = (id, n) => { g.run.buildings[id] = { owned: n, active: n, bonus: 0, free: 0, unpaid: 0 }; };`;
const RANKS = {
  mixed: { nationalist: 12500, humanist: -350, rationalist: 0 },
  high: { nationalist: -350, humanist: -350, rationalist: 12500 },
  low: { nationalist: -40000, humanist: 45, rationalist: -40000 },
  zero: { nationalist: 0, humanist: 0, rationalist: 0 },
};
steps.A = async () => {
  for (const [name, r] of Object.entries(RANKS)) {
    await edited('mid_act2', `(g) => { ${own}
      for (const [a, x] of Object.entries(${q(r)})) g.run.ideology[a] = x.toFixed(6);
      have('recreation_dome', 2); have('excavator', 6); have('smelter', 3); have('refinery', 3); have('fabricator', 2); have('research_lab', 3); have('solar_panel', 40); have('storage_depot', 4); have('electrolysis', 2);
      g.run.research = ['dream', 'theorize']; g.run.resources.credits = '50000.000000'; g.run.resources.regolith = '100.000000'; }`);
    await d.jump(4);
    await d.clearModals();
    note('A', name, await view('v.ideology.map((x) => [x.axis, x.rank, x.tool])'));
    await d.panel('ideologies');
    await sleep(200);
    await shot(`ideologies-${name}`);
    await audit('A', `Ideologies ${name}`);
    await evaluate(`document.querySelector('[data-panel="ideologies"] input[type=checkbox]')?.click()`);
    await sleep(200);
    await shot(`ideologies-${name}-breakdown`);
    await audit('A', `Ideologies ${name}, breakdown`);
    note('A', `${name} text`, await evaluate(`document.querySelector('[data-panel="ideologies"]').innerText.slice(0, 1500)`));
    await evaluate(`document.querySelector('[data-panel="ideologies"] input[type=checkbox]')?.click()`);
    for (const p of ['buildings', 'commands', 'earth_lab', 'stats']) {
      await d.panel(p);
      await sleep(250);
      await shot(`${p}-${name}`);
      await audit('A', `${p} ${name}`);
      if (p === 'earth_lab') await d.closeTakeover('earth_lab').catch(() => {});
    }
  }
};

steps.B = async () => {
  await edited('mid_act2', `(g) => { ${own} have('smelter', 5); have('solar_panel', 30); g.run.ideology.humanist = '700.000000'; g.run.resources.credits = '90000.000000'; }`);
  await d.panel('buildings');
  for (let i = 0; i < 4; i++) {
    const was = await view(`({ price: v.land_price, credits: v.resources.find((r) => r.id === 'credits').amount, land: v.resources.find((r) => r.id === 'land').amount })`);
    const shown = await evaluate(`[...document.querySelectorAll('[data-panel="buildings"] button')].find((x) => /land/i.test(x.innerText + (x.dataset.testid ?? '')))?.closest('.card, div')?.innerText ?? null`);
    await evaluate(`[...document.querySelectorAll('[data-panel="buildings"] button')].find((x) => /land/i.test(x.innerText + (x.dataset.testid ?? '')))?.click()`);
    await sleep(250);
    const now = await view(`({ credits: v.resources.find((r) => r.id === 'credits').amount, land: v.resources.find((r) => r.id === 'land').amount })`);
    check('B', `purchase ${i + 1} charges its shown price`, Math.abs(Number(was.credits) - Number(now.credits) - Number(was.price)) < 1e-5, { was, now, shown });
  }
  await shot('land');
  // The Charter done: its card, and a purchase gives what the offer says.
  await edited('mid_act2', `(g) => { ${own} have('smelter', 5); have('solar_panel', 30); g.run.resources.credits = '90000.000000'; g.career.projects.completions.lunar_land_grant = 1; }`);
  await d.panel('buildings');
  const land = () => view(`Number(v.resources.find((r) => r.id === 'land').amount)`);
  const [land0, offer] = [await land(), await evaluate(`document.querySelector('[data-testid="land-offer"]').innerText`)];
  await d.click('[data-testid="buy-land"]');
  await sleep(250);
  const gained = (await land()) - land0;
  check('B', 'with the Charter a purchase gives what the offer says', gained > 0 && offer.includes(String(gained)), [offer, gained]);
  await d.panel('projects');
  await evaluate(`[...document.querySelectorAll('[data-panel="projects"] input[type=checkbox]')].find((x) => /hide/i.test(x.closest('label')?.innerText ?? ''))?.click()`);
  await sleep(200);
  await shot('charter');
  await audit('B', 'Projects with the Charter');
};

steps.C = async () => {
  await edited('mid_act2', `(g) => { ${own} have('smelter', 5); have('solar_panel', 30); g.run.ideology = { humanist: '-130.000000', nationalist: '700.000000', rationalist: '-0.400000' };
    g.run.resources.credits = '90000.000000'; g.run.resources.he3 = '0.060000'; g.run.stats.credits_earned = '250000.000000';
    g.career.projects.completions = { foundation_grant: 1, starting_science: 1, blueprint_archive: 1 }; }`);
  await d.jump(40);
  await d.clearModals();
  await d.speed(0);
  await d.panel('retirement');
  await sleep(300);
  await shot('retirement');
  await audit('C', 'Retirement');
  note('C', 'text', await evaluate(`document.querySelector('[data-panel="retirement"]').innerText`));
  const rows = await evaluate(`[...document.querySelectorAll('.ret-start')].map((e) => [e.dataset.start, e.dataset.amount])`);
  check('C', 'no row shows nothing', !rows.some(([k, a]) => /^(resource|building)/.test(k) && /^×?0$/.test(a)), rows);
  await evaluate(`document.querySelector('.col-mid').scrollTo(0, 99999)`);
  await sleep(150);
  await shot('retirement-end');
  await d.click('[data-testid="retire"]');
  await sleep(150);
  await d.click('[data-testid="retire-confirm"]');
  await sleep(900);
  await shot('summary');
  await audit('C', 'the run summary');
  note('C', 'summary', await evaluate(`document.body.innerText.slice(0, 1800)`));
  await d.clearModals();
  const now = await view(`Object.fromEntries([...v.resources.map((r) => ['resource:' + r.id, r.amount]), ...v.buildings.map((x) => ['building:' + x.id, x.owned]), ...v.ideology.map((x) => ['ideology:' + x.axis, x.score])])`);
  for (const [k, a] of rows) {
    const [, figure, suffix] = a.match(/([−-]?[\d,]+(?:\.\d+)?)([KM]?)/) ?? [null, '', ''];
    const unit = { K: 1e3, M: 1e6 }[suffix] ?? 1;
    const n = Number(figure.replace(/,/g, '').replace('−', '-')) * unit;
    if (now[k] !== undefined) check('C', `${k} starts as shown`, Math.abs(Number(now[k]) - n) <= Math.max(1, unit / 100), [a, now[k]]);
  }
};

steps.D = async () => {
  const pads = (working, stopped = false) => `(g) => { ${own}
    have('solar_panel', 90); have('battery', 6); have('storage_depot', 6); have('launch_pad', 4); have('mass_driver', 3); g.run.buildings.mass_driver.active = ${working};
    const pad = (good, cargo) => ({ good, paused: false, cargo, cooldown: 0 });
    g.run.pads = [pad('he3', '100.000000'), pad('titanium', '60.000000'), pad(null, '0.000000'), pad('he3', '99.960000')];
    g.run.driver = { ...(g.run.driver ?? {}), good: 'he3', cargo: '200.000000', stopped: ${stopped} };
    for (const r of ['he3', 'titanium', 'propellant']) g.run.resources[r] = '90.000000';
    g.run.resources.energy = '300.000000'; g.run.top_price = true; }`;
  for (const [name, f] of [['running', pads(3)], ['no segment', pads(0)], ['no cargo', pads(3, true)]]) {
    await edited('mid_act2', f);
    await d.panel('launch_pads');
    await sleep(300);
    await shot(`pads-${name.replace(' ', '-')}`);
    await audit('D', `Launch Pads, driver ${name}`);
    note('D', name, await evaluate(`document.querySelector('[data-driver]')?.innerText ?? null`));
    if (name === 'no segment') {
      const label = await evaluate(`document.querySelector('[data-driver] .pad-status')?.innerText`);
      await d.jump(1);
      check('D', 'a driver with no segment working does not say it launches today', !/today/i.test(label), [label, await view('v.mass_driver.cargo')]);
    }
    if (name === 'running') {
      const pays = await view('[v.pads[0].pays, v.pads[0].top_price?.value, v.markets[0].pay.unit]');
      await evaluate(`document.querySelector('[data-testid="launch-0"]').click()`);
      await sleep(250);
      note('D', 'launched', [pays, await view('v.run_stats'), await view('v.pads[3].pays_full')]);
      await shot('pads-launched');
      check('D', 'the 100% line goes with the launch', !(await evaluate(`!!document.querySelector('[data-testid="top-price"]')`)));
      await d.setBoredom(1);
    }
  }
};

steps.E = async () => {
  // Every node seen, so each name is drawn.
  const ids = JSON.parse(readFileSync('content/earth_tech.json', 'utf8')).flatMap((x) => [x.id, ...(x.parts ?? []).map((p) => p.id)]);
  await edited('mid_act2', `(g) => { for (const id of ${JSON.stringify(ids)}) g.saga.earth_tech.seen[id] ??= 1; }`);
  await d.panel('earth_lab');
  await sleep(500);
  await shot('grid');
  await audit('E', 'the grid');
  const cut = await evaluate(`[...document.querySelectorAll('.et-word')].filter((e) => e.scrollWidth > e.clientWidth).map((e) => [e.textContent, e.scrollWidth, e.clientWidth])`);
  check('E', "every node's name fits its slot", cut.length === 0, cut);
  const nodes = await evaluate(`[...document.querySelectorAll('[data-takeover="earth_lab"] [data-node]')].map((e, i) => { e.dataset.hunt = i; return i; })`);
  const out = [];
  const texts = {};
  for (const i of nodes) {
    const t = await hover(`[data-hunt="${i}"]`);
    if (!t) continue;
    texts[i] = t;
    const box = await evaluate(`[...document.querySelectorAll('.tooltip, [role="tooltip"], .help-card, #tooltip')].map((e) => e.getBoundingClientRect()).filter((r) => r.width).map((r) => [r.left, r.top, r.right, r.bottom].map(Math.round))`);
    for (const [l, top, r, bottom] of box) if (l < 0 || top < 0 || r > WIDTH || bottom > HEIGHT) out.push([i, l, top, r, bottom, t.slice(0, 60)]);
  }
  check('E', `${nodes.length} nodes' hovers stay in the window`, nodes.length > 0 && out.length === 0, out);
  writeFileSync(resolve(here, 'earth-tech-hovers.json'), JSON.stringify(texts, null, 1));
};

steps.F = async () => {
  await edited('mid_act2', `(g) => { ${own} have('data_center', 8); have('solar_panel', 40); }`);
  await d.panel('programs');
  await d.click('[data-testid="mode-text"]');
  await sleep(300);
  await d.writeProgram(1, 'idle');
  await d.writeProgram(2, 'buy science');
  await d.writeProgram(0, 'assign processors B 2, C all\nassign processors this max\nset pads titanium up to 2\nload {assign processors B 1, C all} into D');
  await shot('assign-text');
  await audit('F', 'assign in Text');
  note('F', 'lines', await view('v.programs[0].entries'));
  await d.click('[data-testid="mode-blocks"]');
  await sleep(300);
  await d.programTab(0);
  await sleep(200);
  await shot('assign-blocks');
  await audit('F', 'assign in Blocks');
  const type = async (text) => {
    await evaluate(`(() => { const e = document.querySelector('[data-takeover="programs"] [data-assign-tabs]'); e.focus(); e.select(); })()`);
    await d.type(text);
    // (The driver's Enter fires no change event, as a real one does.)
    await evaluate(`document.activeElement?.blur()`);
    await sleep(300);
    return [await view('v.programs[0].entries[0]'), await evaluate(`document.querySelector('[data-takeover="programs"] [data-assign-tabs]')?.value ?? null`)];
  };
  const said = await hover('[data-takeover="programs"] [data-assign-tabs]');
  check('F', "the box says what its tabs have now, over its hint", /1 now|0 now|\d now/.test(said ?? '') && /comma/.test(said ?? ''), said);
  const code = await hover('[data-takeover="programs"] [data-inline-code]');
  check('F', "the braces' box says what its words come to", /now/.test(code ?? ''), code);
  const good = await type('C 1, B max');
  check('F', "Blocks' box takes tabs and max", good[1] === 'C 1, B all', good);
  const bad = await type('C 1, C 2');
  note('F', 'a tab twice', bad);
  await shot('assign-refused');
  const one = await type('B 3');
  note('F', 'one tab', one);
  await d.jump(3);
  await d.clearModals();
  note('F', 'ran', await view('v.programs.slice(0, 4).map((p) => [p.processors, p.outcomes])'));
  await shot('assign-ran');
};

steps.G = async () => {
  await edited('mid_act2', `(g) => { ${own} have('solar_panel', 40); g.run.project_rates = { foundation_grant: { credits: '40.000000' }, lunar_cartography: { credits: '20.000000' }, blueprint_archive: { credits: '10.000000' } }; g.run.resources.credits = '35.000000'; }`);
  await d.jump(1);
  await d.clearModals();
  await d.panel('projects');
  await sleep(300);
  await shot('projects-short');
  await audit('G', 'Projects, credits short');
  note('G', 'text', await evaluate(`document.querySelector('[data-panel="projects"]').innerText.slice(0, 1600)`));
  // Each short card gets the percentage it names of its own rate (516).
  const cards = await view(`v.projects.filter((p) => p.short_percents.credits).map((p) => [p.id, Number(p.rates.credits), Number(p.actual_rates.credits), Number(p.short_percents.credits)])`);
  check('G', 'every short card gets its named share of its rate', cards.length === 3 && cards.every(([, rate, got, pc]) => Math.abs(got / rate * 100 - pc) <= 0.06), cards);
};

steps.H = async () => {
  await edited('mid_act2', '(g) => {}');
  await d.panel('earth_lab');
  await sleep(500);
  const gains = await view('v.earth_tech.gains');
  const drawn = await evaluate(`[...document.querySelectorAll('[data-testid="et-gain"]')].map((e) => e.innerText)`);
  check('H', "Earth Tech names every bonus to its tracks' gains", gains.length > 0 && drawn.length === gains.length, drawn);
  await shot('gains');
  await d.panel('cortex');
  await sleep(900);
  const at = await evaluate(`(() => { const r = document.querySelector('[data-node="logic-root"]').getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; })()`);
  await d.clickAt(...at);
  await sleep(300);
  const flash = () => evaluate(`document.querySelector('#cortex-flash')?.innerText ?? null`);
  const said = await flash();
  check('H', 'a talent drafted with its point there starts at Resume', /starts when you resume/.test(said ?? ''), said);
  await shot('cortex-draft');
  await d.speed(1);
  await sleep(2500);
  const then = await flash();
  check('H', 'its notice goes once it works', !/Drafted/.test(then ?? ''), then);
  await d.speed(0);
  await d.panel('timeline');
  await sleep(500);
  await evaluate(`[...document.querySelectorAll('button')].find((e) => /^Fleet strength$/i.test(e.innerText.trim()))?.click()`);
  await sleep(400);
  await shot('timeline-fleet');
  const [label, figure] = await evaluate(`[document.querySelector('.tl-plot .tl-lane-label')?.getBoundingClientRect().right, document.querySelector('.tl-plot .tl-res-top')?.getBoundingClientRect().left]`);
  check('H', "the Timeline chart's label ends before its scale", label < figure, [label, figure]);
  await d.panel('space');
  await sleep(1200);
  const clock = '[data-testid="space-arrival-clock"]';
  const css = () => evaluate(`getComputedStyle(document.querySelector('${clock}')).color`);
  const plain = await css();
  await hover(clock);
  const hovered = await css();
  check('H', "Space's clock keeps its color under the pointer", plain === hovered, [plain, hovered]);
};

try {
  await d.load();
  await d.autoStory();
  await d.clearModals();
  await d.setCheats(true);
  for (const s of ONLY) {
    const t = Date.now();
    try {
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
