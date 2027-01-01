// 654's browser check, against a `vite preview` (HH_URL), from web/ after `npm run build` (~1 min):
//   HH_URL=http://localhost:<port>/ node ../experiments/results/654_finer_intel_ranks/check.mjs
// The Mid-Act 2 checkpoint with every wave met, at intel ranks 0, 1, 5 and 20 (599's way). Each place a rank shows
// gives the right rank and multiplier, and takes the same room at rank 20 as at 5, one digit: the Space card and its
// bar, the wave labels, the battle ahead, the swarm's card, Busy Skies' bar. Then wave 1 is played at ranks 0, 1 and
// 20 for the battle's Strength card and the summary. Shots: out/654_finer_intel_ranks/shots.
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { mainBefore } from '../../../web/scripts/content.mjs';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const out = resolve(root, 'out/654_finer_intel_ranks');
const shots = resolve(out, 'shots');
mkdirSync(shots, { recursive: true });
const read = (p) => readFileSync(resolve(root, p), 'utf8');
const m = await import(pathToFileURL(resolve(root, 'web/src/wasm/hh_wasm.js')).href);
await m.default({ module_or_path: readFileSync(resolve(root, 'web/src/wasm/hh_wasm_bg.wasm')) });
const source = JSON.parse(read('web/public/checkpoints/mid_act2.json'));
const served = resolve(root, 'web/dist/checkpoints/mid_act2.json');
const base = m.rebase_config(source.state, read('configs/baseline.json'));
const cheat = (s, c) => m.apply(s, JSON.stringify({ type: 'cheat', cheat: c }));
const RANKS = [0, 1, 5, 20];
const INTEL = { 0: 1999, 1: 2000, 5: 10000, 20: 41990 };
const BAR = { 0: '1,999 / 2,000', 1: '2,000 / 4,000', 5: '10K / 12K', 20: '41,990 / 42,000' };
const MULT = { 0: '1.00', 1: '1.05', 5: '1.28', 20: '2.65' };

const stage = (rank, arrival) => {
  let s = cheat(base, { kind: 'warships', count: 30 });
  if (arrival) s = cheat(s, { kind: 'to_arrival' });
  const g = JSON.parse(s);
  g.saga.timeline.swarm.intel = INTEL[rank].toFixed(6);
  if (arrival) g.saga.timeline.swarm.scouts = []; // none to add intel on the day
  const { history } = g.saga;
  const fight = history.flatMap((h) => h.battles)[0];
  for (const h of history) h.battles = [];
  history[0].battles = [1, 2, 3].map((wave) => ({ ...structuredClone(fight), wave }));
  return JSON.stringify(g);
};

let failed = 0;
const check = (name, ok, note = '') => {
  if (!ok) failed++;
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${note ? `: ${note}` : ''}`);
};
const b = await launch({ width: 1600, height: 1000, profileRoot: resolve(out, 'profile') });
const { evaluate, send } = b;
const d = driver(b, { url: pageUrl('check654'), settle: 500 });
const size = (width) => send('Emulation.setDeviceMetricsOverride', { width, height: 1000, deviceScaleFactor: 1, mobile: false });
const inner = (sel) => evaluate(`document.querySelector('${sel}')?.innerText.replace(/\\s+/g, ' ').trim() ?? null`);
const has = (sel) => evaluate(`!!document.querySelector('${sel}')`);
const click = (sel) => evaluate(`document.querySelector('${sel}')?.click()`);
/** An element's box, whether anything in it runs past it, and whether a bar's label fits its bar. */
const box = (sel) =>
  evaluate(`(() => { const e = document.querySelector('${sel}'); const r = e.getBoundingClientRect();
    const labels = [...e.querySelectorAll('.bar-label')].filter((x) => x.offsetWidth);
    return { w: Math.round(r.width), h: Math.round(r.height), fits: e.scrollWidth <= e.clientWidth + 1
      && labels.every((x) => x.scrollWidth <= x.parentElement.clientWidth + 1 && x.getClientRects().length === 1) }; })()`);
const serve = async (state) => {
  writeFileSync(served, JSON.stringify({ ...source, state, actions: [] }));
  await size(1600);
  await d.cheats();
  await d.namedCheckpoint('mid_act2');
};
const label = (r, rank) => (rank ? `${r.n} (${r.own} × ${MULT[rank]} from intel)` : `${r.n}`);
const boxes = {};
const keep = async (place, rank, sel) => {
  const x = await box(sel);
  (boxes[place] ??= {})[rank] = x;
  check(`rank ${rank}: ${place} holds its text`, x.fits, JSON.stringify(x));
};

try {
  const rowsAt = {};
  await d.load();
  for (const rank of RANKS) {
    const state = stage(rank, false);
    const sw = JSON.parse(m.view(state)).swarm;
    check(`rank ${rank}: the view's rank at ${INTEL[rank]} intel`, sw.rank === rank, `${sw.rank}, ×${sw.strength}`);
    const rows = sw.battle.makeup.map((w) => ({ wave: w.wave, n: Math.round(w.strength), own: Math.round(w.base) }));
    rowsAt[rank] = rows;
    await serve(state);
    await d.clearModals();
    await d.panel('space');
    await sleep(400);
    const card = await inner('[data-testid="space-card-matchup"]');
    check(`rank ${rank}: Space's headline`, card.includes(`Wave 1 ≈ ${label(rows[0], rank)}`), card);
    check(`rank ${rank}: Space's sentence`, card.includes(`intel rank ${rank} (×${MULT[rank]} strength)`));
    check(`rank ${rank}: Space's bar`, card.includes(`intel ${BAR[rank]} to rank ${rank + 1}`), card.slice(-60));
    for (const w of [1600, 1280, 1000]) {
      await size(w);
      await sleep(200);
      await keep(`Space's card at ${w}`, rank, '[data-testid="space-card-matchup"]');
      await capture(b, resolve(shots, `space_r${rank}_${w}.png`));
    }
    await size(1600);
    await evaluate(`document.querySelector('[data-testid="space-more-matchup"]').open = true`);
    await sleep(200);
    const more = await inner('[data-testid="space-card-matchup"]');
    check(`rank ${rank}: Space's breakdown`, more.includes(`×${MULT[rank]} strength from intel rank ${rank}`) && more.includes('every ship of the arrival ×1.05 as strong'), more.slice(-700));
    for (const r of rows.slice(1)) check(`rank ${rank}: wave ${r.wave} in the breakdown`, more.includes(`≈ ${label(r, rank)}`));
    await keep('the open breakdown', rank, '[data-testid="space-card-matchup"]');
    await click('[data-testid="space-tab-ahead"]');
    await sleep(300);
    for (const r of rows) {
      const t = await inner(`[data-testid="ahead-wave-${r.wave}"]`);
      check(`rank ${rank}: battle ahead, wave ${r.wave}`, t.includes(`Strength ${label(r, rank)}`), t);
    }
    await d.closeTakeover('space');
    await d.panel('adversaries');
    for (const w of [1600, 1000]) {
      await size(w);
      await sleep(250);
      const adv = await inner('[data-testid="adversary-swarm-intel"]');
      check(`rank ${rank}: the swarm's card at ${w}`, adv.includes(`rank ${rank}: `) && adv.includes(`×${MULT[rank]}`), adv);
      await keep(`the swarm's card at ${w}`, rank, '[data-testid="adversary-swarm"]');
      await capture(b, resolve(shots, `swarm_r${rank}_${w}.png`));
    }
  }
  for (const rank of RANKS) {
    const g = JSON.parse(stage(rank, false));
    const main = mainBefore();
    const done = g.career.completed_quests.filter((q) => !main.includes(q));
    g.career.completed_quests = [...done, ...mainBefore('qearths_armada'), 'qfirst_encounter'].sort();
    await serve(JSON.stringify(g));
    await d.clearModals();
    await sleep(300);
    const t = await inner('[data-testid="quest-intel"]');
    check(`rank ${rank}: Busy Skies' bar`, t === (rank ? `Wave 1 ≈ ${label(rowsAt[rank][0], rank)}` : null), String(t));
    await capture(b, resolve(shots, `quest_r${rank}.png`));
  }
  for (const rank of [0, 1, 20]) {
    await serve(stage(rank, true));
    const battle = () => has('[data-testid="arrival-battle"]');
    for (let i = 0; i < 6 && !(await battle()); i++) {
      await d.clearModals({ until: battle });
      await evaluate('window.hhDebug.jump(1)');
      await sleep(900);
    }
    await d.speed(1); // a paused game holds the battle
    await d.waitFor(`/of \\d+ left/.test(document.querySelector('[data-testid="battle-theirs"]')?.innerText.replace(/\\s+/g, ' ') ?? '')`, 'the wave', 15000);
    const card = await inner('[data-testid="battle-matchup"]');
    check(`played at rank ${rank}: the Strength card`, card.includes(` vs ${label(rowsAt[rank][0], rank)}`), card);
    await capture(b, resolve(shots, `fight_r${rank}.png`));
    await click('[data-testid="battle-skip"]');
    await d.waitFor(`!!document.querySelector('[data-testid="battle-summary"]')`, 'the summary', 15000);
    await sleep(1000);
    const t = await inner('[data-testid="battle-summary"]');
    check(`played at rank ${rank}: the summary`, rank ? t.includes(`Intel rank ${rank}: ×${MULT[rank]}`) : !/[Ii]ntel/.test(t), t.slice(0, 300));
    const row = await evaluate(`[...document.querySelectorAll('[data-testid="battle-summary-swarm"] *')].filter((x) => !x.children.length && /^Intel rank/.test(x.innerText ?? '')).map((x) => Math.round(x.getBoundingClientRect().height))`);
    check(`played at rank ${rank}: the intel row is one line`, row.length === (rank ? 1 : 0) && row.every((h) => h < 30), JSON.stringify(row));
    if (rank) {
      const tips = await evaluate(`[...document.querySelectorAll('[data-testid="battle-summary-swarm"] [data-tip]')].map((x) => x.dataset.tip)`);
      check(`played at rank ${rank}: the row's hover`, tips.some((x) => x.includes(`×${MULT[rank]} as strong`)), tips.join(' | '));
    }
    await keep("the summary's swarm side", rank, '[data-testid="battle-summary-swarm"]');
    await capture(b, resolve(shots, `summary_r${rank}.png`));
  }
  for (const [place, at] of Object.entries(boxes)) {
    const one = at[5] ?? at[1];
    check(`${place}: rank 20 takes the room a one-digit rank does`, at[20].w === one.w && at[20].h === one.h, JSON.stringify(at));
  }
  // A wave fought before 654: its strength is no rank's now, so the row keeps its multiplier and names no rank.
  const old = JSON.parse(stage(0, true));
  const fight = old.saga.history[0].battles[0];
  const swarmScale = Number(JSON.parse(read('configs/battle.json')).waves.swarm_scale);
  fight.start.swarm_strength = (swarmScale * 1.14 ** 2).toFixed(6);
  old.saga.timeline.battle.fights = [fight];
  const before = JSON.parse(m.view(JSON.stringify(old))).swarm.battle.summaries[0].swarm;
  check('a wave fought before 654 keeps its multiplier', before.intel_rank === null && Number(before.swarm_strength).toFixed(2) === '1.30', `rank ${before.intel_rank}, ×${before.swarm_strength}`);
  check('no page errors', (b.errors ?? []).length === 0, JSON.stringify(b.errors ?? []));
} catch (e) {
  failed++;
  console.log(`FAIL ${e.stack}`);
  await capture(b, resolve(shots, 'error.png')).catch(() => {});
} finally {
  writeFileSync(served, JSON.stringify(source));
  await b.close?.();
}
console.log(failed ? `${failed} FAILED` : 'all ok');
process.exit(failed ? 1 : 0);
