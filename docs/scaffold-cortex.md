# The Cortex's pace

Part of [the pacing scaffold](scaffold.md) (split out in 362 for room): the relations that
size the Cortex's talent points. An item changing the Cortex's point price, Insight yield or
carry updates this page in the same commit. `A`, `t0`, `G` and `R` are scaffold.md's, *The clocks*.

Talent point `n` (0-based) costs `a·rⁿ` Insight (`a` = `cortex.point_base`, `r` =
`point_growth`), so `k` points cost `a·(rᵏ − 1)/(r − 1)` (rules/cortex.md). **Draft.**

- **Played days.** A timeline's played days are its calendar less its gaps:
  `P = A − t0 − (R − 1)·G`, `R` its runs (a timeline after the first starts at `t0` = 0).
- **The conservative player** (Matt, Dec 8; 295; a target): one processor running only
  Introspect every played day, no yield bonuses, makes `P` × Introspect's yield Insight.
  The base is set so that buys 10 points: `a ≈ P·y·(r − 1)/(r¹⁰ − 1)`, `y` the yield, `P`
  measured on the sim player's timelines 2 and 3, rounded to a clean number no higher (so the
  10th point is reached). `unlock_points` is on top, and one point for each Earth Tech Axiom node
  held (513; up to five, gone with the timeline).
- **Rhetoric's Insight pick** (455; doubled in 497) adds `i` a positive ideology rank each played
  day (its row in [tables/talents.md](tables/talents.md)), no yield on it: at `y/i` ranks in all it
  matches a processor on Introspect. Logic's Run Simulations talent likewise adds a share of `y` a
  run. The conservative player holds no talent, so neither moves a target here.
- **The carry.** Each new timeline starts with `f·I*` Insight (`f` = `timeline_carry`, × 1.25 with the Hands-free timelines row (532), `I*`
  the Insight record, what one timeline made, its carry left out (534), times its timeline's wave bonus, 324),
  worth the most `k` with `a·(rᵏ − 1)/(r − 1) ≤ f·I*`. For a steady player `I*` is `P·y`, so the carry
  doesn't build on itself. The target: at least a few points carried (about 3).
- **What a timeline spends** (449's read). A player's median peak is 8 to 10 points spent at
  once from timeline 2 on (casual from 3): one capstone (6 points) and part of a second
  branch, seldom two capstones (11). It sizes any talent order. Read it as
  `falls[].cortex.peak_spent` in `hh-sim timelines --json`; a change to `a`, `r`, the yield or
  the carry needs it read again.
- A retirement cut or a shorter gap (`G`) adds played days, and so points, at the same `a`.

