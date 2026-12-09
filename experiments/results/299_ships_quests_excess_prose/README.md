# 299: player-built ships, Act 2's new quests, excess funding, prose pass 4

Rules revision 109. Kept read outputs: `out/keep/299_ships_quests_excess_prose/`.

## Feed the Yards: N = 50, earlier launches counting

Read: `hh-sim timelines --timelines 1` on seeds 11-16, skilled and medium (12 games), with
N at a placeholder 100. A launch counts its pad's fullness (`Timeline::launches`).

| | every game |
|---|---|
| 2.2 Artificial Cognition done (Feed the Yards opens) | 2177 |
| launches when it opens | 0 |
| launches by 2193 | 45-50 |
| launches at the fall (2200) | 101-125 |

The generalist ships nothing in Act 2 until a quest asks for it (its Act 2 aim is the
Cortex project, then rank), so it is the "stopped shipping" player: from 0 at 2177 it reaches
50 in 2193 (fresh seeds 4207-4210: all four done in 2193 at exactly 50). The hands-free set
(a player who ships as usual, programs on, `--trace`, seed 11) has about 30 launches by
2177 and 50 by about 2180: within a few years. So earlier launches count (as the prompt's
default): no sim player finishes at once. A human who ships steadily from 2120 may; that is a
question for Matt (audit notes).

## The generalist's ships

Rule (`view::ship_project`, `generalist.rs`): once the Ships group is open and the table's
project isn't, the cheapest open class (whole price at buy prices) is funded beside the
rest, its credits at no less than `fund_share` of the credits earned a day, every completion
again. The first version stopped after one ship (the funding loop skipped `completed`
projects, which a repeatable one is after its first build): seeds 4207-4210 read 1 ship a
timeline. Fixed; tuning seeds 11-14, then fresh 4211-4214 (below).

Fresh seeds 4211-4214, `timelines --timelines 3`, skilled (ships built a timeline; runs a
timeline 9-10):

| seed | timeline 1 | timeline 2 | timeline 3 |
|---|---|---|---|
| 4211 | 1, fell | 35, won | 55, won |
| 4212 | 1, fell | 31, won | 54, won |
| 4213 | 1, fell | 30, fell in wave 3 | 49, won |
| 4214 | 1, fell | 32, won | 49, won |

About 3 ships a run from timeline 2 (the group is open from day 0), one a timeline in
timeline 1 (it opens about 2193). The fleet goes from about 20 ships at wave 1 (seeds
4207-4210, one ship a timeline) to 43-51, and the mothership falls in timeline 2 on 3 of 4
seeds: against 273's yardstick (about 4 timelines), a question for Matt (asked, design).

## Hands-free set, fresh seeds 4201-4206 (nothing retuned)

`hh-sim handsfree --seeds 4201,...,4206` (20 timelines) and `--reference`.

| | 296 (4183-4188) | 299 (4201-4206) |
|---|---|---|
| shipped set (30 lines) | won in timeline 2 on every seed (mean 2.00) | no win in 20 timelines on any seed (mean 21.00; best wave 1 or 2) |
| reference (generalist) | no win (21.00) | before the ship fix: 19.33 (won in timelines 13 and 19 on 2 of 6); after it: 2.17 (won in timeline 2 on 5 of 6, 3 on one) |

What moved: the set's timeline-2 Earth Tech made fell from about 205,000 (296) to about
63,000, its rows from Industry 11 and Aerospace 10 to 7 and 6, its yards multiplier from
×2.03 to ×1.14, and it no longer builds AEGIS. A paired ablation (the same seeds, a binary with P1 reverted:
Proving Grounds 4 land and 2 Earth Tech a day, everything else 299's) splits it:

| | Earth Tech made, t2 | rows (Industry + Aerospace) | fleet strength, t2 | best |
|---|---|---|---|---|
| 296 | ~205,000 | 11 + 10 | ~520 (with AEGIS) | won in t2 |
| 299 without P1 | ~198,000 | 11 + 10 | ~190-240 | wave 3, no win |
| 299 | ~63,000 | 7 + 6 | ~110-170 | wave 1-2, no win |

P1 is the Earth Tech drop (about a third as much); without it the set is back to wave 3 but
still never wins, because its AEGIS is gone: AEGIS now waits for Earth's Armada, which waits
for Feed the Yards and Artificial Cognition, quests the set's programs don't play for (they
completed only in the year of a fall, on 3 of 6 seeds), at 75,000 credits; and the
shipments bonus is off until Feed the Yards. The set has no line for the Ships group.

## UI play (vite preview, `play.mjs` and `play_skip.mjs` here)

Driven through the page with cheats for each beat, every popup and scene logged.

- From 2.1 by cheat: 2.1 → 2.2 → 2.3 Feed the Yards → 2.4 Earth's Armada, each intro and
  payoff as written; 2.c Know Thyself and 2.d A Ship of Your Own open in the right column.
- No Ships group before Armada; with it: Picket and Cutter cards (Earth's open classes). A
  Picket (its costs cut by cheat) funded at Max: the fleet went from 1 Picket to 3 (its
  own and A Ship of Your Own's), the card reads "Built this timeline: 1".
- Excess: titanium at its cap (20 / 20) with no rate set: the top open project needing
  titanium (Foundation Grant) shows "+10/day from excess", and the stock stays 20 / 20.
- Three Cortex talents bought: Know Thyself completes with its payoff.
- Timeline 1 with 201 warships: wave 1 runs to the battle's time limit ("still undecided at
  the battle's time limit, and Earth falls"); timeline 2 opens in 2100 with the Ships group
  open from day 0.
- Timeline 2 with Feed the Yards (so Armada too) unfinished and 200 warships: wave 1 beaten;
  popups First Encounter (intro, payoff) and Silence the Resonator only; quest 2.6.
- With Armada active and 200 warships, Armada's own goal holds the day before the battle, so
  it completes normally (its popup), as the rule says: only goals not already met are skipped.
- Found and fixed: after a fall in Act 2's first run (no retirement), timeline 2's day 0 told
  the Telescope's Act 1 completion again (`view/projects.rs`, pre-existing).

## The `a2_end2` painting

`web/src/assets/scenes/a2_end2.webp`: the first server rack and solar panel on the regolith,
Earth above, inside a violet crystal vortex, two ships streaking past. It fits the slide's
last beat (Dr. Quinn sends you back) and Act 3's fresh start; it shows neither the three
Resonators at the edge of detection nor Dr. Quinn at the base. Not repainted.
