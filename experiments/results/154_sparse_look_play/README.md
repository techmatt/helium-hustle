# 154: sparse-look play (casual without its knobs)

Rules 53. Matt's rulings (2026-11-28): at a look a player resolves a whole purchase chain
and never leaves a dependency for the next look; casual leans on programs between looks;
drop `reserve=0,loads=40` if that makes them unnecessary; looks stay `min_gap=120`.

## What stalled casual (seed 0, `author:min_gap=120,plan=casual` on main)

149 named the energy reserve. Traces (`hh-sim trace --at T`) show four separate failures:

1. **Bought inputs instead of a maker.** At day 1200 the target was a Fabricator, 20
   titanium short, with credits at 5 a day. A Smelter (40 credits, regolith at its cap)
   was affordable, but the standing cycle bridged titanium at 20 credits each, forever.
   Before that, the reserve sent the Smelter to a Solar Panel short of that same
   titanium (a cycle).
2. **No Refinery.** 1.3 Full Load needs a full pad of He-3. The Data Center chain
   outranked the Refinery (`WEIGHTS`), and nothing raised it.
3. **Pad stuck on Titanium.** The pad launched by hand at a look. The standing cycle then
   reloaded Titanium before the next look's `pick_cargo` could switch it to He-3.
4. **Refinery scored 0.** He-3 sat at its cap on the look its full pad launched (the
   launch came after building). Later, three Smelters at a full titanium store ate the
   regolith the Refinery needed.

## The fixes (player code, `crates/hh-sim/src/agents/`)

**Every player:**
- The standing cycle bridges what the target lacks past what its makers make before the
  next look. Before, it bridged only inputs nothing makes.
- A pad emptied by a hand launch takes its cargo pick in the same look.
- `MAKERS` gains Titanium (Smelter) and He-3 (Refinery).

None of these moves any pinned game but casual's.

**At sparse looks only** (gap past `hand_gap`; the builder's `horizon`):
- The maker comes first when it is cheaper than buying the shortfall (the maker's own
  short inputs counted).
- The reserve doesn't send a building to a Solar Panel that waits on that building's
  product.
- A full pad launches before building.
- A pad's good with no running maker, and He-3 during 1.3, raise their maker. So does a
  good its makers can't make two pads of by the next look, once Launch Full Pads is open.
- A pad with room keeps its good from counting as capped.
- A capped building (no pad or building taking its product) pauses while another is short
  of an input it eats.

Applied at every look frequency, the maker-first step cost medium its run-1 projects on
seeds 100-102. The reserve exception cost the skilled proxy Lunar Cartography on 3172 (that read was
taken before the gate and isn't kept here). Gated, plain author, medium and
skilled play identically to main on seeds 0, 100-103 and 3172-3177 (`dev_*.txt`,
`fresh_*.txt`).

## Casual now: `author:min_gap=120,plan=casual`

`hh-sim search --tier casual` at `min_gap=120` alone (`search.log`). Its best plan banks
both projects from 1.3 and leaves research to the author. It ties the old plan on days
and beats it on credits.

| Seeds | 1.3 | 1.4 | Research | Credits |
|---|---|---|---|---|
| main, no knobs: 0, 3172-3177 | none | none | 2 | 3.5-3.8k |
| main, `reserve=0,loads=40` | 1440 | 1440 (one 1561) | 4 | 7.0-7.3k |
| now, no knobs: 0, 3172-3177 | 1200 | 1301-1401 | 2 | 6.8-8.1k |
| medium (identical on main) | 641-703 | 898-1268 | 3-5 | 7.5-11.6k |

Casual reaches both 1.3 and 1.4 a look or more earlier than with 149's knobs, but buys
two research to their four. The search score doesn't count research (149's note).

## Knob sweep (`sweep.txt`; seeds 100-103 and 0)

Each cell gives 1.3/1.4 day and research count, per seed.

20 variants × 5 seeds = 100 cells.

- **1.3 holds in 93 of 100 cells.** It misses at `reserve=4` on every seed, and at
  `reserve` 1 and 2 on seed 101.
- **1.4 holds on every seed** for: `loads` 20, 30, 35, 40, 45; `reserve` 3 (the default)
  and 5; `buys` 3-4; `min_gap` 100-120; `max_gap` 150.
- **1.4 misses on some seeds** at `loads` 50-60, `reserve` 0-2 and 4, `buys` 6,
  `max_gap` 180 and `min_gap` 140.

So `loads` is no longer a knife edge (under 149's spec, `loads` ±5 lost 1.3), but the
builder's `reserve` still is: 2 and 4 fail, 3 and 5 hold.

What drives the misses: 1.3 lands at the first look after the He-3 pad fills, on a
120-day look grid, and the run is forced to end near day 1630. A change that slips the
pad by days can slip 1.3 by a whole look, which leaves too little of the run for 1.4's
1,500 launch credits.

Three further agent patches each moved which cells flip without shrinking the set, and
were reverted:
- a second launch line in the standing cycle;
- not crediting the makers' rate for a good a pad carries;
- a broader reserve exception (no redirect while the panel is short of anything).

The broader exception lost 1.4 at the default spec. Play at these looks is chaotic in
small strategy changes. The lever is the automation below, not more agent rules.

## Design finding: automation between looks

On seed 0 the 1.3 pad was full by about day 1170. It waited until the day-1200 look
because Launch Full Pads is 1.3's own reward. Before it, no program can launch, so the one
step that completes 1.3 needs a hand look.

Until Program Logic opens (day 1560 for casual), programs can't read stock. Loading and
input buys are fixed counts guessed at the look, and that is where the `loads`
sensitivity comes from. Casual also runs on a single processor until then.

What's missing for idle play in Act 1:
- a launch line before 1.3, or a pad that launches itself when full;
- a condition on stock before `if`.

## Matt's pacing (`pacing.py`, `pacing.txt`; the one career with `gap_min`, cca78c)

Run 1: 115 actions on 84 distinct game days, a median of 9 days between them (p90 48,
max 251). There are 5 real-time visits (gaps over 1 minute). `gap_min` has a median of
0.08 and a max of 5.6; `look_min` a median of 0.17.

Casual makes 14 looks a run, 120 or more days apart. Matt acts far more often in game
time, but in a handful of real-time sittings.
