// 599's browser check, against a `vite preview` (HH_URL), from web/ after `npm run build` (~1 min; HH_PART=space, quest or fight for one part):
//   HH_URL=http://localhost:<port>/ node ../experiments/results/599_intel_one_multiplier/check.mjs
// States come from the Mid-Act 2 checkpoint through the page's own wasm (555's way): every wave met, at intel
// ranks 0, 1, 2 and 4. Each must give wave 1 as 100, 114, 130 and 169 with the label, waves 2 and 3 with their
// own base, and the same ships; the label whole at a wide and a narrow width. Then wave 1 is played at ranks 0
// and 4: the same units on the field, and the summary's one multiplier. Busy Skies' bar says it too. Shots: out/<item>/shots.
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const out = resolve(root, 'out/599_intel_one_multiplier');
const shots = resolve(out, 'shots');
mkdirSync(shots, { recursive: true });
const read = (p) => readFileSync(resolve(root, p), 'utf8');
const m = await import(pathToFileURL(resolve(root, 'web/src/wasm/hh_wasm.js')).href);
await m.default({ module_or_path: readFileSync(resolve(root, 'web/src/wasm/hh_wasm_bg.wasm')) });
const source = JSON.parse(read('web/public/checkpoints/mid_act2.json'));
const served = resolve(root, 'web/dist/checkpoints/mid_act2.json');
const base = m.rebase_config(source.state, read('configs/baseline.json'));
const cfg = JSON.parse(base).config.modules.scouts.params;
const cheat = (s, c) => m.apply(s, JSON.stringify({ type: 'cheat', cheat: c }));

const stage = (rank, arrival) => {
  let s = cheat(base, { kind: 'warships', count: 30 });
  if (arrival) s = cheat(s, { kind: 'to_arrival' });
  const g = JSON.parse(s);
  g.saga.timeline.swarm.intel = (rank * Number(cfg.intel_per_rank) + 1).toFixed(6);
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
const d = driver(b, { url: pageUrl('check599'), settle: 500 });
const size = (width) => send('Emulation.setDeviceMetricsOverride', { width, height: 1000, deviceScaleFactor: 1, mobile: false });
const inner = (sel) => evaluate(`document.querySelector('${sel}')?.innerText.replace(/\\s+/g, ' ').trim() ?? null`);
const has = (sel) => evaluate(`!!document.querySelector('${sel}')`);
const click = (sel) => evaluate(`document.querySelector('${sel}')?.click()`);
/** Every visible label: whole (one line, inside its card), by its box. */
const whole = () =>
  evaluate(`[...document.querySelectorAll('.from-intel')].filter((x) => x.offsetWidth).map((x) => {
    const r = x.getBoundingClientRect(); const c = (x.closest('.space-card, .ahead') ?? document.body).getBoundingClientRect();
    return { text: x.innerText, ok: r.height < 24 && r.left >= c.left && r.right <= c.right };
  })`);
const serve = async (state) => {
  writeFileSync(served, JSON.stringify({ ...source, state, actions: [] }));
  await size(1600);
  await d.cheats();
  await d.namedCheckpoint('mid_act2');
};
const MULT = { 1: '1.14', 2: '1.30', 4: '1.69' };
const WAVE1 = { 0: 100, 1: 114, 2: 130, 4: 169 };
const label = (n, own, rank) => (rank ? `${n} (${own} × ${MULT[rank]} from intel)` : `${n}`);

try {
  await d.load();
  let ships = null;
  for (const rank of ['fight', 'quest'].includes(process.env.HH_PART) ? [] : [0, 1, 2, 4]) {
    const state = stage(rank, false);
    const rows = JSON.parse(m.view(state)).swarm.battle.makeup.map((w) => ({ wave: w.wave, n: Math.round(w.strength), own: Math.round(w.base) }));
    await serve(state);
    await d.clearModals();
    await d.panel('space');
    await sleep(400);
    const head = await inner('[data-testid="space-next-wave-strength"]');
    check(`rank ${rank}: headline`, head === `Wave 1 ≈ ${label(WAVE1[rank], 100, rank)}`, head);
    await evaluate(`document.querySelector('[data-testid="space-more-matchup"]').open = true`);
    await sleep(150);
    const makeup = await evaluate(`[1, 2, 3].map((w) => document.querySelector('[data-testid="wave-makeup-' + w + '"]').innerText.replace(/\\s+/g, ' ').trim())`);
    const list = makeup.map((t) => t.replace(/^Wave.*?(?=\d+ (Drone|Lancer|Monolith))/, ''));
    ships ??= list;
    check(`rank ${rank}: the same ships`, JSON.stringify(list) === JSON.stringify(ships), list.join(' | '));
    for (const r of rows.slice(1)) check(`rank ${rank}: wave ${r.wave} in the breakdown`, makeup[r.wave - 1].includes(`≈ ${label(r.n, r.own, rank)}`), makeup[r.wave - 1]);
    if (rank === 1 || rank === 2) console.log(`     ${await inner('[data-testid="space-card-matchup"]')}`);
    for (const w of [1600, 1280, 1000]) {
      await size(w);
      await sleep(200);
      const got = await whole();
      check(`rank ${rank}: labels whole at ${w}`, got.length === (rank ? 3 : 0) && got.every((x) => x.ok), JSON.stringify(got.filter((x) => !x.ok)));
      if (w !== 1280) await capture(b, resolve(shots, `space_r${rank}_${w}.png`));
    }
    await click('[data-testid="space-tab-ahead"]');
    await sleep(300);
    for (const r of rows) {
      const t = await inner(`[data-testid="ahead-wave-${r.wave}"]`);
      check(`rank ${rank}: battle ahead, wave ${r.wave}`, t.includes(`Strength ${label(r.n, r.own, rank)}`), t);
    }
    await capture(b, resolve(shots, `ahead_r${rank}.png`));
    await size(1600);
    await d.closeTakeover('space');
    await d.panel('adversaries');
    await sleep(200);
    const adv = await inner('[data-testid="adversary-swarm-intel"]');
    check(`rank ${rank}: Adversaries`, adv?.includes(`×${MULT[rank] ?? '1.00'}`), adv);
  }
  for (const rank of ['space', 'fight'].includes(process.env.HH_PART) ? [] : [0, 2]) {
    const g = JSON.parse(stage(rank, false));
    const later = ['qearths_armada', 'qbase_runs_itself', 'qfirst_encounter'];
    g.career.completed_quests = g.career.completed_quests.filter((q) => !later.includes(q));
    await serve(JSON.stringify(g));
    await d.clearModals();
    await sleep(300);
    const t = await inner('[data-testid="quest-intel"]');
    check(`rank ${rank}: Busy Skies' bar`, t === (rank ? `Wave 1 ≈ ${label(WAVE1[rank], 100, rank)}` : null), String(t));
    await capture(b, resolve(shots, `quest_r${rank}.png`));
  }
  const units = {};
  for (const rank of ['space', 'quest'].includes(process.env.HH_PART) ? [] : [0, 4]) {
    await serve(stage(rank, true));
    const battle = () => has('[data-testid="arrival-battle"]');
    for (let i = 0; i < 6 && !(await battle()); i++) {
      await d.clearModals({ until: battle });
      await evaluate('window.hhDebug.jump(1)');
      await sleep(900);
    }
    await d.speed(1); // a paused game holds the battle
    await d.waitFor(`/of \\d+ left/.test(document.querySelector('[data-testid="battle-theirs"]')?.innerText.replace(/\\s+/g, ' ') ?? '')`, 'the wave', 15000);
    units[rank] = (await inner('[data-testid="battle-theirs"]')).match(/of (\d+) left/)[1];
    const card = await inner('[data-testid="battle-matchup"]');
    check(`played at rank ${rank}: the Strength card`, card.includes(` vs ${label(WAVE1[rank], 100, rank)}`), card);
    await capture(b, resolve(shots, `fight_r${rank}.png`));
    await click('[data-testid="battle-skip"]');
    await d.waitFor(`!!document.querySelector('[data-testid="battle-summary"]')`, 'the summary', 15000);
    await sleep(1000);
    const t = await inner('[data-testid="battle-summary"]');
    check(`played at rank ${rank}: the summary`, rank ? t.includes('Intel rank 4: ×1.69') && !/extra/.test(t) : !/[Ii]ntel/.test(t), t.slice(0, 260));
    await capture(b, resolve(shots, `summary_r${rank}.png`));
  }
  check('a played wave has the same units at ranks 0 and 4', units[0] === units[4], `${units[0]} and ${units[4]}`);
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
