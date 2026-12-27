# The pacing scaffold: scouts and the arrival

Act 2's battle relations, split from [scaffold.md](scaffold.md) (the clocks, boredom and run
length), whose rules hold here too: relations, never values; **draft** marks a rule the engine
plays as a placeholder. Any item that changes a scout, fleet or arrival rule updates this page
in the same commit. `A` (the arrival day) and `days_per_year` are scaffold.md's, *The clocks*.

## Scouts (draft: the `scouts` module, 225)

Rules: [rules/scouts.md](rules/scouts.md). `S.` is `modules.scouts.params.`; the rows are
`configs/battle.json`'s. Years `t` count from the timeline's first wave (`S.first_year`).

- **Alert level** (226; 325). The bar's fill `f = min(1, f₀ + ∫g / S.concern_max)` from the
  timeline's first day (timeline 1's: the reveal), `f₀ = S.concern_start` (0), with
  `g = 365 · (τ · S.telescope_concern_per_day + S.concern_per_rank · rank · ρ + S.concern_per_scout_day · n)`
  a year, `τ` 1 while the Telescope counts as completed, `ρ` the share of the calendar spent in runs
  (rank adds nothing on a retirement gap's days, 489: with runs of `D` days, `D / (D + gap)`), `n` the scouts here (no base rate since 325), × `earth_concern_growth_mult` (the Cortex's and Society's track
  passive, `1 + lever.per_node ×` its nodes reached, 270; on a retirement's days also ×
  `gap_concern_growth_mult`); each scout's intel a day × `intel_growth_mult` (Fringe's track
  passive, `1 + lever.per_node ×` its nodes, a negative `per_node`, slows it; the levers:
  `content/earth_tech_tracks.json`). At the first wave (`t = 0`) the fill is
  `f(0) = 365 · S.telescope_concern_per_day · Y_tel / S.concern_max` (+ any Nationalist rank's
  share, rank 5 alone filling the bar in 15 years of runs), `Y_tel` the years the Telescope stood before it: ≈ 0.6 for a later timeline's day-0
  Telescope (`Y_tel = S.first_year − start_year` = 60, the param's sizing, 326), ≈ 0.4 for timeline
  1's from the reveal (40), 0 with none. From there with one scout, full after
  `(1 − f(0)) · S.concern_max / g` years (≈ 2.7 at `n = 1`, no Telescope). Once `f` reaches 1 well before the arrival, a faster `g`
  (`S.concern_per_rank` included) only shortens the ramp below, so it adds few ships: the
  lever saturates (283's per-rank sweep left the Nationalist's timeline-2 fleet unchanged).
  The early Telescope's worth is the ships built before the bar fills: about
  `K · (f(0)·Y_tel/2 + ramp saved) / c` more.
- **Fleet.** `K(y) = S.production_base + S.production_growth · y` ship points a year of Earth
  production in calendar year `y` since `T.start_year` (255; level multipliers multiply it: Total Mobilization, Industry's track passive `1 + lever.per_node ×` its
  nodes, achievement row 5's modifier, a Cortex talent, the Nationalist rank-10 passive, and shipments `1 + S.launch_bonus_max · L / (L + S.launch_bonus_half)`, `L` the timeline's
  fullness-weighted launches, 270), the same in every timeline but for those; the output is `K·f(t)`. With
  `c` the drawn ships' mean cost, at a full bar `r = K / c` ships a year; each takes
  `b = warships.build_days / 365` years, its type's (255),
  so `N(t) ≈ ⌊r·(t − b)⌋`; a ramp from `f(0)` costs `r·(1 − f(0))·t_full / 2` ships.
  (337: each ship's hull, fire and `c` × 3, so `r` is a third and `d̄` below three times: `D·r`
  and `h` hold, while `1/r`, the wait for the first ship, triples: wave 1's escape bound eases,
  and more of wave 2's scouts escape. 225's read, seeds 1-20: wave 2 destroyed 16 of 49, median
  4.0 years (main 22, 5.3); wave 3 46 of 49, 4.0 (main 44 of 53, 4.4). Picket and Cutter at
  0.6 on the fast role let wave 2 destroy only 11 and moved the first fall a timeline later.)
- **Fire.** A ship's hull a year on a lone scout: `D = 365 · S.fight_seconds_per_day · cs ·
  d̄`, `cs` the combat strength (× ship tech, 250, and Aerospace's track passive, 270), `d̄` drawn ships' mean attack strength over targets ×
  counter on the scout's row × the damage pairs fighting it (238).
- **A wave** of `k` scouts coming at `a` splits the fleet `k` ways; by `a + T` each has taken
  `η · D · r · ((a+T)² − a²) / (2 · k · m)`, `η` the share of days ships sit on it (trips
  take the rest), `m = S.intel_rank_mult^rank`. With `h = H / (D · r)` (`H`
  the row's hull, ship-years²), a scout escapes iff it lives `E = S.escape_years`.
- **The targets** (Matt, 225; timeline 1): wave 1 (`a = 0`, the bar at `f(0)`, `k = 1`) most likely escapes: `η·(E − b − 1/r)² / (2·m) < h` bounds it even
  at a full bar from the start; wave 2 (`a` = 7 to 9 years) falls in about 5:
  `(a+T)² = a² + 2·k·m·h/η` gives `T ≈ 5` at the mean `k`; later waves faster, as `N` grows
  linearly in `a` while `m` gains a rank only per `S.intel_per_rank / (365 · S.intel_per_scout_day · k)`
  years of a wave's life.
- **Intel** after a wave of `k` living `T` years: `k · T · 365 · S.intel_per_scout_day`;
  its rank `⌊intel / S.intel_per_rank⌋`.

## Arrival (draft: the `arrival` module, 232)

Rules: [rules/arrival.md](rules/arrival.md); `R.` is `modules.arrival.params.`. Wave `i` (1
to 3) comes on day `A + (i − 1)·W`, `W = max(1, round(R.wave_gap_repairs · R.repair_days))`.
A ship mends `H / R.repair_days` a day, `H` its full hull, so between waves it gains
`R.wave_gap_repairs · H` (339: a small share, so a wave's damage carries into the next). The fleet a wave meets is
the last one's survivors plus `K·f·W / 365 / c` new ships. Intel at rank `n` makes the swarm
`σ · S.intel_rank_mult^n` strong (`σ` = `waves.swarm_scale`, 327: every wave's units, hull and
fire, and their estimate `W_i`, so the odds below hold) and adds `min(R.intel_extra_cap, n · Σ R.intel_extra)` units a
wave. Targets (232's defaults; the read is `tests/arrival_read.rs`): timeline 1's own fleet
falls in wave 1; a fleet of every type a few times its size wins (from timeline 2: in timeline
1, wave 1 respawns in the same battle after every clear, the battle's `gap_ticks` on, until
the fleet is gone, so `P = 0` there
whatever `ρ`; 299). **Player-built ships** (299) add to `E` at their class's strength: a class's
flat price over its strength is its cost per strength
([rules/costs.md](rules/costs.md), *Projects*), times `P.ship_price_mult`.
**Earth builds most of the fleet** (327, Matt): at the arrival Earth's yards' ships are about
two-thirds or more of skilled's `E` and the player builds about 2-4 pre-337 ships' strength a
timeline (about 0.7-1.3 ships at 337's ×3; 339, #12549); with filling Alert critical. Two
closed-form levers: `P.ship_price_mult = m` (the player's price per strength, `P.` the
`projects` params) and Earth's output `S.production_base`, `S.production_growth` (255's curve
times 2 since 327). 327 moved them together; 339 moved `m` alone (Matt's option b of 337) to
bring skilled's own ships back into that band, the yards still building most of the fleet.

- **Odds** (278, 281). A wave at summary ratio `ρ = E / (T_i · W_i)` (`E` Earth's strength,
  `W_i` the wave's units' at intel, `T_i` its `threat`) is won about `P(ρ) = ρ^k / (1 + ρ^k)`,
  `k = ln 9 / ln R.ratio_for_90`, the spread the battle's own (no hidden fortune, 281):
  `R.ratio_for_90` is measured from the battle and set to match; `T_i` is fitted so that
  `P(1) = ½` holds for each wave. A ship's strength is `√(hull · fire) · worth` (319), and
  its `cost` that over a fixed points-per-strength (Picket and Cutter × 1.15), so `E` grows
  with production's points whatever the draw.
- **The three waves** (319). Winning wave `i` at `ρ_i > 1` leaves about `E·√(1 − 1/ρ_i²)` (the
  square law), plus repair and the gap's new ships; at rank 0 `T_1·W_1 : T_2·W_2 : T_3·W_3` is about
  100 : 112 : 215 (342's threats), so the mothership falls to a fleet well over twice wave 1's. Targets (Matt, Dec 9): the generalist never wins
  wave 1 in timeline 1 (endless), first wins it in timeline 2 or 3; the expert progresses visibly slower. **`σ` now (Matt, Dec 22; 448):** sized so skilled wins as many waves in
  timelines 2-4 as before 444 weakened its late rows: about the old `σ` × skilled's `E` now over
  `E` then, and a little less, since wave 3 needs twice wave 1's `ρ` and the old fleet's
  strength varied more. That stands in for the sizing that follows until Matt raises it. The mothership
  (Matt, Dec 11; 331): `σ` alone is sized against the strongest sim player (the hands-free
  set) so its median first fall is around timeline 4 and none falls it in timeline 2: the
  carried records, Focus and Insight must add to a timeline before `E` reaches wave 3's
  `T_3·W_3`. Skilled lands where that puts it.
