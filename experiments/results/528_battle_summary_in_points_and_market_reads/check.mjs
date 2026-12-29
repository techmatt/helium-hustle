// 528's browser check of the battle summary and the investment record's wording, against a
// `vite preview` (HH_URL). It stages four battles as game states (from the Mid-Act 2
// checkpoint, through the page's own wasm in node): Matt's loss (8 ships, intel rank 4), too few
// ships at intel rank 0, a loss while ahead on strength, and a win. Each state is served in
// place of web/dist's mid_act2.json, loaded as the checkpoint, and played a day into its
// battle. It reads the summary at 1280 and 1600 wide: both columns add up to their totals.
// Then, after the first loss, the timeline summary's and the Timeline view's "N% less" for the
// ideology that was funded, against the engine's factor. Shots: HH_SHOTS (default out/<item>/shots).
// Run from web/, after `npm run build`:
//   HH_URL=http://localhost:59456/ node ../experiments/results/528_battle_summary_in_points_and_market_reads/check.mjs
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, '../../..');
const out = resolve(root, 'out/528_battle_summary_in_points_and_market_reads');
const shots = process.env.HH_SHOTS ?? resolve(out, 'shots');
mkdirSync(shots, { recursive: true });

// ---- the four states ----
const pkg = resolve(root, 'web/src/wasm');
const m = await import(pathToFileURL(resolve(pkg, 'hh_wasm.js')).href);
await m.default({ module_or_path: readFileSync(resolve(pkg, 'hh_wasm_bg.wasm')) });
const source = JSON.parse(readFileSync(resolve(root, 'web/public/checkpoints/mid_act2.json'), 'utf8'));
const served = resolve(root, 'web/dist/checkpoints/mid_act2.json');
const base = m.rebase_config(source.state, readFileSync(resolve(root, 'configs/baseline.json'), 'utf8'));
const RANK = Number(JSON.parse(base).config.modules.scouts.params.intel_per_rank);
const cheat = (s, c) => m.apply(s, JSON.stringify({ type: 'cheat', cheat: c }));
/** The eve of the arrival with `kinds` as the fleet: intel rank, Aerospace rows, credits, and
 * the ship points the timeline made. */
const eve = ({ kinds, rank = 0, rows = [], credits = 0, hull = 1, seed }) => {
  let s = cheat(base, { kind: 'warships', count: kinds.length });
  for (const upgrade of rows) s = cheat(s, { kind: 'earth_tech_row', upgrade });
  s = cheat(s, { kind: 'to_arrival' });
  const g = JSON.parse(s);
  const sw = g.saga.timeline.swarm;
  const full = Object.fromEntries(JSON.parse(readFileSync(resolve(root, 'configs/battle.json'), 'utf8')).ships.map((x) => [x.id, Number(x.hull)]));
  sw.ships.forEach((w, i) => {
    w.kind = kinds[i];
    w.hull = (full[kinds[i]] * hull).toFixed(6);
  });
  sw.intel = (rank * RANK + 1).toFixed(6);
  sw.concern = '4000.000000';
  sw.made = '130000.000000';
  sw.made_full = '170000.000000';
  g.run.resources.credits = credits.toFixed(6);
  g.saga.timeline.invested = { rationalist: '900.000000' };
  if (seed) g.seed = String(seed);
  return JSON.stringify(g);
};
/** The wave a day after `s`, as the engine summarizes it. */
const fought = (s) => {
  const v = JSON.parse(m.view(m.advance(s, 1)));
  return v.swarm?.battle.summaries.at(-1) ?? v.saga.last_end.battle_summaries.at(-1);
};
const mix = (n, types) => Array.from({ length: n }, (_, i) => types[i % types.length]);
const cases = [
  { name: 'picture', state: eve({ kinds: mix(8, ['picket', 'cutter', 'ranger', 'tender', 'picket']), rank: 4, rows: ['lava_tube_vaults', 'earth_grid_expansion_tech', 'momentum_tether_tech', 'hornet_yards', 'space_launch'], credits: 72700 }) },
  { name: 'few', state: eve({ kinds: mix(4, ['cutter', 'hornet']), credits: 200 }) },
  { name: 'won', state: eve({ kinds: mix(24, ['cutter', 'hornet', 'tender', 'ranger']) }) },
];
// A loss while ahead: fleets a little over even, until one loses.
search: for (let n = 7; n <= 12; n++) {
  for (const types of [['picket'], ['ranger'], ['cutter'], ['tender'], ['hornet'], ['picket', 'ranger'], ['cutter', 'tender'], ['cutter', 'hornet', 'tender', 'ranger']]) {
    for (let seed = 1; seed <= 4; seed++) {
      const state = eve({ kinds: mix(n, types), seed });
      const s = fought(state);
      if (s.outcome === 'lost' && s.why === 'chance' && s.earth.total > s.swarm.total) {
        cases.splice(2, 0, { name: 'ahead', state });
        break search;
      }
    }
  }
}

// ---- the page ----
let failed = false;
const check = (name, ok, note = '') => {
  if (!ok) failed = true;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note ? `: ${note}` : ''}`);
};
check('a loss while ahead was found', cases.some((c) => c.name === 'ahead'));
const url = pageUrl('check528');
const b = await launch({ width: 1600, height: 1000, profileRoot: resolve(out, 'profile') });
const { evaluate, send } = b;
const d = driver(b, { url, settle: 700 });
const size = (width) => send('Emulation.setDeviceMetricsOverride', { width, height: 1000, deviceScaleFactor: 1, mobile: false });
const shot = async (name) => {
  await capture(b, resolve(shots, `${name}.png`));
  console.log(`shot ${name}`);
};
/** What the summary shows, and whether anything in it is cut off or runs past its box. */
const read = () => evaluate(`(() => {
  const el = document.querySelector('[data-testid="battle-ending"]');
  const t = (sel) => el.querySelector(sel)?.textContent.trim() ?? null;
  const n = (x) => Number(x.replace(/,/g, '').replace('−', '-'));
  const side = (id) => ({
    rows: [...el.querySelectorAll('.bsum-' + id + ' [data-row]')].map((r) => [r.querySelector('.bsum-line > span').textContent, n(r.querySelector('.bsum-val').textContent)]),
    total: n(el.querySelector('.bsum-' + id + ' .bsum-total .bsum-val').textContent),
    big: n(el.querySelector('.bsum-big-' + id).textContent),
  });
  return { all: el.innerText, head: t('.space-result-head'), looked: t('[data-testid="battle-summary-looked"]'), why: t('[data-testid="battle-summary-why"]'),
    helps: [...el.querySelectorAll('.bsum-helps li')].map((x) => x.textContent), short: t('.bsum-short'), unspent: t('[data-testid="battle-summary-unspent"]'),
    earth: side('earth'), swarm: side('swarm'), folded: el.querySelector('details.bsum-built')?.open === false,
    matchup: !!document.querySelector('[data-testid="battle-matchup"]'), waves: document.querySelector('[data-testid="battle-waves"]')?.innerText.replace(/\\s+/g, ' ') ?? null,
    result: !!document.querySelector('[data-testid="battle-fingerprint"]'),
    cut: [...el.querySelectorAll('*')].filter((x) => x.scrollWidth > x.clientWidth + 1 && x.clientWidth > 0 && getComputedStyle(x).display !== 'inline').map((x) => x.className || x.tagName),
    box: (() => { const r = el.getBoundingClientRect(); return [r.top, r.bottom, r.left, r.right].map(Math.round).concat(innerWidth, innerHeight); })() };
})()`);

try {
  await d.load();
  for (const c of cases) {
    writeFileSync(served, JSON.stringify({ ...source, state: c.state, actions: [] }));
    const want = fought(c.state);
    await size(1600);
    await d.cheats();
    await d.namedCheckpoint('mid_act2');
    if (c.name === 'few') {
      // As a player opens it: the same game, without ?dev.
      await evaluate(`location.href = ${JSON.stringify(process.env.HH_URL)}`);
      await sleep(2500);
      await d.waitFor(`!!window.hhDebug && !!document.querySelector('.nav-tile')`, 'the page without ?dev', 15000);
    }
    for (let i = 0; i < 6 && !(await d.exists('[data-testid="arrival-battle"]')); i++) {
      await d.clearModals({ until: () => d.exists('[data-testid="arrival-battle"]') });
      await evaluate('window.hhDebug.jump(1)');
      await sleep(900);
    }
    await d.waitFor(`!!document.querySelector('[data-testid="arrival-battle"]')`, `${c.name}: the battle`, 15000);
    await d.waitFor(`!!document.querySelector('[data-testid="battle-skip"]')`, `${c.name}: Skip`, 15000).catch(() => {});
    if (await d.exists('[data-testid="battle-skip"]')) await d.click('[data-testid="battle-skip"]');
    await d.waitFor(`!!document.querySelector('[data-testid="battle-ending"] [data-testid="battle-summary"]')`, `${c.name}: the summary`, 90000);
    for (const w of [1600, 1280]) {
      await size(w);
      await sleep(600);
      const r = await read();
      const at = `${c.name} at ${w}`;
      for (const id of ['earth', 'swarm']) {
        const sum = r[id].rows.reduce((a, x) => a + x[1], 0);
        check(`${at}: ${id}'s column adds up`, sum === r[id].total && r[id].total === r[id].big && r[id].total === want[id].total, JSON.stringify(r[id]));
      }
      check(`${at}: nothing cut off`, r.cut.length === 0, r.cut.join(', '));
      check(`${at}: on the page`, r.box[0] >= 0 && r.box[1] <= r.box[5] && r.box[2] >= 0 && r.box[3] <= r.box[4], r.box.join(' '));
      check(`${at}: no fixed row, no Strength card`, !/own strength|wave strength/i.test(r.all) && !r.matchup);
      check(`${at}: the result code only with ?dev`, r.result === (c.name !== 'few'));
      check(`${at}: waves to come`, /\b2\b/.test(r.waves ?? ''), r.waves ?? '');
      check(`${at}: folded`, r.folded);
      if (want.outcome === 'won') check(`${at}: no Why, no What would help`, !r.why && !r.helps.length && !r.unspent);
      else check(`${at}: a reason and what would help`, !!r.why && r.helps.length > 0, `${want.why}: ${r.why} | ${r.short} | ${r.helps.join(' / ')} | ${r.unspent}`);
      if (w === 1600) console.log(r.all.replace(/\n+/g, '\n'));
      await shot(`${c.name}-${w}`);
    }
    if (c.name === 'few') await d.load();
    if (c.name === 'picture') {
      await evaluate(`document.querySelector('details.bsum-built').open = true`);
      await sleep(300);
      await shot('picture-1280-open');
      await size(1600);
      // On to the next timeline: what the ideology's record says, in both places.
      const s2 = JSON.parse(m.view(m.advance(c.state, 1)));
      const axis = s2.saga.records.axes.find((a) => Number(a.cross_factor) < 1);
      const cut = `${Math.round((1 - Number(axis.cross_factor)) * 100)}% less`;
      await d.click('[data-testid="battle-ending"] [data-testid="arrival-continue"]');
      const at = async () => d.exists('[data-testid="timeline-summary"]');
      await d.clearModals({ until: at });
      await d.waitFor(`!!document.querySelector('[data-testid="timeline-summary"]')`, 'the timeline summary', 30000);
      const line = (await evaluate(`[...document.querySelectorAll('[data-testid="timeline-summary-records"] li')].map((x) => x.textContent).find((x) => x.includes('Funding')) ?? ''`)).trim();
      check(`the timeline summary: rank ${axis.rank}, factor ${axis.cross_factor}`, line.includes(cut), line);
      await shot('timeline-summary');
      await d.clearModals();
      await d.panel('timeline');
      const passes = (await evaluate(`document.querySelector('[data-testid="tl-passes"]')?.innerText ?? ''`)).split('\n').find((x) => x.includes('lowers')) ?? '';
      check('the Timeline view says the same', passes.includes(cut), passes);
      await shot('timeline-view');
      await d.closeTakeover('timeline');
      await size(1280);
      await d.panel('retirement');
      const page = await evaluate(`document.querySelector('[data-panel="retirement"]').innerText`);
      check('the Retirement panel too', page.includes(cut), page.split('\n').find((x) => x.includes(' less')) ?? '');
      await shot('retirement-1280');
    }
  }
} catch (e) {
  failed = true;
  console.log(`FAIL ${e.stack}`);
  await shot('error').catch(() => {});
} finally {
  await b.close();
  writeFileSync(served, readFileSync(resolve(root, 'web/public/checkpoints/mid_act2.json')));
}
console.log(failed ? 'RESULT: FAIL' : 'RESULT: ok');
process.exit(failed ? 1 : 0);
