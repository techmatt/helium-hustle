# 366 part 2: the boredom tools from late, successful checkpoints

Each row: one timeline played by the generalist (`--player strong`, the ideology given) with
`hh-sim timelines --from <checkpoint> --timelines 1`, from each checkpoint; means over the
checkpoints; "vs base" paired on the same checkpoint. Table: `tools_tab.py`.

**Checkpoints:** the hands-free set's careers that felled the mothership on 366's tuning
seeds (5474, 5475, 5477, 5478, 5479, 5482, 5484, 5485, 5487, 5488, 5489, 5490, 5491), each
saved (`handsfree --save`) as its winning timeline ends: the next timeline's day 0, every
record at its career best (Nationalist rank record 7, Earth Tech and Insight records from a
won timeline, the credit multiplier ~×1.23, the Cortex's points), the set's startup program
cleared so the generalist plays. Rules revision 136.

**Arms** (the generalist's knobs; "as hard as it goes"):

- `base`: the player as shipped (Domes from 20% of the cap; the Rationalist runs Theorize
  from 33% on one seat).
- `domes`: `cap_at=0`, a Dome whenever the pick reaches the cap's step.
- `dream`: `dream_tool=1,tool_at=0,tool_procs=8`: Dream is the tool for either axis, on up to 8
  seats from the run's start, and Meditation Gardens are bought as the Dome is, once Dream is
  open (they come first).
- `theorize` (Rationalist only, its tool): `tool_at=0,tool_procs=8`.
- `theorems`: `theorems=1`: the Abstract Theorems' tiers are the focus research once the
  table's research rows (the Dome's blueprints among them) are bought.

## Final player (366's: `rush_day=1400`, the Telescope rebuild off), 13 checkpoints

| ideology | arm | n | won | waves won | strength | Earth Tech (k) | credits (k) | runs | run days | Domes | Gardens | waves vs base | ET vs base | run days vs base |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| nationalist | base | 13 | 2 | 2.0 | 184 | 125 | 347 | 8.0 | 2605 | 30 | 0 | - | - | - |
| nationalist | domes | 13 | 0 | 1.8 | 165 | 105 | 376 | 7.8 | 2756 | 35 | 0 | -0.2 | -20.0 | +150.7 |
| nationalist | dream | 13 | 0 | 0.9 | 127 | 77 | 172 | 8.0 | 2493 | 10 | 10 | -1.1 | -48.0 | -112.6 |
| nationalist | theorems | 13 | 0 | 1.9 | 181 | 117 | 338 | 8.0 | 2602 | 31 | 0 | -0.1 | -7.5 | -3.6 |
| rationalist | base | 13 | 0 | 0.7 | 122 | 115 | 288 | 8.0 | 2448 | 26 | 0 | - | - | - |
| rationalist | domes | 13 | 0 | 0.8 | 117 | 106 | 349 | 7.9 | 2559 | 31 | 0 | +0.1 | -9.2 | +110.9 |
| rationalist | dream | 13 | 0 | 0.1 | 93 | 80 | 163 | 8.0 | 2358 | 11 | 8 | -0.6 | -35.0 | -89.7 |
| rationalist | theorize | 13 | 0 | 0.9 | 124 | 158 | 227 | 7.9 | 2620 | 20 | 0 | +0.2 | +43.2 | +171.9 |
| rationalist | theorems | 13 | 0 | 0.8 | 113 | 95 | 264 | 8.0 | 2351 | 21 | 0 | +0.1 | -19.5 | -97.1 |

Waves won per checkpoint (W: the mothership felled): [tools_by_checkpoint.txt](tools_by_checkpoint.txt).

## First pass: main's strong player (before `rush_day`), 5 checkpoints

| ideology | arm | n | won | waves won | strength | Earth Tech (k) | credits (k) | runs | run days | Domes | Gardens | waves vs base | ET vs base | run days vs base |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| nationalist | base | 5 | 0 | 1.2 | 139 | 119 | 266 | 8.0 | 2591 | 33 | 0 | - | - | - |
| nationalist | domes | 5 | 0 | 1.4 | 150 | 106 | 334 | 7.8 | 2734 | 36 | 0 | +0.2 | -12.4 | +142.9 |
| nationalist | dream | 5 | 0 | 0.6 | 103 | 78 | 148 | 8.0 | 2578 | 12 | 17 | -0.6 | -40.4 | -12.7 |
| nationalist | theorems | 5 | 0 | 1.4 | 152 | 120 | 282 | 8.0 | 2638 | 35 | 0 | +0.2 | +0.7 | +47.7 |
| rationalist | base | 5 | 0 | 0.2 | 113 | 125 | 266 | 8.0 | 2483 | 31 | 0 | - | - | - |
| rationalist | domes | 5 | 0 | 0.4 | 121 | 116 | 357 | 7.8 | 2606 | 36 | 0 | +0.2 | -9.1 | +122.9 |
| rationalist | dream | 5 | 0 | 0.0 | 82 | 75 | 149 | 8.0 | 2525 | 12 | 15 | -0.2 | -50.1 | +42.1 |
| rationalist | theorize | 5 | 0 | 0.2 | 110 | 148 | 179 | 7.8 | 2664 | 27 | 0 | +0.0 | +22.6 | +180.7 |
| rationalist | theorems | 5 | 0 | 0.0 | 111 | 106 | 238 | 8.0 | 2433 | 30 | 0 | -0.2 | -19.1 | -50.2 |
