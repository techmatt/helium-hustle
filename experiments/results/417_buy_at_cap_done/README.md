# 417: `buy` at its cap counts as done for `until done`

Rules revision 161. Matt's rulings (Dec 20) are in `docs/rulings/programs-blocks.md`, and the
rules as built are in `docs/rules/programs-blocks.md` (*Until done*) and `docs/rules/commands.md`
(step 4).

## What the engine did before

`execute` checked costs first (`Failed`) and the output cap second (`Skipped`). `until done`
counts both as not done, so it had no way to tell "at cap" from "no credits" for a `buy`. When a
step was both full and short of credits, credits won. Now a command group's `full_is_done`
(`content/command_groups.json`: on for `buy`, off for `promote`) checks the cap first and returns
`Done`. For `Nx` lines, `Repeat.full` counts the runs that hit the cap. The view's `at_cap` drives
the grip's words: "success: already full" and "partial: bought 1 of 3, at cap".

No shipped command outside `buy` makes an output with a cap (credits and science have none). So
"other commands past their cap stay skipped" has no live case. The test checks it with a copy of
Cloud Compute's row that makes Titanium instead.

## Browser check

`check.mjs`, run against `vite preview` (all checks ok):

- New game, 0 credits, Titanium 0/20, program `until done:` / `  buy titanium` / `idle`.
- Six days: the buy fails every pass ("failed: needed 15 Credits, had 0"), the tab shows
  `looping`, and `idle` is never reached.
- Grant Titanium to 20 (and 100 credits). On the next step the buy is `done` and the block ends.
  `idle` runs, the grip reads "success: already full", and credits go 100 → 101 (idle's pay; no
  credits paid for Titanium).

## Sim fallout (amendments #15815, #15819-#15821)

No sim loadout, scenario or player writes `until done`. The hands-off hand plays one as a single
true `if`, so the `buy` rule needs no re-tune. The content amendments do move the sim players.
This is the tier test's career, seed 1, 3 retirements, 8,000 ticks. Each cell is projects done
and Act 1 days.

| Content | casual | medium | skilled |
|---|---|---|---|
| main | 1, 5,812 | 2 (Archive), 5,977 | 2 (Archive), 4,176 |
| Storage Depot +30 Titanium alone | 1, 5,741 | 2, 6,307 | 2, 6,008 |
| Lunar Cartography 2,000/2,000/500 alone | unchanged | unchanged | unchanged |
| Archive's starting Propellant Synthesis alone | unchanged | unchanged | unchanged |
| Archive 3,000 credits + 1,000 science alone | 1, 5,812 | 1, 5,977 | 1, 4,176 |
| Market Cornering 5,000 credits + 200 circuits alone | tier test passed (numbers not printed) | | |
| all | 1, 5,741 | 1, 6,307 | 1, 6,008 |

- **Blueprint Archive's cost**: at 1,000 science, neither medium nor skilled finishes it. Their
  early Act 2 runs hold about 100 science, and a 12,000-tick budget doesn't change that for
  skilled. So all three tiers tie on projects and rank. On main only Act 1 length broke the tie,
  and casual's Act 1 was already shorter than medium's on seed 1 (5,812 vs 5,977).
- **Storage Depot +30 Titanium**: on seed 1 the skilled Act 1 goes from 4,176 to 6,008 days. The
  purchase traces diverge around day 626 and never rejoin, so this is a path ripple on one seed,
  not a measured trend. No paired-seed read was run.
- Matt (message #15878): keep the content, and re-baseline the tier test to casual ≤ medium ≤
  skilled on (projects, rank) with ties allowed and no Act 1 tie-break. A later sim item should
  teach the generalist to save science for the Archive, and then the test returns to strict order.
- The generalist, hands-off and econ pins moved and were re-copied with `set_pins.py`. The debug
  checkpoints were rebuilt.
