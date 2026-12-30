# Boredom (module `boredom`, variant `phased`)

Boredom is the clock on a run: a speed governor, not a punishment (Matt, 129). It grows every day at a rate set by how long the run has
lasted, and from Act 2 on, when it reaches its cap the run ends in forced retirement
([career.md](career.md)). Growth is step 2 of [the day](day.md); the retirement check is step 16.

**Act 1 has no cap (Matt, 288).** Act 1 is the career before the Deep Space Telescope's
completion sets `swarm_revealed` (`career::act1`). In it `boredom::cap` is none, so boredom
grows without limit: no clamp from above, no forced retirement, and no escalation (the
factor is 1). Growth is otherwise unchanged: Burnout starts it, commands add theirs from
day 0. The view's `boredom.cap` is null then, and the web shows boredom as a plain number
with its daily rate (no "/ cap", no bar). Running on Fumes, which reads the cap, never
fires in Act 1.

## Rules

**Burnout starts the growth.** Boredom does not grow by the day until Burnout
(`boredom_bites`, [events.md](events.md)) has fired in the career: it fires at phase 2, once
a career, and sets the career flag `burnout` (`boredom::started`). Before it the day's
growth `rate` is 0. The phase still moves with the day, so Burnout fires on time.
From that run's next tick on, and in every later run from day 0, boredom grows as below.
A command's flat boredom has no such wait (Matt, 191): it counts from day 0 of every run,
the first run of a career included.

**Phase.** A run's phase is the number of `phase_days` entries at or below the run's day
(1-based: day 0 is phase 1). At the start of each tick the phase is stored on the run
(`boredom_phase`, which the `boredom_phase` event trigger reads, [events.md](events.md)) and
boredom grows by

```
rate = phase_rates[phase - 1] × multiplier × escalation_per_year ^ years
```

where the run's day is the day before this tick's day count rises (the first tick of a run
grows at day 0's rate), and `years` is the full years (`days_per_year`, the economy's, 365)
since the last phase started: 0 before it. So each full year after the last phase starts
multiplies its rate once more: no fixed relief outlasts it. In Act 1 `years` counts as 0
(`boredom::escalation_now`). Growth is added straight to boredom; it is not production
and does not count in the day's flows.

**The Abstract Theorems** (361; `boredom::escalation_per_year`). This run's yearly factor is
`1 + (escalation_per_year − 1) × k`, `k` the `escalation_excess_mult` modifier: each tier
bought this run (Class D, C, B, A, S, research rows,
[research.md](research.md)) multiplies `k` by its value (below 1). The factor stays above 1
with every tier: boredom is never solved. The rate reads this run's factor to the power of
the full years, so a tier bought mid-run lowers the rate at once, as if held from the start.
Each tier also carries a `boredom_growth_mult` (367), so it slows every phase's growth from
the day it is bought, not only the escalation (which most runs reach late or never).

**Rate multiplier.** The product of, in this order (each `Fx` product rounded by the one rule
in [numbers.md](numbers.md#rounding)):

1. the `boredom_growth_mult` modifier (the Abstract Theorems' tiers bought this run, the
   Cortex's talents and the Serenity + Logic theorem: [cortex.md](cortex.md));
2. the career's boredom resistance (371), `1 − cut`, the cut linear in the career's longest
   run, 0 at an idle run's length to `boredom_resistance_max` at the whole timeline
   ([career.md](career.md)); it also multiplies every command's added boredom.

**Daily cut** (361, reversing 191). After the growth, every working building with a
`boredom_relief` effect takes its amount × its axis's boredom-tool factor ([ideology.md](ideology.md), *What a rank does*) off boredom, never
below zero: the Recreation Dome's small cut × the Nationalist factor, well under a Dream's.

**Other sources.** Each command execution adds its flat `boredom` (or the replacement a
completed project gives it: the AI Consciousness Act's small relief on Introspect, 283), and Dream and Theorize
take boredom away, never
below zero; see [commands.md](commands.md) and [dream.md](dream.md). The quest The Lunar Frontier takes a
flat amount off once a career ([events.md](events.md), *Quest completion*). With its Serenity talent (497)
each full pad's launch does too, a flat amount ([shipments.md](shipments.md), *A launch*). Boredom is never a
command product, so it never causes the output-cap skip (Theorize's science can: a
Theorize that would pass the science cap is skipped and relieves nothing).

**Sources.** Every boredom flow is tracked by source, signed, and summed over the run
(`boredom_sources`, the Stats view's Boredom section): `growth`, `command:<id>` per
command (Dream's included), `building:<id>` for a daily cut, `full_launch` for full pads' launches, `event` for a quest's one-time
relief and `cheat_building`; the last two don't count as boredom relieved (`boredom_relief`).

**Cap** (from Act 2 on; `boredom::cap_value`). `cap = base_cap + Σ store(boredom) × t + c + a + q` over *working* buildings (active, upkeep
paid), `c` the Cortex's `boredom_cap_add` ([cortex.md](cortex.md), *Effects*), `a` a paid achievement row's `boredom_cap` ([achievements.md](achievements.md), *Rewards*), `q` a completed quest's (`events::boredom_cap_add`: 2.i Electric Sheep's 100, 564), `t` its axis's boredom-tool factor: each working Recreation Dome
adds its content `store` of 100 × the Nationalist factor, besides its daily cut. The `storage_cap_mult` modifier does not apply to
boredom. The cap is computed on demand, so buying, selling or idling a dome moves it at once.

**Clamp.** Like energy, and unlike the other capped resources (which may sit over their
caps, economy.md, *Over-cap stock*), boredom is cut to its cap in the end-of-tick clamp
([economy.md](economy.md)) from Act 2 on (in Act 1 it is only lifted to zero), and lifted to zero if below it. Between ticks boredom can sit
above the cap (after a dome is sold or idled); the next tick's clamp cuts it back.

**Forced retirement** (from Act 2 on). After the tick's last step (the run's day count has risen), if
`boredom >= cap` the run retires (`forced`) and the next run starts within the same tick
([career.md](career.md)). Because of the clamp, reaching the cap and passing it are the same.
Lowering the cap below current boredom (selling or idling domes) retires the run on the next
tick.

**Running on Fumes** (309; `boredom::near_cap`). From Act 2 on, the day boredom is at least
`fumes_share` of the cap (`boredom_near_cap`, [events-conditions.md](events-conditions.md)),
the one-off event Running on Fumes fires, once a run: a warning that forced retirement is
near. It changes nothing. When it fires on the day the cap retires the run (boredom crossing
both in one day, as when selling domes drops the cap), the new run would replace it before its
popup shows, so the run's record keeps it (`LastRun::unseen`, 363) and the run summary shows it
above the forced retirement's line. The phases raise no event of their own (their popups went in 309);
only Burnout reads a phase.

The phase and escalation read boredom's clock (`boredom::clock`), the run's day less its
days in the Sandbox cheat, which freezes boredom while on ([cheats.md](cheats.md)).

## Actions

None. Boredom moves only through the day (growth, then the daily cut) and commands.

## Params

<!-- params:boredom -->
| Param | Baseline | Range | Meaning |
|---|---|---|---|
| `phase_days` | 0, 200, 500, 1000, 2000 | 0 to 1000000 | The run day each phase starts (first 0, rising). |
| `phase_rates` | 0.1, 0.2, 0.5, 1, 3 | 0 to 1000 | Boredom per day in each phase, before modifiers. |
| `base_cap` | 1000 | 1 to 1000000 | The boredom cap before anything adds to it (Recreation Domes, a talent, an achievement row, a quest). |
| `escalation_per_year` | 1.25 | 1 to 100 | After the last phase starts, the rate is multiplied by this each full year. |
| `fumes_share` | 0.8 | 0 to 1 | The share of the cap boredom passes for Running on Fumes (placeholder). |
<!-- /params -->

`phase_days` must start at 0 and rise, one per rate (a load error otherwise). With no
modifiers, a run's boredom on a day is the sum of each phase's rate times its days so far,
and (from Act 2 on) the run is forced to retire on the day that sum reaches the cap; the run Burnout fires
in misses the growth of the days before it, so it reaches the cap a little later. Command
boredom brings either sooner.

## Content

`content/resources.json` row `boredom` (uncapped there: its cap is this module's);
`content/buildings.json` `store` effects on boredom and `boredom_relief` effects (Recreation Dome);
`content/research.json` `escalation_excess_mult` and `boredom_growth_mult` modifiers (the Abstract Theorems); `content/projects.json`
`boredom_modifiers` rewards; `content/commands.json` per-command `boredom`;
`content/events.json`: Burnout (`boredom_phase` 2) and Running on Fumes (`boredom_near_cap`).

## Port notes

- Conflict: cap. The handoffs say 500 + 100 per Recreation Dome; the data's `boredom_max` is
  1000. By ruling the base is 1000 in config (`base_cap`, as in the Godot build Matt played;
  rules revision 3), and the dome's 100 is its content `store` effect.
- Conflict: the phase 3 to 5 event texts' Dream figures: [dream.md](dream.md), *Port notes*;
  the phases change only the growth rate.
- Candidate: the day. A tick grows boredom at the run's current day, the day count rises at
  the end (Godot's "advance day" last), forced retirement is checked after it, and the next
  run starts at once.
- Candidate: a project's command boredom values replace the commands' own (the AI
  Consciousness Act's on Introspect since 283; Sell Cloud Compute's before); the handoffs say
  only that it modifies them.
- Changed: Sell Cloud Compute adds 0.5 boredom an execution (Matt, 191; 0.3 since 163, the
  Godot data's 0.1 before): boredom is its deterrent.
