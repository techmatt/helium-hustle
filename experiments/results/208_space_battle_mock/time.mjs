// 208: how long the pure battle model takes to play a whole battle without the view (Node,
// one thread). Plays each force level on seeds 1..N after a warm-up, and prints the mean
// time per battle, ticks per battle and time per tick, plus the outcomes.
//   node experiments/results/208_space_battle_mock/time.mjs [N]
import { BATTLE_PLACEHOLDER as cfg, DEFAULT_START, playBattle } from '../../../web/src/ui/battleModel.ts';

const n = Number(process.argv[2] ?? 200);
const levels = [
  ['default (3 stations, 5 frigates, x1)', DEFAULT_START],
  ['double (8, 12, x1.25)', { ...DEFAULT_START, stations: 8, frigates: 12, firepower: 1.25 }],
  ['strong (12, 18, x1.5)', { ...DEFAULT_START, stations: 12, frigates: 18, firepower: 1.5 }],
];
for (let seed = 1; seed <= 50; seed++) playBattle(cfg, { ...DEFAULT_START, stations: 12, frigates: 18, firepower: 1.5, seed });
console.log('| forces | outcomes | ticks/battle | ms/battle | us/tick |');
console.log('|---|---|---|---|---|');
for (const [name, start] of levels) {
  const outcomes = {};
  let ticks = 0;
  const t0 = performance.now();
  for (let seed = 1; seed <= n; seed++) {
    const r = playBattle(cfg, { ...start, seed });
    const k = r.outcome === 'won' ? 'won' : `lost w${r.wave}`;
    outcomes[k] = (outcomes[k] ?? 0) + 1;
    ticks += r.ticks;
  }
  const ms = performance.now() - t0;
  const out = Object.entries(outcomes)
    .sort()
    .map(([k, v]) => `${k} ${v}`)
    .join(', ');
  console.log(`| ${name} | ${out} | ${(ticks / n).toFixed(0)} | ${(ms / n).toFixed(2)} | ${((ms * 1000) / ticks).toFixed(1)} |`);
}
