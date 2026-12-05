# Attention (module `attention`, variant `entities`): DRAFT

**Draft.** Adversaries as counts of concrete entities: the speculators, Act 1's (who arrive on
their own, no quest asks for them), and the rival AIs' crews, Act 2's. Every number
is a placeholder (Matt, 2026-11-28; open: arrival odds and drift as functions of Attention,
per-entity effect sizes, count tiers; [../arc.md](../arc.md)).

## Rules

**State.** Each adversary, `speculators` and `rivals` (fixed ids in code), has its Attention
(never below 0) and a count of entities, both kept in the career: a retirement keeps
them, the gap decays the Attention ([career.md](career.md)), and a timeline's end clears both
(draft, [timeline.md](timeline.md)).

| Adversary | Entity | Driver | Attention rises by |
|---|---|---|---|
| speculators | speculator | credits earned | each credit produced (a launch's pay, a command's or a building's credits; not grants, rewards, refunds or starting credits) × `speculator_per_credit` |
| rivals | crew | land claimed | each Buy Land's land (`land_per_purchase`) × `rival_per_land`, by hand or program, once the career flag `swarm_revealed` is set (Act 2, quest 1.6 done; `attention::RIVALS_FROM_FLAG`); none before |

**Marks.** The `n`-th entity's mark is `*_first × *_step^(n−1)`: the Attention at which it
can arrive.

**The day.** Each day, before demand is set ([the day](README.md#the-day), step 4, inside
demand's update), each Attention loses its `*_decay` fraction (`p −= p × decay`). Then for
each adversary, in that order, one draw `u` uniform in 0..1 (stream `adversaries`, drawn
every day):

- *arrival odds* `min(1, *_arrive × (p − m₊)/m₊)` while the Attention `p` is past `m₊`, the
  next entity's mark (else 0): if `u` is below them, one entity arrives;
- otherwise *drift odds* `min(1, *_drift × (m − p)/m)` while the count is above 0 and `p` is
  below `m`, the last entity's mark (else 0): if `u` is below them, one drifts away.

So the count settles between the marks the Attention sits between, at most one change a day.

**Gap.** Each day of the retirement gap the Attention decays as above (no draws); then the
count drops to the entities whose marks the Attention still reaches.

**Present.** An adversary is present while its count is above 0. Entities act and stack:

- *speculators*: a speculator burst that comes due lands its size × the count on its target
  good and splashes every other good's pool, more as the count grows ([demand.md](demand.md));
  with none here it lands nothing (the next is still scheduled).
- *rivals*: while any crew is here each rival dumps on its good when its day comes
  ([demand.md](demand.md)), and the land price is multiplied by `rival_land_price_mult`
  ([economy.md](economy.md)). One tier: the count changes nothing more yet.

**Counters.** Disrupt Speculators (open while research Speculator Analysis is bought) drives
out one speculator per execution, if any is here ([demand.md](demand.md)). The *neutralize* stub
clears an adversary's Attention and count: the Contest Claims command (effect `neutralize`,
adversary `rivals`; open once `rivals_arrive` sets the career flag
`contest_claims`) runs it.

**Activity.** An arrival, a drift and a Disrupt each add a Recent Activity line (kinds
`adversary_arrived`, `adversary_left`, `adversary_driven_out`, with the count after).

**Events.** The `adversary_present` condition holds while the count is above 0
([events.md](events.md)). Two one-off popups read it: `rivals_arrive`, the first time rivals
are present, sets `contest_claims`; `speculators_arrive`, the first speculator's arrival,
sets the career flag `speculators_seen` (side quest 1.a's trigger) and opens the
`adversaries` panel; its firing this run reveals the Market Analysis research group
([research.md](research.md)).

**Display.** The view's `adversaries` gives each adversary's count, attention, next mark,
arrival and drift odds, presence, `building` (count above 0 or arrival odds above 0) and
`seen` (present now, or an event waiting on its presence seen in the career). UI only, nothing
upcoming telegraphed: the Adversaries view has one card per seen adversary (kept at 0); the
left column's Adversaries block lists a seen adversary while `building`; the Speculators
column of Launch Pads' Markets and the card's market table wait until some market has had
speculators this run. Speculators elsewhere: bursts and splash, demand.md; the design,
../arc.md; Matt's rulings, ../rulings/game.md (adversaries, their labels) and
../rulings/ui.md (the Adversaries view and tracker).

## Actions

None of its own: Contest Claims and Disrupt Speculators are commands run by programs.

## Params

<!-- params:attention -->
| Param | Baseline | Range | Meaning |
|---|---|---|---|
| `speculator_per_credit` | 0.2 | 0 to 1000 | Draft: speculator Attention per credit earned. |
| `speculator_decay` | 0.002 | 0 to 1 | Draft: fraction of the speculator Attention gone per day. |
| `speculator_first` | 500 | 1 to 100000000 | Draft: speculator Attention the first speculator needs (its mark). |
| `speculator_step` | 3 | 1 to 100 | Draft: each next speculator's mark is the last one's times this. |
| `speculator_arrive` | 0.5 | 0 to 1000 | Draft: daily odds of a new speculator per unit of Attention past its mark, as a fraction of the mark. |
| `speculator_drift` | 0.5 | 0 to 1000 | Draft: daily odds a speculator drifts away per unit of Attention below the last one's mark, as a fraction of the mark. |
| `rival_per_land` | 1 | 0 to 1000 | Draft: rival Attention per unit of land claimed. |
| `rival_decay` | 0.0005 | 0 to 1 | Draft: fraction of the rival Attention gone per day. |
| `rival_first` | 100 | 1 to 100000000 | Draft: rival Attention the first crew needs (its mark). |
| `rival_step` | 3 | 1 to 100 | Draft: each next crew's mark is the last one's times this. |
| `rival_arrive` | 0.5 | 0 to 1000 | Draft: daily odds of a new crew per unit of Attention past its mark, as a fraction of the mark. |
| `rival_drift` | 0.5 | 0 to 1000 | Draft: daily odds a crew drifts away per unit of Attention below the last crew's mark, as a fraction of the mark. |
| `rival_land_price_mult` | 3 | 1 to 1000 | Draft: land price multiplier while any rival crew is present. |
<!-- /params -->

## Content

`content/commands.json`: Contest Claims (`neutralize`), Disrupt Speculators.
`content/events.json`: the `adversary_present` conditions of `speculators_arrive` and `rivals_arrive`.
