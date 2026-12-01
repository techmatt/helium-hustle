# 186: run 3 builds its circuits chain; the Telescope re-sized (rules 61)

## Why run 3 stopped at one Fabricator (rules 60, humanist seed 100, traced)

- **No ice.** An Ice Extractor needs Propellant Synthesis. At a science share of 10 the
  Telescope took every point of science, so run 3 never bought that research. Later,
  Dream's and Fund's research came first, so it waited until about day 700.
- **No regolith.** The level-by-level order bought a Refinery at level 1. Its 5 regolith a
  day plus the Smelters' 2 held regolith at 0, so neither Smelters nor Refineries could be
  bought.
- **The skip dropped the whole building.** When the 2nd Fabricator stalled for 60 days
  waiting on ice, `skip` dropped every Fabricator entry for the rest of run 3.
- **The capstone gate.** Each dropped entry restarted the build-out clock, so with a long
  order the Telescope got no credits until the order ran out.

## The build order (`search/arc.rs` `circuits_chain`, plan field `chain`, run 3 only)

1. **Fabricator by Fabricator up to the target, each level's inputs first.**
   - One Ice Extractor.
   - A Smelter per two Fabricators: at least one, at most the Smelter target.
   - Enough Excavators for the chain's regolith upkeep, even if that is over their own target.
   - Then the rest of every target, level by level, as before.
2. **Its research first.** Propellant Synthesis is forced in whenever the Fabricator target
   is above 0. While that research waits, its science is kept from the Telescope.
3. **A stalled entry is deferred, then dropped alone.** At its first stall it moves to the
   order's end. At its second it is dropped, and the building's later entries stay.
4. **The capstone's stall clock counts real growth only** (`grew_day`).

Run 2 keeps 183's order and skip: putting the plan's research first in run 2 lost rank 5
on 6 of 8 humanist seeds.

## Before and after (search seeds 100-107, medians, `--bank`)

| Axis | Run-3 Fabricators | Run-3 circuits made | Circuits funded | Credits a day | Launch pay |
|---|---|---|---|---|---|
| Humanist | 1 → 3 | 624 → 1,312 | 142 → 877 | 5.8 → 4.8 | 3,374 → 0 |
| Nationalist | 1 → 2 | 620 → 1,014 | 141 → 550 | 5.7 → 4.8 | 3,008 → 0 |
| Rationalist | 1 → 3 | 551 → 1,316 | 128 → 840 | 4.8 → 4.7 | 0 → 0 |

- **"Before"** is rules-60 code with the rules-60 plans (`before_rules60_<axis>.txt`).
- **"After"** is the new build order with the new searched plans (`search_<axis>.md`).
- **Two things changed at once.** The new order with the *old* plans
  (`chain_old_plans_<axis>.txt`) already reaches 2 Fabricators on most seeds, with about
  1,000 circuits made by humanist and rationalist and 650-900 by nationalist. The search
  added the third on two axes.

## The searches (farm)

| Axis | Local best | Plan | Fresh 1100-1107 |
|---|---|---|---|
| Humanist | step 7 | credits share 5 → 10, circuits share 5 → 6, run-2 labs 2 → 3 (run 3's targets unchanged: 4 Fabricators, 3 Refineries, 1 pad) | arc 8/8, run-1 projects 7 of 16 (written `--force`, as in 180 and 185) |
| Nationalist | step 8 | run 3: Refineries 3 → 0, pads 1 → 0, Fabricators 4 → 3, Excavators 5 → 4; Regolith Processing off; credits share 6 → 7 | arc 7/8 |
| Rationalist | step 5 | run 3: pads 1 → 0, Smelters 4 → 3; Regolith Processing off; credits share 5 → 7 | arc 6/8 |

- **The score's normalization stays at the rules-59 costs.** Circuits are still every
  axis's min term: about 0.44-0.70 of 1,250 funded, against at least 0.86 for every other
  resource.
- **Shards.** 26 farm jobs: 745 shards on the main box (native) and 398 on Matt's Work
  laptop (browser, wasm). The laptop joined after the first steps.

## Re-size (`size_3260_3267.txt`; `size.py` here applies the rule to it)

The read: `hh-sim axes --skills skilled --seeds 8 --first-seed 3260 --window 100000 --follow
--last-run 3 --bank`; the fresh read is the same without `--bank`.

The rule is the same as 185's. For each axis, take the 2nd-lowest of 8 seeds' net run-3
funding (paid, less run 2's post-rank-5 tail) and multiply by 0.85. The cost is the least of
the three, rounded to two significant figures.

| Resource | Humanist | Nationalist | Rationalist | Cost (was) |
|---|---|---|---|---|
| Credits | 2,424 → **2,060** | 3,904 | 2,961 | **2,100** (2,900) |
| Titanium | 536 → **456** | 1,189 | 991 | **460** (320) |
| Circuits | 872 | 546 → **464** | 836 | **460** (110) |
| Science | 1,091 → **927** | 1,510 | 1,462 | **930** (1,700) |

Out of the 100k-of-each banked Telescope, run 3 funds:
- 2-4% of the credits;
- 0.5-1.2% of the titanium;
- 0.55-0.88% of the circuits;
- 1.1-1.5% of the science.

## Fresh read (`fresh_3268_3275.txt`, real costs)

| Axis | Telescope done | Run | Run-3 day |
|---|---|---|---|
| Nationalist | 8 of 8 | 3 | 1,197-1,199 |
| Rationalist | 8 of 8 | 3 | 1,125-1,129 |
| Humanist | 6 of 8 | 3 | 1,218-1,231. Seeds 3269 and 3273 ended run 3 at 1,934 of 2,100 credits: their run 2 was the shortest (day 1,470) |

## Rationalist credits

Rationalist run 3 earns a flat ~4.8 credits a day from **Sell Cloud Compute** (5 credits an
execution). It is the author's main-program filler (`compute` knob, on by default). Run
Simulations needs Liquid Cooling, which the plan leaves off, and there are no launches.
The new build order doesn't change the engine.

It does spread it, though. Humanist and Nationalist now also earn ~4.8 a day with no launch
pay: their searched plans drop pads and Refineries, or never ship. Run 3's credits are lower
(6.3k against 7.7-8.2k), and the credits cost fell with them.
