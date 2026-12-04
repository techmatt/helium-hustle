# 239: fewer, stronger units

Rules revision 77 → 78. Matt's ruling (2026-12-04, design doc Storyline tab, Act 2 build
table row C): swarms big, Earth's ships fewer with more power per unit; a placeholder budget
of about 40 Earth ships and 150 swarm units a battle. Message 7750: ×3 on both sides; the
budget binds played arrivals and winning mixes, not calibration grids.

## The rescale

- Every ship's hull and ability strengths × 3; Drones' and Lancers' × 3 with a third as many
  a wave (10/30, 20/60, 40/90 Lancers/Drones). The mothership, Scout and Surveyor (one each)
  unchanged. Intel's extra Lancers 1 a rank, at most 4 (238: 2 and 12; whole units).
- Pair reaches × √3 (433, 693, 260): one ship stands for three, so a Carrier or Ranger covers
  as many partners. At reach × 1 the drawn mix lost about 5% more ([mixes_t1.txt](mixes_t1.txt)
  vs [mixes_r173.txt](mixes_r173.txt), tuning seeds).
- Shipyard costs unchanged (× 3 made yards eat the mock's points).
- Web: `LOOK` sizes about × 1.2 for ships, Drones and Lancers (× 1.4 first: the ships
  overlapped in the formation's slots, `wave1_fight` of the first shots); the mothership 48 → 60.

## The rescale isn't exact; the anchor holds strength

Side trials at rank 0, tuning seeds ([side_main.txt](side_main.txt), [side_earth.txt](side_earth.txt),
[side_swarm.txt](side_swarm.txt), [side_r173.txt](side_r173.txt); counts × 3 to compare):
Earth × 3 alone makes Earth slightly stronger; the swarm × 3 alone makes the swarm much
stronger against multi-target and start's-pair ships (Picket n2 +42%, Carrier +24-38%);
both together, Picket 15-26% weaker per unit-equivalent, single-target types about even.
The cost fit anchors on the Picket, so at the fair Picket 4500 (1500 × 3) every type cost
10-20% more points to win than in 238, and played later timelines won wave 1 on 7 of 24
(main 14 of 24, [played_tl_base](played_tl_base/)). At 3600 (× 2.4): 11 of 24
([played_tl3](played_tl3/)), and the drawn mix's points to win back at 238's 265k.

## Fresh read (seeds 3923-3938, rank 5, shipped config)

[fresh_singles.txt](fresh_singles.txt), [fresh_mixes.txt](fresh_mixes.txt), [played_tlf](played_tlf/).

| | 239 | 238 (fresh 3907-3922) |
|---|---|---|
| Drawn mix B50, flat / at 2200's multipliers | 265k / 264k | 270k / 264k |
| Best single (Ranger) | 333k | 349k |
| Margin under the best single | 20-21% | 23-24% |
| Picket, Cutter over the unlocked types' mean | +31%, +22% | +26%, +20% |
| Start's pair alone | 364k | 416k |
| Winning drawn mix (ships at B50) | 29-33 | about 80 |
| Biggest swarm wave (wave 3 + intel cap) | 136 | 404 |
| Played Earth fleets at the arrival (3 timelines) | 6-18 | 16-44 (main, tuning seeds) |

Calibration grids (single types, not held to 40): n50 up to 123 Pickets, 91 Tenders.

**Bars.** Timeline 1's own fleet falls in wave 1 on 14 of 15 played seeds (3937's 11 ships
won wave 1; 3924's sim player stalled in Act 1 before 2140, no battle); main on tuning seeds
1-12: 11 of 12. Scouts: the first escapes on all 15; a later one falls in 3-7 years on 13
of 15 (3931 at 2.7 years, 3938 none; main tuning: 10 of 12). Later timelines win wave 1 on 14
of 30 (none past wave 2 but 3938's timeline 2). The first warship now comes about 7 years
after the first scout (238: under 3): a ship costs 2.4 times as many points.

## Files

`calib.py` (238's, with the × 3 grids and `ANCHOR`), `shots.mjs` (the wave screenshots,
against `vite preview`), `shots/` (wave 3 mid-fight: `wave3_fight_2.5s.png`). Raw rows:
`out/keep/239_fewer_stronger_ships/`.
