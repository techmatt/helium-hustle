# 448: Science Institute Grant, capstones that raise Earth's research, a weaker swarm

Rules revision 173. "Before 444" is 2371394c (revision 170). Player: skilled, Nationalist,
`timelines --timelines 4 --json`; strengths in the unit before 448 (`strength_scale` rose with the
cut so that wave 1 still reads 100; `read.py`'s UNIT divides it out).

## The swarm

`waves.swarm_scale` 3.25 → **2.2**. The closed form gave 2.38 (3.25 × 140.7 / 191.9). Waves won
don't follow the fleet alone: wave 3 needs about twice wave 1's ratio, and today's fleets spread
less than the old ones did, so at the same mean ratio (2.4) none reached it.

Tuning, seeds 6657-6680, timelines 2-4, against before 444:

| Scale | Waves won | Difference (SE) | Won, timelines 2 / 3 / 4 |
|---|---|---|---|
| before 444 | 2.10 | | 0 / 21 / 46% |
| 3.25 | 1.67 | −0.43 (0.08) | 0 / 0 / 0% |
| 2.5 | 1.97 | −0.13 (0.07) | 0 / 0 / 0% |
| 2.4 | 1.97 | −0.13 (0.07) | 0 / 0 / 0% |
| 2.25 | 2.04 | −0.06 (0.07) | 0 / 4 / 8% |
| **2.2** | 2.08 | −0.01 (0.08) | 0 / 4 / 21% |
| 2 | 2.26 | +0.17 (0.09) | 29 / 50 / 33% |

Fresh, seeds 6777-6824, paired:

| Timelines | Waves before 444 | Waves now | Difference (SE) | Won before | Won now | Fleet before | now |
|---|---|---|---|---|---|---|---|
| **2-4 (the bar)** | 2.05 | 2.12 | +0.07 (0.05) | 15% | 12% | 189 | 141 |
| 1 | 0 | 0 | 0 | 0% | 0% | 56 | 58 |
| 2 | 1.83 | 2.02 | +0.19 (0.06) | 2% | 2% | 175 | 135 |
| 3 | 2.15 | 2.19 | +0.04 (0.10) | 19% | 19% | 196 | 145 |
| 4 | 2.17 | 2.15 | −0.02 (0.11) | 25% | 17% | 198 | 144 |

Equal over timelines 2-4, but not one by one: timeline 2 is a little easier than it was, since 444
took least from its fleet, and later timelines gain less on it than they did.

The tiers stay in order on the same seeds (timelines 2-4, now): skilled 141 fleet and 2.12 waves,
medium 117 and 1.97, casual 88 and 1.15; no tier wins a wave in timeline 1.

## Grants and the players

The generalist weighs a grant against its ships (`grant`): the points a day it adds to the tracks,
its Focus included, × the days left, as rows, at the strength a row was worth in 447. **Skilled buys
none.** That is right play for the fleet, not a gap in the player: every way of making it buy lost
strength or gained nothing (seeds 6657-6680, timelines 2-4, against no grants, at swarm 3.25).

| How it buys | Grants a timeline | Mean year | Fleet (SE) | Waves (SE) | Own ships |
|---|---|---|---|---|---|
| only when worth more than a ship (shipped) | 0 | | 141 | 1.67 | 3.5 |
| the same, its worth ×2 | 0 | | same | same | 3.5 |
| the same, its worth ×4 | 1.1 | 2120 | −8.2 (1.2) | −0.29 (0.06) | 2.8 |
| the same, its worth ×10 | 2.6 | 2135 | −22.6 (1.2) | −0.82 (0.06) | 1.5 |
| from credits no ship can take | 0.4 | 2187 | −1.5 (1.6) | +0.04 (0.07) | 3.1 |
| the same, and first from a run's day 1,400 on | 1.1 | 2167 | −7.3 (1.3) | −0.29 (0.05) | 2.7 |

One grant bought around 2120 brings about a fifth of a row on the ticked track and one point of
Focus, and costs about 0.65 of a ship. The last two rows' knob is in 3dc7ee9e, not in the shipped
player.

## What a grant is worth (for Matt)

`worth.py`, a closed form: Focus 17% before any grant (skilled's in timelines 3 and 4), one track
ticked, no Rationalist rank, science at the 10 credits a Buy step asks, nothing else changing.
**Credits for each row the tracks gain by the arrival, by the year the grant completes:**

| Grant | Price, science as credits | Year 0 | Year 10 | Year 25 | Year 50 | Year 75 |
|---|---|---|---|---|---|---|
| 1st | 35,000 | 40,000 | 44,000 | 53,000 | 80,000 | 160,000 |
| 2nd | 43,800 | 50,000 | 55,000 | 67,000 | 100,000 | 200,000 |
| 3rd | 54,700 | 62,000 | 69,000 | 83,000 | 125,000 | 250,000 |
| 4th | 68,400 | 78,000 | 87,000 | 104,000 | 156,000 | 312,000 |
| 5th | 85,400 | 98,000 | 108,000 | 130,000 | 195,000 | 390,000 |
| 6th | 106,800 | 122,000 | 135,000 | 163,000 | 244,000 | 488,000 |

The ticked track's own rows cost about 1.8 times as much each for the first grant, 1.6 for the
sixth. For scale: science bought with credits and sent costs 833,000 credits a row whenever it is
sent, and skilled earns about 300,000 credits in timelines 3 and 4. Funding is at most 30 credits a
day, so the first grant takes at least 2.3 years, the sixth 7.

## Files

- `read.py`: reads side by side. `worth.py`: the worth tables.
- `check.mjs`: the page check of done-when 1 and 2 (`HH_URL` of a `vite preview`, about 40 s).
- `farm/battle_*.json`: the swarm arms, for `--battle-config` (`strength_scale` not moved in them).
