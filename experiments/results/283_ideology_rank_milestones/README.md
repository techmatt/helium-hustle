# 283: ideology rank milestones

Matt's Dec 7 rulings: milestones at 5 / 10 / 15 / 20 per axis, one thing each (rank 5 a
timeline project, rank 10 a passive while the rank holds, 15 and 20 slots only), shown on the
Ideologies card with "??" until reached and kept revealed by a career-wide record; the rank-5
major effect (Dream without He-3) gone; the Microwave Receiver opened by Earth Grid Expansion;
Nationalist's per-rank alert level lowered. Rules revision 100.

## The Nationalist-vs-Humanist fleet gap

The medium generalist committed to each axis (`hh-sim timelines --timelines 2 --player medium
--ideology AXIS`), timeline 2's fleet strength at the arrival (small numbers since 281), paired
by seed. `fleet_read.py` plays them, `gap.py` makes the table (mean ± SE over seeds; the ratio
is the per-seed Nationalist ÷ Humanist). Reads: `reads/*.json`.

| Read | Nationalist | Humanist | Gap | Ratio |
|---|---|---|---|---|
| main, tuning seeds 1-8 | 264 ± 9 | 160 ± 8 | 104 ± 13 | 1.68 ± 0.10 |
| 283, `concern_per_rank` 1 (old), seeds 1-8 | 264 ± 9 | 173 ± 7 | 92 ± 11 | 1.55 ± 0.08 |
| 283, 0.5 | 267 ± 10 | 173 ± 7 | 94 ± 12 | 1.57 ± 0.09 |
| 283, 0.25 | 266 ± 8 | 173 ± 7 | 93 ± 14 | 1.57 ± 0.12 |
| 283, 0.15 | 234 ± 14 | 173 ± 7 | 61 ± 13 | 1.36 ± 0.08 |
| 283, 0.1 | 232 ± 14 | 173 ± 7 | 59 ± 14 | 1.35 ± 0.08 |
| 283, 0.05 (shipped), seeds 1-8 | 207 ± 7 | 173 ± 7 | 34 ± 12 | 1.22 ± 0.09 |
| **main, fresh seeds 4125-4132** | 270 ± 7 | 173 ± 5 | 96 ± 8 | 1.56 ± 0.06 |
| **283, fresh seeds 4125-4132** | 226 ± 4 | 169 ± 6 | 58 ± 7 | 1.35 ± 0.06 |

- **The alert level saturates.** From 1 down to 0.25 a day a rank the Nationalist's fleet does
  not move: its rank fills the bar years before the arrival either way. Only near 0.15 does the
  bar fill late enough to cost warships. 0.05 was picked on the tuning seeds (×1.22); the fresh
  seeds read ×1.35, the Nationalist still ahead by about a third at equal Earth Tech rows
  (36 for both).
- **Two things changed at once on the 283 side.** At the old rate (row 2) the Nationalist plays
  the same games as on main, seed for seed (its passive, at rank 10, isn't reached: timeline
  2's record rank is 9 on these seeds), so the Nationalist's drop is the rate's. The Humanist
  rose 160 → 173 on the tuning seeds with no rate change, from the rest of 283, unattributed:
  timeline 1 plays to the same fleet seed for seed, timeline 2 diverges (seed 4: 11 ships both
  sides, strength 134 → 186), and the Humanist's timeline-2 record rank is 9, so its passive
  is not the cause; the lost rank-5 Dream without He-3 is the one Humanist rule it reaches. On
  the fresh seeds the Humanist moved 173 → 169, within noise.
- **No sim player funds the rank-5 projects** (the generalist's case table funds only the
  Blueprint Archive and the capstones), so this read measures none of the Lunar Power Exchange,
  the AI Consciousness Act or the Research Archive.

## The Universal Research Archive's price

The prompt asks for a price high in science, circuits and credits, ~2-3× the Telescope's science
and circuits, a real investment from a timeline-3 start. No player funds it, so this is priced
from the economy, not played: the Rationalist-committed medium generalist (seeds 1-6, 3
timelines) earns about 1.0M credits over timeline 3's 10 runs (~100k a run) with Rationalist's
record at 10; every research row together costs ~13,600 science, each run rebuying what it uses.
At 30,000 credits (a third of a timeline-3 run's credits), 1,500 science and 1,500 circuits (3×
the Telescope's 500 each) it is bought once a timeline and returns that every later run; on
timeline 1 it is out of reach on purpose (Matt: not calibrated there).

## Browser check

`check.mjs` (against `vite preview`, from 2.1's checkpoint with the save patched): each card
lists 5 / 10 / 15 / 20; a Nationalist record of 10 at a current score of 0 reveals 5 ("Opens the
Lunar Power Exchange project") and 10 ("Shipyard output ×1.2 while rank 10 or more"), the
rest "??"; the Buildings panel has no Microwave Receiver until Earth Grid Expansion counts as
completed.
