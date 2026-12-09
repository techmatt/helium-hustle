# 305: sim speed (program careers and the generalist)

Exact speed-ups only: every read below gives the same output, to the last digit, before and
after, and wasm still matches native. `RULES_REVISION` (110), the golden fingerprint and the
sim pins are unchanged. Base is main at d2d9fe5; times are wall seconds on this box, base and
new run interleaved on the same seeds (`bench.py`, `final.sh`), upper bounds.

## Before and after

| Read (one thread unless named) | Base | New | Speed-up |
|---|---|---|---|
| Program career: `handsfree --seed 1 --timelines 3` (3 rounds) | 12.46 s | 6.76 s | 1.84× |
| Generalist career: the same `--reference` (3 rounds) | 26.95 s | 14.13 s | 1.91× |
| 296's batch, programs: `--seeds 1-6 --timelines 8 --threads 3` (2 rounds) | 73.7 s | 40.1 s | 1.84× |
| 296's batch, `--reference`, the same (2 rounds) | 153.7 s | 76.3 s | 2.02× |
| Arrival battle: 1,000 ships, rank 25, 16 seeds (`fleets1000.json`, 3 rounds) | 3.58 s | 3.02 s | 1.19× |
| `timelines --seed 4031 --timelines 3` (the skilled player, 3 rounds) | 27.04 s | 14.52 s | 1.86× |
| Browser at 200×, `everything` (main thread busy, ms a wall second; 2-5 rounds) | 103-109 | 96-101 | ~1.07× |
| Browser at 200×, a new game (the same) | 63 | 58-62 | ~1.05× |
| `hh-sim speed`, plain advance (golden game) | 41,058 ticks/s | 60,403 | 1.47× |
| `hh-sim speed`, scripted (a view a tick) | 1,192 ticks/s | 1,480 | 1.24× |

Means of the rounds, read 10:51-11:08pm on a quiet box (`final.sh`). Every pair's output is
identical (`bench.py`'s hash of stdout with timing words masked: 32 of 32); the browser
holds 199 days a second on both. The browser rows compare cost only, not state: the page
runs the same engine, whose wasm output matches native (`wasmcmp.py`). Their base and new
rounds were read back to back at the second commit (7329bb4); two more on the final build at
11:19pm read within those (96-99 and 58-59).
The 3× goal is not met: see *Why not 3×*.

## Why not 3×

The last nine changes (after the 9:47pm read, each exact) moved the program career from
1.83× to 1.84× and the generalist from 1.77× to 1.91×: most were in the agent's view.
Profiles of the final build (10:27pm, 11:31pm) are flat: in the program career no function
holds more than 4% of self time, and the largest share, ~30% in `memcmp`, is string-keyed
map lookups spread over ~50 call sites at 0.3-1.7% each; in the generalist no view section
is over 6%, and its views' other big part, `peek`, is the same flat tick. Another 1.6×
needs the state's string keys replaced by indexes (*What is left*), work of days that
touches most modules. The hunt stopped at 11:35pm, about 3 hours before the time limit,
rather than add many small caches that are hard to keep right for 1-2% each (the prompt's
rule against code hard to keep right for a small gain).

## Where the time went, and goes

Base, from a timer split (instrumentation since removed; `out/`):

- **Program career** (60,535 ticks): ~85% plain ticks (clamp 1.8 s, the economy's resolve
  1.7 s, programs 1.3 s, Cortex promote 0.75 s, achievements 0.7 s), the watcher's
  achievement read every tick ~1 s, views 0.4 s. Programs already parse once (each line's op is
  stored parsed); a program step is ~5 µs, all program steps ~10% of the career.
- **Generalist** (58,639 ticks, 6,962 looks): plain ticks 11 s, views 13 s (16,571 views at
  ~800 µs, 2.4 a look: one more after each action), its decisions the rest.

New, from a stack sampler (`sampler_main.rs.txt`; 1 ms samples, inline-resolved):

- **Program career:** ~88% plain ticks, flat: the economy's stages 19%, the clamp 17%
  (projects' excess 6%), modifiers 10%, program steps 10%, production 7%, the timeline's day
  7%, achievements 5%, events 4.5%, scouts 4%. About 30% of all samples are `memcmp`, string
  compares inside `BTreeMap<String, _>` lookups, spread over hundreds of call sites.
- **Generalist** (final build, 11:31pm): plain days 42%; views 47% (the look's first view
  19%, the rebuilds after its actions 28%; inside them the day on a copy, `peek`, 13%,
  buildings 6%, Earth Tech 4%, Cortex 4%, projects 3.5%, commands 3.5%, research 3%);
  decisions and watchers the rest. No view section is over 6%.
- **Arrival battle:** target picks ~45%, the nearest-foe search ~30%, the grid's build 4%.
- **Browser:** the wake's view call and Preact's redraw; the engine is a small share.

## What changed (all exact)

**Views compute what is read.** A view remembers each modifier's value while it is built
(`ViewMemo`: it holds its state borrowed, so nothing changes under it); more fields no sim
player reads are `Shown` (Cortex loadouts and remove reasons, projects' actual and excess
rates, days to done and starved reason, buildings' sell refusal, program readings' labels,
values and items); a building's or research's affordability reuses the price just worked
out (`buyable_at`) and a theorem's learnability is a yes/no (`can_learn`), with no refusal
text formatted; Earth Tech's unlock names and track rows are found once; the look loop reads
the run number from the state, not a view.

**Lookups found once.** Content keeps an id index per list (`by_id`, with a scan fallback),
and one for Earth Tech rows and parts; the modifier framework resolves each key's Earth Tech
rows, track levers and Cortex terms once; ideology ranks' scores and passives by key; research
command overrides and building cost adds; talent points; battle unit strengths; the economy's
building source names. `state::slot` looks a key up before allocating one.

**Cheaper state copies.** The career log, the saga's history and the chronicle's runs,
samples and pins are `Arc`s, shared by `peek`'s and `apply`'s copies until one changes
(serde's `rc` writes them as before, so saves and the fingerprint are unchanged).

**The tick's own work.** The economy's building pass and the clamp's first read remember each
modifier for the one state they read (`Memo`); the clamp reads each stock's keep once and
reuses it when nothing was taken or sold; projects' excess skips a project none is left for before its unlock check;
Cortex's first unmet setup without building the list, and its fill and promote stop at once
when nothing is unmet; overclock skips the research scan under its base cap; Earth Tech's
growth and `held` check the cheap condition first; achievements check the window before the
standing, walk content without a list each day, and each row's entries are found once;
completed projects' live rewards come from the book's completions, not a scan of every
project.

**The sim's watchers** (hh-sim, read every tick to the arrival): the Earth Tech read and the
run snapshot fill buffers in place (the Cortex setup copied only when it changed), the falls
watcher builds no view unless a copy was bought, and the hands-free chronicle, whose report
never shows achievements, skips the per-tick achievement read.

**The battle** (262's grid): the grid keeps each unit's position beside its index, so a
target pick rejects what is out of reach without reading the unit (~100 bytes), and the
nearest-foe search keys from positions kept current as units move.

**Tools.** `handsfree --stop-losing MEAN` (off by default): once the seeds' best possible
mean score is above MEAN, careers still playing stop and those not begun are skipped, each
named in the output, which ends on the bound. A saved Act 2 start was measured, not built:
Act 1 is 3,188 of 60,535 ticks (~6% of a 3-timeline career, ~2% of an 8-timeline batch), and
a cache keyed on exe, config, seed and start would also have to save the watchers' state.

## Tried, not kept

`pow_int` memo (~1%); fat LTO (3.5% for 3× the build time); skipping grid cells wholly out
of reach (<1%: the cost was reading units, not the count); a per-group box for the nearest
ring search (~2%).

## What is left, and at what cost

- **String-keyed state** (~30% of a tick is `memcmp`): resources, buildings and flows as
  indexed arrays with their serialized shape kept. Perhaps 1.3-1.5× on the tick; days of
  work, touching most modules and the save format's code (not its bytes).
- **Lazy view sections** built when an agent first reads them: 10-20% of a generalist, a
  rewrite of every agent's view access.
- **Battle:** the target sort and pair boosts; under 10% each.

## For Matt: faster, but play changes

1. **One view a look for the generalist** (no rebuild after each action): ~1.4× a generalist
   career. It would choose its second and later actions of a look on the view before the
   first; it may try what it can no longer afford. Check: `handsfree --reference` and the
   ladder on fresh seeds, fleet, ratio and credits a run against now.
2. **The generalist's rates without `peek`** (the flow average instead of tomorrow played on
   a copy): ~12-15% of a generalist career. Its rates would lag a day. Check: as 1.
3. **Fewer looks** (a longer least gap between them): about in proportion. It reacts later.

## Remote computers (measurement only)

A program career in wasm (node, `wasmcareer_*`) takes 8.3-8.7 s against 6.7 s native, the
generalist 18.9 s against 15.1 s: ~1.25×, with identical output. A batch of 6 seeds is 6
careers: on an 8-core worker all run at once, ~25 s for 8 program timelines against ~40 s here
on 3 threads (~1.6×, before upload and start-up). A drop-one or ablation sweep (296: ~25 sets ×
6 seeds) fills it: ~8/1.25 = 6.4 native threads against 3 here, 3× with both. **Recommendation:
a later item only for sweeps**, not single reads, which now take under 1.5 min here; worth it
if sim items keep running drop-one sweeps of 50+ careers.

## Files

`bench.py` (interleaved timings and output hashes), `final.sh` (this table's reads),
`wasmcmp.py`, the sampler and the wasm career crate (`.txt`, to copy under `out/` to build;
paths relative to `out/305_sim_speed/`).
