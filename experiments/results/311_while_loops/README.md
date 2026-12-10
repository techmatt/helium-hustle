# 311: `while` loops, and the hands-free earner rewritten with them

Matt (Dec 9): a `while` block in the program language, so programs say "do this until that"
instead of tuned repeat counts. Rules: [docs/rules/programs.md](../../../docs/rules/programs.md),
*Blocks* and *Loops*; rulings: [docs/rulings/programs.md](../../../docs/rulings/programs.md).
Rules revision 114 → 115.

## The browser check

`check.mjs` (run against a `vite preview`; its output: [check_log.txt](check_log.txt)): Act 2 by
cheat, tab A gets

```
while credits < 1000000
  if energy < 1%
    sell cloud compute
  else
    sell cloud compute
build solar panel
```

typed in Text mode: no red or amber line; Blocks mode shows the `if`/`else` nested in the
`while`, its command rows two deep. Three days short of credits: the tab's light shows ↻ and
its hover `looping: while credits < 1000000 (line 1)`. Credits granted past the mark: that
day's step leaves the body (no ↻), the next runs `build solar panel`, the next reads the
`while` false and jumps its body, the nested `if`, `else` and their lines with it. All ok.

## Several processors

`Program.entry` and `step` are the program's one pointer; `interpreter::run` has each running
processor call `step` in turn from it. Several processors on a program play it exactly as one
processor taking that many steps a day, so a `while` checks after every one of them whoever
takes it (`tests/loops.rs`, `several_processors_share_one_pointer_through_a_while`).

## The earner

296's earner and the rewrite (`configs/sim/handsfree/earn.txt`, notes aside):

```
if credits < 3000                 while credits < 3000
  20x cloud_compute                 sell cloud compute
fund aegis all                    fund aegis all
10x introspect                    while credits >= 3000
                                    introspect
```

`handsfree --timelines 8` (score: timelines to destroy the mothership, 9 = no win in 8; when
nothing wins, the wave-1 ratio and the fleet are the measure, docs/handsfree.md). Candidates in
`farm/`, farmed with `farm-seeds` from this commit.

**Tuning, seeds 1-6** (means):

| Earner | Score | Waves won | Wave 1 | Fleet (t2 on) | Credits a run | Insight record |
|---|---|---|---|---|---|---|
| 296's (`old`) | 9.00 | 0.17 | ×0.672 | 125.2 | 24,317 | 50,953 |
| `while`, introspect while ≥ 3000 (`a_rich`, shipped) | 9.00 | 0 | ×0.653 | 120.2 | 23,655 | 52,657 |
| `while`, introspect while > 1000 (`b_band`) | 9.00 | 0 | ×0.658 | 118.7 | 23,792 | 56,082 |
| `while`, one introspect a pass (`c_once`) | 9.00 | 0 | ×0.635 | 118.0 | 17,750 | 18,065 |

**Final read, fresh seeds 4351-4362** (paired, after the diff review's fix: a `while` whose
body is all free lines, Introspect still locked, say, now ends when its condition turns
false; before, it held the pointer for the rest of the run):

| Set | Score | Waves won | Wave 1 | Fleet (t2 on) | Credits a run | Insight record |
|---|---|---|---|---|---|---|
| 296's earner | 9.00 | 0.08 | ×0.662 | 125.2 | 24,523 | 51,094 |
| the `while` earner | 9.00 | 0 | ×0.666 | 122.8 | 23,613 | 53,576 |

- **The score does not get worse:** 9.00 against 9.00, wave 1 ×0.666 against ×0.662. The
  fleet is 2.3 lower (−1.9%; per-seed differences −10 to +19, SE ~2.3: about 1 SE). The
  `while` earner introspects more (its Insight record +5%) and sells a little less (−4%).
  The one wave won is 296's earner's on seed 4357.
- Seeds 1-6 play identically before and after the fix: the stuck case never arose in these
  careers (Introspect is open by the time credits pass 3,000).
- **The first final read, seeds 4339-4350, ran before the fix** (voided; the same picture:
  9.00 = 9.00, wave 1 ×0.678 against ×0.677, fleet 122.8 against 125.7). Its paired third
  side, main's set at 1edce00 with `farm-seeds --at`, printed the same table as 296's earner
  on this branch, seed for seed: 311's engine leaves a program without `while` playing as
  before.
- **No set wins any more** (score 9 on all 18 seeds): 296's set destroyed the mothership in
  timeline 2 (fleet ~500). It is not 311's engine: main's set at 1edce00 and 296's earner
  on this branch print the same tables, seed for seed. 310 (commands' credits pay
  `half / (half + sold)` in Act 2) landed after 296's tuning; the set has not been retuned.
- 296's earner is kept in `farm/old/` (the shipped one replaced: not worse).

Per-seed figures: `out/keep/311_while_loops/` (the farm's `.jsonl` reads and `summary.txt`).
