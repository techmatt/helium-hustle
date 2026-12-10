# 310: speculators in Act 2, launches the main income

Matt (Dec 9): speculators stay a real, scaling problem in Act 2 that counters help with but
never solve, and launches stay the main income. Message #10636 set the income bar: launches
60%+ of the Act 2 generalist's credits (speculators on, both counters played, up to each
seed's first win), reached by cutting other income or raising launch pay (#10639).

## Measures (`bars.py`)

The Act 2 generalist (`hh-sim timelines --json`, 8 timelines a seed) in four arms by knob:
no counters (`engines=0,promote=0`), engines only (`promote=0`), Promote only (`engines=0`),
both (defaults). Timelines count up to each seed's first win in any arm (307's convention).

- **Take share** (losses): the credits speculators took from launches over the arm's launch
  credits. A launch's take is its pay at its good's demand with no speculators (`clean`) less
  what it paid. "Near zero" means under 5%. A share over 100% means speculators took more
  than the launches paid.
- **Income by source:** launches, commands (programs' credits), the rest (buildings and
  projects). Launches must be the largest in every arm, and 60%+ in the both arm (#10636).
- **Payback:** a counter's gain is the arm's credits less the no-counter arm's, paired by
  seed and timeline. Its cost is what it spent: engines at their buy prices plus their energy
  upkeep, and Promote's runs at the command's cost (3 credits, 2 energy). Both include the
  research each run buys again, at Buy Science's 10 credits a unit. Energy is priced at Buy
  Power's 2 credits. "Pays back clearly" means gain less 1 SE is at least 1.5× the cost.

## Choices

| Lever | Was | Now | Why |
|---|---|---|---|
| Disrupt Speculators | command | removed | Ruling. Speculator Analysis halves Promote's weakening (`promote_weakening_mult` 0.5) and opens Speculator Dossier. |
| Promote's strength | 1 | `1 / (1 + 0.15 × speculators × mult)`, on the demand term only | Ruling. The pool dampening (×0.9) is unchanged (default (c)). At 0.15 the both arm still loses ~18%. |
| Marks | `first × 3^(n−1)` | `first × n^1.5` | ×3 a step let one or two speculators stand all Act 2. Rounds 1-4 used power 1 (linear marks). That swamped Act 1's one long run, and skilled ended Act 1 after medium (tier test), so 1.5. |
| Generalist Promote in Act 1 | none | once Trade Promotion is had | Act 1's speculators were costing skilled more than medium. |
| Engine drain | 1 a pool a day | 5 | Drain 3 and 4 paid back only 1.1-1.2× their full cost. |
| Engine upkeep | 3 energy | 2 | Energy was most of an engine's cost. |
| Engine price | 180 credits ×1.5 | 120 ×1.25 | Each engine is linear, so holding more speculators takes a long row of engines. |
| Market Awareness | 200 science | 100 | Its research, bought again each run, was a third of the engines' cost. |
| Launch pay | base values (he3 10, ti 6, circuits 15, propellant 4) | Act 2: ×3.5 (`act2_pay_mult`) | #10639. Even with speculators inert, launches were about 20% of Act 2's credits. Act 1 pays as before: ×3.5 there stalled the author (planner) in Act 1 under the autopilot's boost, and met quest 1.5 the day it opened. |
| Command credits | flat | Act 2: × `half / (half + the run's command credits)`, half 3,000 | #10636. Cloud Compute, Run Simulations and Idle pay in full early in a run and fade once it has earned well. Flat cuts (Cloud Compute 5 → 2) stalled Act 2 (every seed stuck at one credit total). Act 1 pays in full: its one long run lives on commands, and with the fade the hands-off player's run 1 stalled with no propellant and credits falling. |
| Power Exchange energy | 0.5 credits | 0.1 | #10636: the Exchange was 19% of the both arm's credits. |
| Rhetoric credits | +2 a day, 4 a rank | +1, 2 | #10636: Cortex talents were 12%. |
| Proving Grounds | 0.5 credits a day | unchanged | It is small beside the rest. |
| Generalist | no counters | builds engines when one pays back within 300 days; one Promote line per shipped good; buys the counters' research first (Act 2 only) | Ruling: improve its play first. Act 1 counters stalled skilled. |
| Generalist exports | none under a rank or project aim | Act 2: under every aim (Act 1 as before) | Once command pay fades, a timeline with no export line stalls. |

## Tuning reads (spent seeds 4031-4042, 8 timelines)

| Round | Change | Launch share (none / eng / pro / both) | Take share both | Engines payback | Promote payback |
|---|---|---|---|---|---|
| 1 | old economy, drain 2 | 10 / - / 22 / 23% | 19% | 2.9 (no research) | 6.9 (no research) |
| 2 | pay ×3, fade 5000 | 39 / 46 / 62 / 65% | 20% | 0.81 | 2.04 |
| 3 | pay ×3.5, fade 3000, engines cheaper, drain 3 / 4 | 44 / 53 / 67 / 70% | 19% | 1.08 / 1.22 | 2.23 |
| 4 | engine upkeep 2, drain 4 / **5** | 44 / 53 / 67 / 70% | 18% | 1.56 / **1.69** | 2.26 |
| 5 | marks n^1.5, Act 1 kept as before (the base frozen) | 48 / 58 / 69 / 70% | 9.9% | 2.17 | 2.39 |

Rounds 1-3 ran with the economy levers in Act 1 too, and rounds 1-4 with linear marks.
Round 2's income cut cost the both arm's fleet about 16% (strength 322 → 269) and its rare
wins (2 → 0 of 96 timelines). After the freeze, the diff review's fix to the generalist's
engine estimate (it assumed a drain of 1) went in before the fresh read.

## Fresh read

Seeds 4291-4338 (48), 8 timelines each, revision 114 (commit 6200cc2 and on), arms by knob,
paired. No seed won, so every timeline counts (384 an arm). Full table and per-timeline take
share: [fresh_bars.txt](fresh_bars.txt); rows: [fresh_rows.csv](fresh_rows.csv).

| arm | credits/tl | launch share | commands | take share (SE) | speculators mean / peak | engines peak | fleet strength |
|---|---|---|---|---|---|---|---|
| no counters | 235,429 | 47.6% (largest) | 35% | 122.1% (1.1) | 0.8 / 3 | 0 | 205 |
| engines only | 307,199 | 58.4% (largest) | 28% | 53.4% (1.0) | 1.0 / 6 | 8 | 235 |
| Promote only | 415,219 | 67.6% (largest) | 20% | 16.1% (0.4) | 1.2 / 6 | 0 | 273 |
| both | 447,643 | 70.0% (largest) | 18% | 10.2% (0.1) | 1.3 / 6 | 8 | 283 |

| counter | gain/tl (SE) | cost/tl (research) | gain / cost (gain less 1 SE) | without research |
|---|---|---|---|---|
| engines only | 71,770 (2,950) | 29,630 (8,513) | 2.42 (2.32) | 3.40 |
| Promote only | 179,790 (5,074) | 80,273 (71,045) | 2.24 (2.18) | 19.48 |
| both | 212,214 (5,386) | 126,985 (85,558) | 1.67 (1.63) | 5.12 |

Bars: engines and Promote each pay back at least 1.5× outside 1 SE (met). No arm's take share
is under 5%: the both arm's is 10.2% (met). Launches are the largest income in every arm (met),
and 70.0% of the both arm's credits (#10636's 60%, met). The two batches of 24 agree within 1 SE
(both arm 69.8% / 70.2% launches, 10.1% / 10.2% take).

Side effects: on the spent tuning seeds, the both arm's fleet went from 322 (round 1, old
economy) to 283 (round 5), about −12%. No career wins in 384 timelines an arm; round 1 had 2 of 96.
The hands-free set (seeds 1-12, record only, against 308's kept read): credits a run +21%,
mean fleet 125 → 123, waves won 1 → 2: [handsfree_vs_308.md](handsfree_vs_308.md).

Known gap: the planner (author, hands-off) prices Act 2 launches from `base_values` without
`act2_pay_mult` and command credits without the fade (`planner/model.rs`, `planner/econ.rs`),
so in Act 2 it still favors compute. Recorded, not fixed.
