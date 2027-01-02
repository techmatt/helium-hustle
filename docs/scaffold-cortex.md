# The Cortex's pace

Part of [the pacing scaffold](scaffold.md) (split out in 362 for room): the relations that
size the Cortex's talent points. An item changing the Cortex's point price, Insight yield or
carry updates this page in the same commit. `A`, `t0`, `G` and `R` are scaffold.md's, *The clocks*.

Talent point `n` (0-based) costs `a·rⁿ` Insight (`a` = `cortex.point_base`, `r` =
`point_growth`), so `k` points cost `a·(rᵏ − 1)/(r − 1)` (rules/cortex.md). **Draft.**

- **Played days.** A timeline's played days are its calendar less its gaps:
  `P = A − t0 − (R − 1)·G`, `R` its runs (every timeline starts at `t0`, 2120: 598).
- **The conservative player** (Matt, Dec 30; 598; a target): one processor running only
  Introspect every played day, no yield bonuses, makes `P·y` Insight, `y` Introspect's yield, and earns
  about 5 points: `a·(r⁵ − 1)/(r − 1) ≤ P·y < a·(r⁶ − 1)/(r − 1)`. The two free points
  (`unlock_points`, Know Thyself's) are on top, and one point for each Earth Tech Axiom node
  held (513; up to five, gone with the timeline); a player who has them also gets the Hands-free runs row's one (532) and
  Clear Mind's three (664, gone with the timeline): [rules/cortex.md](rules/cortex.md).
- **What more Insight buys.** Far up the curve `k ≈ log_r(I·(r − 1)/a)`, so ×`r` the Insight buys one more
  point at any income: at `r` = 1.5 a +50% yield talent about returns its own point, and twice the Insight
  buys 1.7 points. Matt's timeline 1 (69,800 Insight) buys 9, 11 with the free two.
- **Rhetoric's Insight pick** (455; doubled in 497) adds `i` a positive ideology rank each played
  day (its row in [tables/talents.md](tables/talents.md)), no yield on it: at `y/i` ranks in all it
  matches a processor on Introspect. Logic's Run Simulations talent likewise adds a share of `y` a
  run. The conservative player holds no talent, so neither moves a target here.
- **The carry.** Each new timeline starts with `f·I*` Insight (`f` = `timeline_carry`, × 1.25 with the Hands-free timelines row (532), `I*`
  the Insight record, what one timeline made, its carry left out (534), times its timeline's wave bonus, 324),
  worth the most `k` with `a·(rᵏ − 1)/(r − 1) ≤ f·I*`. For a steady player `I*` is `P·y`, so the carry
  doesn't build on itself. For the conservative player it is worth about 2 points.
- **What a timeline spends** (598's read, 48 seeds a tier). A player's median peak from timeline 2 on is
  6 points spent at once for medium and skilled (one capstone), 9 for casual (one and part of a second
  branch), Earth Tech's and the free points included. It sizes any talent order. Read it as
  `falls[].cortex.peak_spent` in `hh-sim timelines --json`; a change to `a`, `r`, the yield or
  the carry needs it read again.
- A retirement cut or a shorter gap (`G`) adds played days, and so points, at the same `a`.

