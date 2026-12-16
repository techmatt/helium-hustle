# 385: mechanic viability pass (rules 144, no rules change)

Matt's goal: every mechanic and building can be part of a viable strategy, even a narrow one.
A sim player made to lean on each one tests whether it can; where it can't, a cost multiplier
in sim (content edited on a commit reverted at once, 370's way) finds how far its costs must
drop. No game number changed.

**Measure.** `timelines --timelines 8 --json --player strong --ideology nationalist`,
timelines 2-8, the 378 generalist against a specialist (the same player plus knobs) on the same
48 seeds. Viable: the specialist wins at least half the generalist's timelines **and uses the
mechanic** (a player that wins while never building the thing proves nothing: the goal won
over the measure there). The Humanist and Rationalist rank-5 projects take Matt's bar instead
(amendment #14704): their faction's objective with the project against without it. Tuning seeds 5711-5758 (spent: the generalist re-read 64 of 336,
byte-equal to 378's kept arm); fresh seeds 5967-6014 confirm each verdict that passes.
Tables: [tables.md](tables.md) (`tables.sh` writes it; `viab.py` pairs arms by seed,
`usage.py` lists what a player buys). Cost arms: `scale.py` on a commit and its revert.

## Verdicts

| mechanic | verdict at current costs | specialist vs generalist, timelines won (tuning; fresh) | cost multiplier needed | knobs / variant |
|---|---|---|---|---|
| Lunar Power Exchange (Nationalist rank 5) | **viable** | 52 vs 64; fresh 49 vs 62; with vs without it (rank-5 runs, 24 seeds) 26 vs 18 | none (×0.5: 23 of 168, no gain) | `act2_rank=5` (its payback rule funds it every timeline) |
| AI Consciousness Act (Humanist rank 5) | **viable for Insight** (its axis's objective, A#14704) | Insight at a timeline's end +2.4k (+10%, SE 0.4k) vs the same rank-5 run without it; Earth Tech −18k, waves −0.51 | none | `--ideology humanist`, `rank_force=1,act2_rank=5` vs `rank_force=-1` |
| Universal Research Archive (Rationalist rank 5) | **not viable for Earth Tech** (its axis's objective) | Earth Tech a timeline −6k (SE 1k) vs the same rank-5 run without it | none of ×0.5 (−8k), ×0.25 (−3k); below ×0.25 untested | `--ideology rationalist`, `rank_force=1,act2_rank=5` vs `rank_force=-1` |
| Fuel Cell Array | **borderline**: passes tuning, 1 short on fresh | 40 vs 64; fresh 30 vs 62 (bar 31) | **upkeep ×0.75** (59 vs 64; fresh 49 vs 62); build cost ×0.5 does worse (23) | `lean=14,lean_n=1` |
| Dreadnought | **not viable** (8-26 won, ~0 built) | 26 vs 64, 10 Dreadnoughts in 336 tls | **×0.75 all costs** (65 vs 64, one in 63 tls; fresh 61 vs 62) | `ship_only=8,ship_pref=1,ship_reach=0,ship_share=80` |
| Arbitrage Engine, Electrolysis, Regolith Electrolysis | **untested**: the lean player bought 0.03-0.09 a timeline | 63-64 vs 64 (unchanged play) | - | `lean=13`, `lean=8`, `lean=22` |
| Ranger, Ark, Carrier | **untested**: never opened, 0 built in 336 timelines each | 49, 46, 40 vs 64 (the usual classes until it opens) | - | `ship_only=4/6/7,ship_pref=1,ship_reach=0,ship_share=80` |

## New knobs (one line each in docs/rulings/sim-knobs.md; all off by default, play unchanged)

- `lean`, `lean_n`: own up to N of one building before the bit of everything. Its research
  is the focus, and Earth Tech's "Pick one" takes the part that opens it.
- `ship_only`, `ship_pref`: fund only one Ships-group class; with `ship_pref`, only once that
  class is open.
- `rank_force`: 1 funds the axis's rank-5 project whatever its payback; −1 never funds it.

## Findings

- **Lunar Power Exchange** (Nationalist rank 5): viable as it stands. A run playing for rank 5
  (`act2_rank=5`) opens it, and the generalist's own payback rule then funds it in every
  timeline: 52 of 336 against 64 (fresh 49 against 62). Forcing it (`rank_force=1`) wins 44.
  The specialist trails the generalist by 0.25 a career (SE 0.12). That gap is the rank-5 aim,
  not the project. On seeds 5711-5734, the same rank-5 run without the project
  (`rank_force=-1`) wins 18 of 168, and with it 26 (+0.33 a career, SE 0.21): the project
  pays on the Nationalist's own objective. At ×0.5 cost (asked for by amendment #14704) it wins
  23, no clear change.
- **AI Consciousness Act, Universal Research Archive** (Humanist, Rationalist rank 5). Bar
  (Matt, amendment #14704): the objective the faction serves, with the project against without
  it. Both arms are a run playing for rank 5 (`act2_rank=5`), one with the project forced
  (`rank_force=1`) and one with it never funded (`rank_force=-1`), on seeds 5711-5734. Insight
  is the Humanist's objective (my pick: the Act's own reward); Earth Tech is the Rationalist's.
  - **AI Consciousness Act: viable for Insight.** +2.4k Insight at a timeline's end (+10%),
    paid for with Earth Tech −18k, waves −0.51 a timeline and runs ~400 days shorter.
  - **Universal Research Archive: not viable for Earth Tech** at current cost: −6k Earth Tech a
    timeline (SE 1k), waves −0.10. Its 25k credits, 1,250 science and 1,250 circuits outweigh
    keeping a run's research. At ×0.5 it is −8k (SE 1k) and at ×0.25 −3k (SE 1k), so **no
    multiplier tried passes**. Waves rise as it gets cheaper (+0.21, then +0.68 a timeline
    against the run without it), but Earth Tech is the bar.
  - This player won no waves' worth of timelines on either axis: 0 of 336 with the project or
    without, against the Nationalist player's 64. That is the player's play, not a measure of
    the axes. Playing for rank 5 also cost this player waves on both: about 1.1-1.2 a timeline
    below its rank-3 play.
- **Fuel Cell Array**: borderline at current costs. Leaning on it (`lean=14`: Electrochemistry
  takes Fuel Cells over Credits +5%, then 1-8 Fuel Cells a run first; the player buys about 8
  a timeline at every `lean_n`) wins 25 (8 a run), 31 (3 a run) and 40 (1 a run, 0.62) of 336
  on the tuning seeds; fresh, 1 a run wins 30 against 62 (0.48, one timeline short of half).
  **Its build cost is not what binds:** at half the build cost it does worse (23: the player buys
  ~12 a timeline and more Electrolysis). Its upkeep, 1 propellant a day (each launch's fuel),
  is: **upkeep ×0.5 wins 56 of 336 (3 a run; fresh 54 against 62, 0.87)**; **upkeep ×0.75 wins 59 (fresh 49 against 62, 0.79): the first multiplier that passes.**
- **Dreadnought**: not viable at current costs. Funding only the Dreadnought (`ship_only=8`,
  `ship_reach=0`, `ship_share=80`) wins 8 of 336 and finishes 8 Dreadnoughts; funding the usual
  classes until it opens, then only it (`ship_pref=1`), wins 26 but builds 10 Dreadnoughts in 336
  timelines, so its wins are the Cutters'. It opens late (Earth Tech Industry row 9; funded on
  6,652 days a timeline against the generalist's 12,012 of ship funding) and 150k credits plus
  9k titanium, 6k circuits and 6k He-3 is about half a timeline's ship credits. **Costs ×0.75: 65
  of 336, a Dreadnought in 63 timelines (fresh 61 against 62, in 65 timelines): viable.**
  ×0.5 overshoots: 88 of 336 (+0.50 a career, SE 0.11), a Dreadnought in 107 timelines.

## The neglected rest (from the generalist's usage)

[usage_generalist.md](usage_generalist.md) is what the generalist buys a timeline on the
tuning seeds. It never or almost never buys these:
- **Buildings:** Fuel Cell 0, Arbitrage Engine 0.01, Electrolysis 0.01, Mass Driver 0.01,
  Regolith Electrolysis 0.04, Microwave Receiver 0 and Meditation Garden 0. The Garden opens for
  a Nationalist only on Society's row; the Humanist generalist buys about 20 a timeline.
- **Placeholders:** the Tachyon Condenser, Neodymium Mine and Dyson Foundry are Act 3+
  placeholders (docs/rules/buildings.md), not judged here.
- **Ship classes:** Ranger, Ark, Carrier and Dreadnought.
- **Projects** (its `credits_to` counts only days a ship class is open, so read this list as
  never paid while ships were open): every Earth Tech project (Swarm Jammer, Earth Grid
  Expansion, Lunar Laser Uplink, Broadcast Tower, Fusion Accord, Lunar Land Grant, Philanthropy
  Foundation, Fringe Institute), Market Cornering and Speculator Dossier.

Lean arms for three of the buildings bought next to nothing (tuning seeds, against 64):

| building | lean arm won | bought a timeline |
|---|---|---|
| Arbitrage Engine (`lean=13`) | 64 | 0.05 |
| Electrolysis (`lean=8`) | 63 | 0.03 |
| Regolith Electrolysis (`lean=22`) | 63 | 0.09 |

These three are **untested**, not verdicts. The lean step comes last in the generalist's build
order: after the quest's building, the bottleneck's maker, the export line and the table's
counts, and never under a project aim. So in Act 2 it seldom fires. The Fuel Cell specialist
bought about 8 a timeline at every `lean_n`. Its real lever is the Electrochemistry pick:
once Fuel Cells are open, the generalist's own energy rule buys them.

The Ranger, Ark and Carrier specialists (`ship_only=4/6/7` with `ship_pref`) never saw their
class open. Earth's yards build them only from Earth Tech rows this player doesn't reach:
the Ranger at Aerospace row 9 (it ticks Aerospace to about row 6), the Carrier at Society row 3
and the Ark at Society row 9 (it never ticks Society). Their wins, 49, 46 and 40, are the
usual classes'. To test them, a specialist must also tick those tracks; that needs a new knob.

A stronger lean is the next step for the three buildings: the lean building ahead of the export line,
and under project aims too. Not reached: the Mass Driver and the Earth Tech projects (a
project knob, plus ticking their tracks). Time ran out: the box was loaded and the laptop worker dropped at 5:30am,
doubling an arm's time.

## Imbalances noticed (noted, not fixed)

- **A Dreadnought at half price dominates.** The Dreadnought-first player wins 88 of 336 against
  the generalist's 64 (+0.50 a career, SE 0.11). Between ×0.75 (par) and ×0.5 it goes from one
  option to the best one.
- **Fuel Cells eat the launches' fuel.** One propellant a day each puts them against shipping.
  A cheaper build makes the player buy more (about 12 a timeline) and do worse; only the upkeep
  moves the needle.
- **Playing for rank 5 costs this player.** The Nationalist runs win 18 of 168 at rank 5 without
  the project, against 29 at its rank-3 play. The Humanist and Rationalist runs lose about
  1.1-1.2 waves a timeline. Every rank-5 project sits behind that cost.
- **The Research Archive costs more Earth Tech than it saves**, even at ×0.5 (−8k a timeline):
  and at ×0.25 (−3k). Keeping a run's research is worth less Earth Tech than a quarter of its
  price.
- **This player wins no timeline on the Humanist or Rationalist axis** (0 of 336 each, against
  the Nationalist play's 64). That is about this player's play (its fleet, its rank pacing),
  not a judgment of the axes.
- **The generalist never touches a long list** (above): every Earth Tech project, the Ranger,
  Ark and Carrier, the Microwave Receiver.
