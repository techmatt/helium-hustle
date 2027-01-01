// 650's browser checks, against a `vite preview` of this tree's build (from the repo root), a part a browser:
//
//   HH_URL=http://localhost:PORT/ node experiments/results/650_demand_charts_retirement_page_atlas_portrait/check.mjs <part>
//
//   charts  Launch Pads' demand charts: the bands at the labels' cutoffs, both lines against the engine day by day,
//           a Promote's and a launch's day, the scale past 100%, the printed range, the hover
//   retire  the Retirement page's promises against the run summary and the run that begins, in four cases
//           (raises nothing, raises both, cut short by the arrival, on its eve); What carries over's bullets
//   atlas   his portrait on his card and his system card; Market Awareness's card
// Each at 1280 and 2560, in both themes, where looks matter. Screenshots go to out/.
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, q, sleep } from '../../../web/scripts/cdp.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const PART = process.argv[2];
const out = resolve(root, 'out/650_demand_charts_retirement_page_atlas_portrait/check');
mkdirSync(out, { recursive: true });
let failed = false;
const check = (name, ok, note = '') => {
  if (!ok) failed = true;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note === '' ? '' : `: ${typeof note === 'string' ? note : JSON.stringify(note)}`}`);
};
const b = await launch({ width: 1280, height: 1000, emulate: true, profileRoot: resolve(out, `profile-${PART}`), portBase: { charts: 9300, retire: 9800, atlas: 10300 }[PART] });
const { evaluate } = b;
const d = driver(b, { url: pageUrl('check650'), readyMs: 30000 });
const shot = (name) => capture(b, resolve(out, `${name}.png`));
const size = (w, h) => b.send('Emulation.setDeviceMetricsOverride', { width: w, height: h, deviceScaleFactor: 1, mobile: false });
const text = (sel) => evaluate(`document.querySelector(${q(sel)})?.innerText.trim() ?? null`);
const tipAt = async (sel) => {
  await d.hover(sel);
  return evaluate(`(() => { const c = document.querySelector('#help-card'); return c && getComputedStyle(c).visibility !== 'hidden' ? c.innerText.trim() : null; })()`);
};
/** `look(tag)` at both widths in both themes. */
const everywhere = async (look) => {
  for (const theme of ['light', 'dark'])
    for (const [w, h] of [[1280, 1000], [2560, 1330]]) {
      await size(w, h);
      await evaluate(`document.documentElement.dataset.theme = '${theme}'`);
      await sleep(300);
      await look(`${theme}_${w}`);
    }
  await size(1280, 1000);
};
const H = 45;
const PAD = 3;
const near = (a, b, by = 0.02) => Math.abs(a - b) <= by;

/** Each chart as drawn: its lines' points, its bands, its range, and its size on the page. */
const charts = () =>
  evaluate(`Object.fromEntries([...document.querySelectorAll('[data-demand-chart]')].map((e) => {
    const pts = (s) => e.querySelector(s).getAttribute('points').split(' ').map((p) => p.split(',').map(Number));
    const box = e.querySelector('svg').getBoundingClientRect();
    return [e.dataset.demandChart, {
      top: Number(e.dataset.top), line: pts('.spark-line'), level: pts('.spark-level'), range: e.querySelector('.demand-range').textContent, size: [box.width, box.height],
      bands: [...e.querySelectorAll('.spark-band')].map((r) => { const s = getComputedStyle(r); return { tier: r.dataset.band, y: Number(r.getAttribute('y')), h: Number(r.getAttribute('height')), fill: s.fill, alpha: Number(s.fillOpacity) }; }),
      rest: !!e.querySelector('.spark-rest'),
    }];
  }))`);
const markets = () => d.view(`Object.fromEntries(v.markets.map((m) => [m.good, { demand: Number(m.demand), level: Number(m.parts.level), chart: m.chart }]))`);
const GOODS = ['he3', 'titanium', 'circuits', 'propellant'];

const aware = async () => {
  await d.load();
  await d.namedCheckpoint('mid_act2');
  await d.clearModals();
  await d.editSave(`(g) => {
    g.run.programs.forEach((p) => { p.processors = 0; });
    if (!g.run.research.includes('market_awareness')) g.run.research = [...g.run.research, 'market_awareness'].sort();
    if (!g.run.research.includes('trade_promotion')) g.run.research = [...g.run.research, 'trade_promotion'].sort();
    g.run.demand_history = {};
    g.run.level_history = {};
  }`);
};

const parts = {
  async charts() {
    await aware();
    await d.panel('launch_pads');
    const seen = [await markets()];
    const drawnAs = async (tag) => {
      const c = await charts();
      const want = seen.slice(-60);
      const over = want.some((x) => GOODS.some((g) => x[g].demand > 1 || x[g].level > 1));
      const top = over ? 1.25 : 1;
      const Y = (x) => H - PAD - (x / top) * (H - 2 * PAD);
      for (const g of GOODS) {
        const x = c[g];
        check(`${tag}: ${g}'s chart ends at ${top * 100}%`, x.top === top);
        for (const [key, line] of [['demand', x.line], ['level', x.level]])
          check(`${tag}: ${g}'s ${key} is the engine's, ${want.length} days`, line.length === want.length && want.every((w, i) => near(line[i][1], Y(w[g][key]))));
        const cut = { LOW: [0, 0.25], MEDIUM: [0.25, 0.5], HIGH: [0.5, 0.75], 'VERY HIGH': [0.75, top] };
        check(
          `${tag}: ${g}'s bands stand at the cutoffs`,
          x.bands.length === 4 && x.bands.every((r) => near(r.y + r.h, r.tier === 'LOW' ? H : Y(cut[r.tier][0])) && near(r.y, r.tier === 'VERY HIGH' ? 0 : Y(cut[r.tier][1]))),
        );
        const all = want.map((w) => w[g].demand * 100);
        const [lo, hi] = [Math.min(...all), Math.max(...all)].map((x) => Math.floor(x + 1e-6));
        check(`${tag}: ${g}'s range`, x.range === (lo === hi ? `${lo}%` : `${lo}–${hi}%`), x.range);
      }
      return c;
    };
    const day = async () => {
      await d.jump(1);
      await d.clearModals();
      seen.push(await markets());
    };
    for (let i = 0; i < 6; i++) await day();
    await d.panel('launch_pads');
    await drawnAs('a young run');
    // A day with Promotes, then one with a launch, by the page's own actions.
    await d.editSave(`(g) => {
      g.run.resources.credits = '100000.000000';
      g.run.resources.energy = '900.000000';
      g.run.resources.propellant = '200.000000';
      g.run.buildings.battery = { owned: 60, active: 60, bonus: 0, free: 60, unpaid: 0 };
      g.run.buildings.launch_pad = { owned: 1, active: 1, bonus: 0, free: 1, unpaid: 0 };
      g.run.pads = [{ good: 'he3', paused: true, cargo: '100.000000', cooldown: 0 }];
      Object.assign(g.run.programs[0], { entries: [{ op: 'command', command: 'promote', target: 'titanium', count: 9 }], processors: 3, entry: 0, step: 0 });
    }`);
    const before = await markets();
    await day();
    await d.panel('launch_pads');
    let c = await drawnAs('after a day of Promotes');
    const step = (line) => line.at(-1)[1] - line.at(-2)[1];
    check("titanium's paler line steps up with the Promotes", step(c.titanium.level) < 0, { from: before.titanium.level, to: seen.at(-1).titanium.level });
    await d.click('[data-testid="launch-0"]');
    await sleep(300);
    seen[seen.length - 1] = await markets();
    await d.panel('launch_pads');
    c = await drawnAs('after a launch');
    check("he3's paler line steps down with the launch", step(c.he3.level) > 0, { from: seen.at(-2).he3.level, to: seen.at(-1).he3.level });
    const tip = await tipAt('[data-demand-chart="he3"]');
    check('the hover says when, and what the paler line is', /demand was highest .* and lowest .*\n.*The paler line is the demand level/.test(tip), tip);
    // A long run: the charts full.
    await d.editSave(`(g) => { g.run.programs.forEach((p) => { p.processors = 0; }); g.run.pads.forEach((p) => { p.paused = true; }); }`);
    for (let i = 0; i < 62; i++) await day();
    await d.panel('launch_pads');
    await drawnAs('70 days on');
    const look = (name) =>
      everywhere(async (tag) => {
        const r = await evaluate(`(() => {
          const table = document.querySelector('.pay-table');
          const wrap = table.parentElement;
          table.scrollIntoView({ block: 'end' });
          const probe = document.createElement('span');
          document.body.append(probe);
          const token = (v) => { probe.style.color = v; return getComputedStyle(probe).color; };
          const t = { LOW: token('var(--neg)'), HIGH: token('var(--demand-high)'), 'VERY HIGH': token('var(--demand-top)') };
          probe.remove();
          return { t, wrap: Math.round(wrap.clientWidth), over: [table.scrollWidth - wrap.clientWidth, document.documentElement.scrollWidth - innerWidth] };
        })()`);
        const x = (await charts()).he3;
        const by = Object.fromEntries(x.bands.map((b) => [b.tier, b]));
        check(`${name} ${tag}: the bands wear the labels' colors`, by.LOW.fill === r.t.LOW && by.MEDIUM.fill === 'none' && by.HIGH.fill === r.t.HIGH && by['VERY HIGH'].fill === r.t['VERY HIGH'] && by['VERY HIGH'].alpha > by.HIGH.alpha);
        check(`${name} ${tag}: the table fits, its charts ${x.size.join(' × ')}`, r.over.every((o) => o <= 0) && (tag.endsWith('1280') || (x.size[0] === 200 && x.size[1] === 45)), r);
        await shot(`charts_${name}_${tag}`);
      });
    await look('plain');
    // One good past 100%: every chart to the ceiling.
    await d.editSave(`(g) => {
      const x = g.run.demand_history.titanium;
      for (let i = 20; i < 34; i++) x[i] = (1 + 0.24 * Math.sin((i - 20) / 4.2)).toFixed(6);
      const l = g.run.level_history.he3;
      for (let i = 30; i < l.length; i++) l[i] = (Number(l[i]) * (1 + 0.3 * Math.sin((i - 30) / 9))).toFixed(6);
      g.run.waves.landed = 1;
      g.run.markets.circuits.speculators = '90.000000';
    }`);
    await d.panel('launch_pads');
    c = await charts();
    check('one good past 100% stretches every chart to 125%', GOODS.every((g) => c[g].top === 1.25), GOODS.map((g) => c[g].top));
    check('  its line over the others, the cutoffs moved with it', near(c.he3.bands[3].y + c.he3.bands[3].h, H - PAD - (0.75 / 1.25) * (H - 2 * PAD)));
    await look('over');
    // A game from before the level was kept: its line starts today, the demand's stays whole.
    await d.editSave(`(g) => { delete g.run.level_history; }`);
    await d.panel('launch_pads');
    c = await charts();
    check('a game from before it draws the level from today on', GOODS.every((g) => c[g].level.length === 1 && c[g].line.length === 60));
  },

  async retire() {
    const CARRIES = ['Program tabs, even unsaved ones', 'Research kept for good', 'Earth Tech progress', /^Ideology(, faded by retiring, if 5 or more is left| of 5 or more)$/, 'ATLAS, with his countdown and effects', "The alert level and the swarm's intel"];
    const page = async () => ({
      away: await text('[data-testid="away"]'),
      why: await text('[data-testid="gap-research"]'),
      tracks: await evaluate(`Object.fromEntries([...document.querySelectorAll('[data-testid="track-gains"] [data-track]')].map((e) => [e.dataset.track, { gain: Number(e.dataset.gain), text: e.querySelector('dd').innerText }]))`),
      rows: await evaluate(`Object.fromEntries([...document.querySelectorAll('.ret-rows [data-row]')].map((e) => [e.dataset.row, e.querySelector('dd').innerText.trim()]))`),
      carries: await evaluate(`[...document.querySelectorAll('[data-testid="carries-over"] li')].map((e) => e.textContent)`),
      body: await text('[data-panel="retirement"]'),
    });
    const points = () => d.view(`({ ...v.saga.timeline.earth_tech.tracks })`);
    for (const [name, edit] of [
      ['raises nothing', `(g) => { g.career.best_run_credits = '1100000.000000'; g.career.best_run_days = 4000; g.run.stats.credits_earned = '176000.000000'; g.run.day = 800; }`],
      ['beats the best by too little', `(g) => { g.career.best_run_credits = '110004.000000'; g.career.best_run_days = 100; g.run.stats.credits_earned = '110009.000000'; g.run.day = 900; }`],
      ['raises both', `(g) => { g.career.best_run_credits = '110000.000000'; g.career.best_run_days = 2000; g.run.stats.credits_earned = '480000.000000'; g.run.day = 2600; for (const t of ['industry']) g.saga.timeline.earth_tech.tracks[t] = '166000.000000'; }`],
      ['cut short by the arrival', `(g) => { const t = g.saga.timeline; t.day = t.arrival - 1 - 1000; }`],
      ["on the arrival's eve", `(g) => { const t = g.saga.timeline; t.day = t.arrival - 1; }`],
    ]) {
      await d.load();
      await d.namedCheckpoint('mid_act2');
      await d.clearModals();
      await d.editSave(edit);
      await d.panel('retirement');
      await sleep(300);
      const p = await page();
      console.log(`     ${name}: ${p.away} | ${p.why} | ${JSON.stringify(p.tracks)} | ${JSON.stringify(p.rows)}`);
      await everywhere(async (tag) => {
        const wide = await evaluate(`(() => { const e = document.querySelector('[data-panel="retirement"]'); return [e.scrollWidth - e.clientWidth, document.documentElement.scrollWidth - innerWidth, ...[...e.querySelectorAll('.ret-card')].map((c) => c.scrollWidth - c.clientWidth)]; })()`);
        check(`${name} ${tag}: nothing runs over`, wide.every((x) => x <= 0), wide);
        await evaluate(`document.querySelector('.ret-between').scrollIntoView({ block: 'end' })`);
        await shot(`retire_${name.replace(/\W+/g, '_')}_${tag}`);
      });
      const was = { points: await points(), day: await d.view(`v.saga.timeline.day`), year: await d.view(`v.saga.year`), stipend: await d.view(`v.career.starting_credits`), boredom: await d.view(`v.career.boredom_resistance`) };
      await d.retire();
      const sum = { away: await text('[data-testid="summary-away"] .num'), stipend: await text('[data-testid="summary-stipend"]'), longest: await text('tr:has([data-testid="summary-longest"]) .num') };
      const now = { points: await points(), day: await d.view(`v.saga.timeline.day`), year: await d.view(`v.saga.year`), stipend: await d.view(`v.career.starting_credits`), boredom: await d.view(`v.career.boredom_resistance`) };
      const gone = now.day - was.day;
      const [y, r] = [Math.floor(gone / 365), gone % 365];
      const time = [y && `${y} year${y === 1 ? '' : 's'}`, r && `${r} day${r === 1 ? '' : 's'}`].filter(Boolean).join(', ');
      check(`${name}: the year and the time away`, p.away === (gone ? `You are back online in ${now.year}, ${time} from now.` : 'You are back online at once, with no time away.'), `${p.away} / ${sum.away}`);
      const gains = Object.fromEntries(Object.keys(now.points).map((t) => [t, Number(now.points[t]) - Number(was.points[t] ?? 0)]).filter(([, x]) => x > 0));
      check(`${name}: each track's gain`, Object.keys(gains).length === Object.keys(p.tracks).length && Object.entries(gains).every(([t, x]) => near(p.tracks[t]?.gain, x, 1e-5)), gains);
      const rises = Number(now.stipend) > Number(was.stipend);
      const said = p.rows['Selene stipend'].split('\n');
      const paid = sum.stipend.split(' Credits')[0].trim();
      check(`${name}: the stipend`, rises ? said.at(-1).includes(`→`) && said.at(-1).includes(` ${paid} `) : said[0].startsWith(paid) && /^This run: .* of the .* that would raise it\.$/.test(said[1]), { said, paid: sum.stipend });
      const longer = Number(now.boredom) < Number(was.boredom);
      const row = Object.entries(p.rows).find(([k]) => /longest run/i.test(k))[1].split('\n');
      check(`${name}: the longest run`, longer ? row.at(-1).startsWith('→') && sum.longest.startsWith(row.at(-1).slice(2)) : /^This run: .* of the .* that would raise it\.$/.test(row[1]), { said: row, summary: sum.longest });
      check(`${name}: What carries over lists only its bullets, in order`, p.carries.every((x) => CARRIES.some((c) => (c instanceof RegExp ? c.test(x) : c === x))) && p.carries[0] === CARRIES[0], p.carries);
      check(`${name}: Peak power plant output, here and in the summary`, p.body.includes('Peak power plant output') && (await text('[data-testid="summary"]')).includes('Peak power plant output'));
      await d.clearModals();
      await d.panel('stats');
      check(`${name}: and in Stats`, (await text('[data-panel="stats"]')).includes('Peak power plant output'));
    }
  },

  async atlas() {
    await d.load();
    await d.cheats();
    await d.namedCheckpoint('mid_act2');
    await d.clearModals();
    await d.grant('land', 400);
    for (let i = 0; i < 7; i++) {
      await d.heldJump(60);
      await d.clearModals();
    }
    await d.editSave(`(g) => { g.run.events.atlas_card = g.run.day; }`);
    await d.clearModals();
    const at = (where) => evaluate(`(() => { const e = document.querySelector(${q(`${where} [data-testid="adv-art-atlas"]`)}); const i = e?.querySelector('img'); return e && { placeholder: 'placeholder' in e.dataset, src: i?.src.slice(-60), drawn: i ? [i.naturalWidth, i.complete, Math.round(i.getBoundingClientRect().width)] : null }; })()`);
    const shown = (x) => !!x && !x.placeholder && /atlas/.test(x.src) && x.drawn[0] === 384 && x.drawn[1] && x.drawn[2] > 0;
    await everywhere(async (tag) => {
      await d.panel('adversaries');
      await sleep(300);
      await evaluate(`document.querySelector('.adv-card:has([data-testid="adv-art-atlas"])').scrollIntoView({ block: 'start' })`);
      const card = await at('.adv-card');
      check(`${tag}: his portrait on his card`, shown(card), card);
      await shot(`atlas_card_${tag}`);
      await evaluate(`(() => { const e = document.querySelector('[data-event="atlas_card"]'); (e.matches('button') ? e : (e.querySelector('button') ?? e)).click(); })()`);
      await sleep(600);
      const system = await at('[data-testid="story-modal"]');
      check(`${tag}: and on his system card`, shown(system), system);
      await shot(`atlas_system_${tag}`);
      await d.clearModals();
    });
    const row = await evaluate(`document.querySelector('.adv-row-icon img[src*="atlas"]')?.getBoundingClientRect().width ?? null`);
    check('and in the left column', row > 0, String(row));
    await d.editSave(`(g) => { g.run.events.speculators_arrive = g.run.day; g.run.research = g.run.research.filter((x) => x !== 'market_awareness'); }`);
    await d.clearModals();
    await d.panel('research');
    await sleep(300);
    const body = await text('[data-panel="research"]');
    check("Market Awareness's card says it shows the charts", /Exact demand shown[\s\S]{0,20}Demand charts shown/.test(body), body.match(/Market Awareness[\s\S]{0,120}/)?.[0]);
    await shot('research_card');
  },
};
try {
  await parts[PART]();
} catch (e) {
  check(`${PART} ran`, false, String(e.stack ?? e));
  await shot(`error_${PART}`).catch(() => {});
}
if (b.errors?.length) check('no page error', false, b.errors);
await b.close?.();
console.log(failed ? 'FAILED' : 'DONE');
process.exit(failed ? 1 : 0);
