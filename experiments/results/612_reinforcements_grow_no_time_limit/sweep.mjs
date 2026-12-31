// 612's sweeps, through the page's own wasm. Run from the repo root, after `npm run wasm` in web/.
//
//   node experiments/results/612_reinforcements_grow_no_time_limit/sweep.mjs t1
//     Timeline 1's wave 1 on 605's fleets (1 to 40 ships, six mixes, whole and half hulls, intel ranks
//     0, 2 and 5, four seeds), plus fleets of 80 and 150 ships: groups that came, battle seconds, and
//     how often the swarm's total reads below the fleet's.
//   node .../sweep.mjs later <folder of another build's wasm>
//     Every wave as a later timeline fights it (no repeats), on this build and the other one, each with
//     its own configs/battle.json (the other's: battle-other.json in that folder): the fights that part.
//
// Each runs as PARTS processes, every PARTS-th fight each.
import { spawn } from 'node:child_process';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const out = resolve(root, 'out/612_reinforcements_grow_no_time_limit');
mkdirSync(out, { recursive: true });
const PARTS = 5;
const [what, other, partArg] = process.argv.slice(2);
if (!['t1', 'later'].includes(what)) throw new Error('t1, or later <wasm folder>');

const load = async (pkg) => {
  const m = await import(pathToFileURL(resolve(pkg, 'hh_wasm.js')).href);
  await m.default({ module_or_path: readFileSync(resolve(pkg, 'hh_wasm_bg.wasm')) });
  return m;
};
const config = readFileSync(resolve(root, 'configs/baseline.json'), 'utf8');
const battleText = readFileSync(resolve(root, 'configs/battle.json'), 'utf8');
const battle = JSON.parse(battleText);
const full = Object.fromEntries(battle.ships.map((x) => [x.id, Number(battle.classes[x.class].hull) * Number(battle.warships.combat_strength)]));
const RANK = Number(JSON.parse(config).modules.scouts.params.intel_per_rank);
const TPS = battle.ticks_per_second;
const mix = (n, types) => Array.from({ length: n }, (_, i) => types[i % types.length]);
const MIXES = { picket: ['picket'], light: ['tender', 'hornet', 'cutter'], heavy: ['dreadnought', 'ranger', 'carrier'], hornet: ['hornet'], uneven: ['hornet', 'hornet', 'hornet', 'cutter'], aegis: ['aegis', 'dreadnought', 'ranger', 'carrier'] };
const SIZES = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 14, 16, 20, 25, 30, 40];
const BIG = [80, 150];

const cases = [];
if (what === 't1') {
  for (const n of [...SIZES, ...BIG])
    for (const name of Object.keys(MIXES))
      for (const hull of BIG.includes(n) ? [1] : [1, 0.5])
        for (const rank of BIG.includes(n) ? [0] : [0, 2, 5]) for (let seed = 1; seed <= (BIG.includes(n) ? 2 : 4); seed++) cases.push({ n, name, hull, rank, seed });
} else {
  for (const wave of [1, 2, 3])
    for (const n of [1, 3, 6, 10, 16, 25, 40])
      for (const name of Object.keys(MIXES)) for (const hull of [1, 0.5]) for (const swarm of ['7.500000', '11.000000']) for (let seed = 1; seed <= 2; seed++) cases.push({ wave, n, name, hull, swarm, seed });
}

if (partArg !== undefined) {
  const k = Number(partArg);
  const mine = cases.filter((_, i) => i % PARTS === k);
  const m = await load(resolve(root, 'web/src/wasm'));
  const rows = [];
  if (what === 't1') {
    const cheat = (s, c) => m.apply(s, JSON.stringify({ type: 'cheat', cheat: c }));
    const base = m.rebase_config(JSON.parse(readFileSync(resolve(root, 'web/public/checkpoints/act2_start.json'), 'utf8')).state, config);
    const eves = {};
    for (const c of mine) {
      eves[c.n] ??= cheat(cheat(base, { kind: 'warships', count: c.n }), { kind: 'to_arrival' });
      const g = JSON.parse(eves[c.n]);
      const kinds = mix(c.n, MIXES[c.name]);
      const sw = g.saga.timeline.swarm;
      sw.ships = sw.ships.slice(0, c.n);
      sw.ships.forEach((w, i) => {
        w.kind = kinds[i];
        w.hull = (full[kinds[i]] * c.hull).toFixed(6);
      });
      sw.intel = (c.rank * RANK + 1).toFixed(6);
      g.seed = String(c.seed);
      const v = JSON.parse(m.view(m.advance(JSON.stringify(g), 1)));
      const end = v.saga.last_end;
      const s = end.battle_summaries.at(-1);
      const f = end.end.battles.at(-1);
      const row = s.swarm.rows.find((x) => x.key === 'reinforcements')?.points ?? 0;
      rows.push({ ...c, outcome: f.outcome, left: f.ships_left, timeline: end.end.number, groups: f.came_again ?? 0, ticks: f.ticks, earth: s.earth.total, wave: s.swarm.wave_total, swarm: s.swarm.total, ratio: Number(s.ratio),
        adds: row === s.swarm.groups.slice(1).reduce((a, x) => a + x.points, 0) && s.swarm.groups.length === (f.came_again ?? 0) + 1 });
    }
  } else {
    const o = await load(resolve(root, other));
    const theirs = readFileSync(resolve(root, other, 'battle-other.json'), 'utf8');
    const cap = 60000;
    const play = (mod, conf, start) => {
      const s = new mod.BattleSession(conf, JSON.stringify(start));
      s.skip_to(cap);
      const r = JSON.parse(s.result());
      s.free();
      return r;
    };
    for (const c of mine) {
      const ships = mix(c.n, MIXES[c.name]);
      const start = { ships, hull: ships.map((x) => (full[x] * c.hull).toFixed(6)), combat_strength: '1.000000', swarm_strength: c.swarm, seed: c.seed * 7919, wave: c.wave };
      const [a, b] = [play(m, battleText, start), play(o, theirs, start)];
      rows.push({ ...c, outcome: a.outcome, ticks: a.ticks, same: JSON.stringify(a) === JSON.stringify(b) });
    }
  }
  writeFileSync(resolve(out, `${what}-${k}.json`), JSON.stringify(rows));
  process.exit(0);
}

await Promise.all(
  Array.from({ length: PARTS }, (_, k) => new Promise((done, fail) => {
    spawn(process.execPath, [fileURLToPath(import.meta.url), what, other ?? '-', String(k)], { stdio: 'inherit' }).on('exit', (code) => (code === 0 ? done() : fail(new Error(`part ${k} ended ${code}`))));
  })),
);
const rows = Array.from({ length: PARTS }, (_, k) => JSON.parse(readFileSync(resolve(out, `${what}-${k}.json`), 'utf8'))).flat();
const med = (xs) => [...xs].sort((a, b) => a - b)[Math.floor((xs.length - 1) / 2)];
const secs = (t) => (t / TPS).toFixed(0);
if (what === 'later') {
  console.log(`${rows.length} fights: ${rows.filter((r) => !r.same).length} part from the other build; outcomes ${JSON.stringify(rows.reduce((o, r) => ({ ...o, [r.outcome]: (o[r.outcome] ?? 0) + 1 }), {}))}; longest ${secs(Math.max(...rows.map((r) => r.ticks)))} s`);
  for (const r of rows.filter((x) => !x.same).slice(0, 5)) console.log(JSON.stringify(r));
} else {
  const bad = rows.filter((r) => r.outcome !== 'lost' || r.left !== 0 || r.timeline !== 1 || r.ticks >= battle.max_ticks || !r.adds);
  console.log(`${rows.length} fights, ${bad.length} not a fall in timeline 1 with the fleet gone, short of the cap, its row the groups' sum`);
  for (const r of bad.slice(0, 5)) console.log(JSON.stringify(r));
  const below = (xs) => xs.filter((r) => r.swarm < r.earth);
  console.log('| Fleet over the wave | Fights | Groups after the first: median | most | Seconds: median | longest | Swarm total below the fleet |\n|---|---|---|---|---|---|---|');
  const line = (name, x) => console.log(`| ${name} | ${x.length} | ${med(x.map((r) => r.groups))} | ${Math.max(...x.map((r) => r.groups))} | ${secs(med(x.map((r) => r.ticks)))} | ${secs(Math.max(...x.map((r) => r.ticks)))} | ${below(x).length} |`);
  for (const [lo, hi] of [[0, 0.8], [0.8, 1], [1, 1.25], [1.25, 1.5], [1.5, 2], [2, 3], [3, 5], [5, 10], [10, 20], [20, 1e9]]) {
    const x = rows.filter((r) => r.ratio >= lo && r.ratio < hi);
    if (x.length) line(hi === 1e9 ? `${lo} up` : `${lo} to ${hi}`, x);
  }
  line('all', rows);
  const old = rows.filter((r) => !BIG.includes(r.n));
  console.log(`605's fleets alone: ${old.length} fights, the swarm's total below the fleet's in ${below(old).length} (${below(old).filter((r) => r.groups > 0).length} of them after the wave came again); strongest ${Math.max(...old.map((r) => r.ratio)).toFixed(1)} times the wave; with 80 and 150 ships, ${Math.max(...rows.map((r) => r.ratio)).toFixed(1)}`);
  const worst = below(rows).filter((r) => r.groups > 0).sort((a, b) => a.swarm / a.earth - b.swarm / b.earth);
  console.log(`furthest below after coming again: ${worst.slice(0, 3).map((r) => JSON.stringify(r)).join('\n  ')}`);
}
