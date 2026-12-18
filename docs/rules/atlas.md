# ATLAS (module `attention`): DRAFT

**Draft.** Act 2's rival mining AI, an adversary with no count (split from
[attention.md](attention.md) in 307: the adversaries' state, timing, activity, view and
the params table are there). Every number is a placeholder (Matt's rulings:
[../rulings/adversaries.md](../rulings/adversaries.md), *ATLAS*).

## Rules

**Notice (307).** In Act 2 (`swarm_revealed`), the first day in a timeline the player's land
owned (`economy::land_owned`: the free land plus the land under the paid copies of every
building) is more than `atlas_notice_land`, he notices the player: `career.atlas.noticed` is
set to that day and his first countdown is rolled. The first time in a career he is also met:
the career flag `atlas_met` is set (his story card, the scene `atlas_first`;
[events-display.md](events-display.md)). He is *present* (the `adversary_present` condition)
once met. He stays noticed until the timeline ends; before he has noticed the player this
timeline his countdown doesn't run, he asks nothing and takes no Insight.

**Strength and Attention.** His strength is `atlas_attention_scale × max(0, land owned −
atlas_wake_share × atlas_notice_land) / atlas_notice_land`, × the talents' growth factor, and
0 before he has noticed the player this timeline. Land resets each run, so after a retirement
he is weak until the land owned nears the mark again. His Attention each day is his strength
less the calm bought (*Appeasement*): `strength × (1 − calm)`. It has no decay.

**His day** (step 4, after the speculators' decay): he may notice the player; his Attention
and today's ask (`atlas_ask_per_attention ×` his strength) are set. Then, in Act 2 once he
has noticed the player: his effects fade; with no next action yet one is rolled; his countdown
gains `speed`; once it reaches the interval, his action lands and the next is rolled. Then
each building's fracked copies are set.

**Rolling** (stream `atlas`): the action is uniform among his three (Land rush, Grid
disruption, Lunar fracking) less the last one, so never the same twice in a row. Lunar
fracking's target is drawn then, by weight (`atlas_frack_weights`), among the listed buildings
the player owns a copy of, or among all of them when none. The interval is uniform in
`atlas_interval_min`..`atlas_interval_max` countdown days; the countdown starts from 0.

**Actions.** Each sized by his Attention `a` as it lands; effects stack (each adds to the
last). One that would change nothing (a size of 0: Attention 0, the drain at its most, no
copies of the target running) still counts as acted, with no effect and no line (322):

- *Land rush*: the land price's extra rises by `price × a × atlas_land_rush_per_attention`
  (`atlas::land_rush`), `price` the last land price paid in Act 2 this timeline (before any,
  the current price before his extra) ([economy.md](economy.md)).
- *Grid disruption* (307: a share, so it bites any economy alike): the drain's share rises
  by `atlas_grid_drain_per_attention × a`, at most `atlas_grid_drain_max` in all. It takes
  that share of every energy building's output (377; Solar Panels only before), each time up
  to the energy there: after the upkeep-free buildings produce (step 5), before programs and
  upkeep pay; and after the buildings that take upkeep run (Fuel Cells, Fusion Plants), of
  the energy they made. Only what it takes counts (source `atlas`), never a shortfall.
- *Lunar fracking*: `ceil(running × min(atlas_frack_share_max, atlas_frack_share_per_attention
  × a))` copies of the target (`running` its copies running then; 307) held off for
  `atlas_frack_days` days. A building's held copies are the sum of its frackings', at most
  its active copies (`Holding::fracked`): they stay switched on (the player's setting stands)
  but neither run nor count ([economy.md](economy.md), *Working copies*).

**Fade**, each day of his day and of the retirement gap: the land price extra and the drain
keep `(1 − yearly)^(1 / (days_per_year × slow))` of themselves (`yearly` is
`atlas_land_rush_fade`, `atlas_grid_fade`); each fracking's days fall by `1 / slow` and it
ends at 0. On a gap's day `slow` is × `gap_fade_slow` (358: 1.6, so the 8-year gap fades
what 5 played years would; [attention.md](attention.md)).

**Appeasement.** Each day he asks for Insight (the ask, from his strength). A daily rate
(`set_atlas_rate`, the `pay atlas` verb) is sent from new Insight before it reaches the stock
(`attention::produce`; Insight's day flows show it, made by its source and "Paid to ATLAS",
398) until the open account is paid up; it pays only once he has noticed
the player this timeline. Unset, the rate follows the ask; set, it is at most
`atlas_rate_max_mult ×` the ask. Programs make Insight in lumps (an Introspect line runs some
days, not all), so the days gather in an **account**: each day's first step adds yesterday's
ask (to `asked`) and rate (to `due`), and the new Insight wants `due + today's rate − paid`.
The account settles at that step once it is paid up (`paid ≥ due`) or has run
`atlas_backlog_days`: with anything asked, it sets his **calm** to
`min(atlas_calm_max, atlas_calm_per_ask × paid / asked)` (an account with nothing asked leaves
it), and a new account opens. So paying the asks buys `atlas_calm_per_ask` of calm, part of
them that share, and more buys more, up to the cap; the calm holds until the next account
settles. The rate is the career's: retirements keep it, a fall puts it back to following the
ask. It can't be set before he is met ("ATLAS has not shown himself yet") or before the
Cortex is unlocked ("Complete Artificial Cognition to share Insight with ATLAS"); his
countdown and actions don't wait for either.
