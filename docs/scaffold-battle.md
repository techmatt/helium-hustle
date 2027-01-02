# The pacing scaffold: scouts and the arrival

Act 2's battle relations, split from [scaffold.md](scaffold.md) (the clocks, boredom and run
length), whose rules hold here too: relations, never values; **draft** marks a rule the engine
plays as a placeholder. Any item that changes a scout, fleet or arrival rule updates this page
in the same commit. `A` (the arrival day) and `days_per_year` are scaffold.md's, *The clocks*.

## Scouts (draft: the `scouts` module, 225)

Rules: [rules/scouts.md](rules/scouts.md). `S.` is `modules.scouts.params.`; the rows are
`configs/battle.json`'s. Years `t` count from the timeline's first wave (`Y_1`, the first row's
year of the `S.flights` table, 634).

- **Alert level** (226; 325). The bar's fill `f = min(1, f₀ + ∫g / S.concern_max)` from the
  timeline's first day (timeline 1's: the reveal), `f₀ = S.concern_start` (0), with
  `g = 365 · (τ · S.telescope_concern_per_day + S.concern_per_rank · rank · ρ + S.concern_per_scout_day · n + C.alert · w)`
  a year, `τ` 1 while the Telescope counts as completed, `ρ` the share of the calendar spent in runs
  (rank adds nothing on a retirement gap's days, 489: with runs of `D` days, `D / (D + gap)`), `n` the scouts here (no base rate since 325), `C.alert` what one Warn Earth run adds and `w` its paid runs a day (from timeline 2, 658), × `earth_concern_growth_mult` (the Cortex's and Society's track
  passive, `1 + lever.per_node ×` its nodes reached, 270; on a retirement's days also ×
  `gap_concern_growth_mult`); each scout's intel a day × `intel_growth_mult` (Fringe's track
  passive, `1 + lever.per_node ×` its nodes, a negative `per_node`, slows it; the levers:
  `content/earth_tech_tracks.json`). At the first wave (`t = 0`) the fill is
  `f(0) = 365 · S.telescope_concern_per_day · Y_tel / S.concern_max` (+ any Nationalist rank's
  share, rank 5 alone filling the bar in 15 years of runs), `Y_tel` the years the Telescope stood before it: ≈ 0.25 for a
  Telescope standing from a timeline's first day (`Y_tel = Y_1 − T.act2_year` = 40, the param's sizing, 658;
  timeline 1's always does), 0 with none. From there with one scout, full after
  `(1 − f(0)) · S.concern_max / g` years (658: ≈ 9.5 at `n = 1` with the Telescope, 13.7 without, sooner as later flights add
  scouts), so the bar fills by itself only about ten years into the scouts' forty. Warn Earth alone fills it in
  `S.concern_max / (365 · C.alert · w)` years: 36.5 at one run a day, for about 27,000 credits. Once `f` reaches 1, a faster `g`
  (`S.concern_per_rank` included) only shortens the ramp below.
  The early Telescope's worth is the ships built before the bar fills: about
  `K · (f(0)·Y_tel/2 + ramp saved) / c` more.
- **Fleet.** `K(y) = S.production_base + S.production_growth · y` ship points a year of Earth
  production in calendar year `y` since `T.start_year` (255; level multipliers multiply it: Total Mobilization, Industry's track passive `1 + lever.per_node ×` its
  nodes, achievement row 4's modifier, a Cortex talent, the Nationalist rank-10 passive, the Orbital Drydock's 5% a copy and shipments `1 + L / (100 · S.launches_per_percent)`, `L` the timeline's
  fullness-weighted launches, 270, no ceiling since 550), the same in every timeline but for those; the output is `K·f(t)`. With
  `c` the mean cost of the ships built (light and heavy by equal points, 542), at a full bar `r = K / c` ships a year; each takes
  `b = build_days / 365` years, its class's (255),
  so `N(t) ≈ ⌊r·(t − b)⌋`; a ramp from `f(0)` costs `r·(1 − f(0))·t_full / 2` ships.
  The bonus is a straight line in `L`, so it keeps growing with the economy (550).
- **Fire.** A ship's hull a year on a lone scout: `D = 365 · S.fight_seconds_per_day · cs ·
  d̄`, `cs` the combat strength (× ship tech, 250, and Aerospace's track passive, 270), `d̄` the ships' mean attack strength over targets
  (a scout is neutral, so color changes nothing). The read of scouts alone, fixed fleets, main against a branch
  (596, ~1 min): `fleets_read` in hh-core's `tests/scouts.rs`; of timeline 1's Earth with no help, `default_read` beside it (608).
- **A wave** of `k` scouts (what `S.scouts_max` leaves room for) coming at `a` splits the fleet `k` ways; by `a + T` each has taken
  `η · D · r · ((a+T)² − a²) / (2 · k)`, `η` the share of days ships sit on it (trips
  from Earth take the rest: a week or so of a life of a year or more since 596, so `η ≈ 1`). With `h = H / (D · r)` (`H`
  the row's hull, ship-years²), its kill time is `T = √(a² + 2·k·h/η) − a`. Intel is in neither (608), and a scout
  never leaves.
- **No target holds now** (Matt, 658): 608 took the least `S.fight_seconds_per_day` at which Earth's default fleet, timeline 1's
  with no help, just barely coped (`T` under the gap between waves). Slower alert and flatter yards leave that fleet
  weaker, accepted: the years before the scouts should count, and the fight is not resized. `T` falls as `a` grows and rises with `k` and with a Surveyor's `H`, and the last wave may simply lack the time before `A`.
  Whatever the player adds (`K`, `f`, `cs`, ships of their own) cuts `T`, and intel with it.
- **Intel** after a wave of `k` living `T` years: `k · T · 365 · S.intel_per_scout_day`;
  its rank `⌊intel / S.intel_per_rank⌋`. A rank is `S.intel_per_rank / (365 · S.intel_per_scout_day)` scout-years (654: small enough that
  a scout killed a few years sooner often saves one). Rounding down loses half a rank on average, `S.intel_rank_mult^½` of strength, and the
  curve itself is `S.intel_rank_mult^(1 / S.intel_per_rank)` per intel: changing both params together keeps it.

## Arrival (draft: the `arrival` module, 232)

Rules: [rules/arrival.md](rules/arrival.md); `R.` is `modules.arrival.params.`. Wave `i` (1
to 3) comes on day `A + (i − 1)·W`, `W = max(1, round(R.wave_gap_repairs · R.repair_days))`.
A ship mends `H / R.repair_days` a day, `H` its full hull, so between waves it gains
`R.wave_gap_repairs · H` (339: a small share, so a wave's damage carries into the next). The fleet a wave meets is
the last one's survivors plus `K·f·W / 365 / c` new ships. Intel at rank `n` makes the swarm
`σ · S.intel_rank_mult^n` strong (`σ` = `waves.swarm_scale`, 327: every wave's units, hull and
fire, and their estimate `W_i`, so the estimate below holds), with the same
units at every `n` (599), so `W_i` is its rank 0 value times `S.intel_rank_mult^n` and `T_i` holds at any rank. Targets (232's defaults; the read is `tests/arrival_read.rs`): timeline 1's own fleet
falls in wave 1; a fleet of every type a few times its size wins (in timeline 1, wave 2 respawns in the same battle after every clear, the battle's `gap_ticks` on, until
the fleet is gone, so `P_2 = 0` there whatever `ρ`; 299, 625). **Player-built ships** (299) add to `E` at their class's strength: a class's
flat price over its strength is its cost per strength
([rules/costs.md](rules/costs.md), *Projects*).
**Earth builds most of the fleet** (327, Matt; 550: how many, [rulings/battle.md](rulings/battle.md)),
and filling Alert is critical. Two closed-form levers: the light's price `m` (its row's credits and good; a heavy three
times it, AEGIS moved with them: the player's price per strength) and Earth's output `S.production_base`, `S.production_growth`:
over a timeline from `y₀` to `y₁` years since `T.start_year` a full bar makes `(y₁ − y₀) · (S.production_base + S.production_growth · (y₀ + y₁)/2)`,
so 658 flattened the curve at the same total by turning it about its midpoint. A ship's most credits a day are its price ÷ `fund_days` (rounded up to 5), so `m` never changes how long one
takes at its cap.

- **Fleet against wave** (278, 281, 555). A wave is met at the ratio `ρ = E / (T_i · W_i)` (`E` Earth's
  strength, `W_i` the wave's units' at intel, `T_i` its `threat`), `T_i` fitted so that an even fleet
  wins about half its fights at `ρ = 1`; the spread is the battle's own (no hidden fortune, 281). A ship's
  strength is `√(hull · fire)`, and `E` the soft mean of the three **colors**' strengths:
  `((I^p + A^p + C^p)/3)^(1/p)`, `p` = 2/3, each color 3 times its ships' sum: all of it at an even fleet, 0.82
  with two even colors, 0.58 with one alone, 0.62 for colorless ships. A heavy is 3.6 lights' strength for 3
  lights' points, a Picket worse than either, so `E` grows with production's points, faster
  once a heavy is open.
- **The three waves** (319). Winning wave `i` at `ρ_i > 1` leaves about `E·(1 − ρ_i^−e)^(1/e)`, `e` =
  `R.left_power` (2.4; 2 is the square law), plus repair and the gap's new ships; at rank 0 `T_1·W_1 : T_2·W_2 : T_3·W_3` is about
  130 : 155 : 180 (559, Matt: beating wave 1 shouldn't make wave 2 easy; 625, Matt: wave 1 1.3 times what it was, by its units, `T_1` kept), so waves 1 and 2 together
  take an even fleet of about 186 by the formula and all three about 234 (not played since 625; at wave 1's 100, 559 played both about 6% under
  the formula). Played, the even point sits near 1.07, 0.97 and 1.01
  of the three waves' shown strength (559: six even fleets of 6 to 24 ships; wave 1 at its size then).
  **A resize restates these numbers here, and in no other doc but its rules-history row**; what else moves with a wave's size:
  [rules/arrival.md](rules/arrival.md), *Resizing a wave*; how they are read:
  [experiments-costs-battle.md](experiments-costs-battle.md), *A wave's size*. Targets: in timeline 1 under 1 in 20 skilled careers win wave 1 (Matt, Dec 31; 625: his play
  decides; 1 of 96 did: [read](../experiments/results/625_own_ships_by_earth_tech_and_winnable_wave_one/README.md)) and none wave 2 (endless); the generalist first wins wave 1 in timeline 2 or 3 (Matt, Dec 9); the expert progresses visibly slower. **When the Resonator falls:** Matt's targets by skill are
  [rulings/battle.md](rulings/battle.md), *Wave strength for strong play*; `σ` is sized to them (545), the
  average player's first, and wave 3's own units kept it there when wave 2 grew (559). **The last sizing (Matt, Dec 30; 608)** moved
  `m` alone, to the dearest price at which about half of medium careers have first won by timeline 4 (skilled and casual are readouts), waves, yards
  and intel's rate as they were ([read](../experiments/results/608_scouts_never_escape_and_ship_price/README.md)). `m` is a strong
  lever: around a light of 60,000 credits, 4,000 of them (its good with them) moved that share by about 15 points. 665 set today's price from
  659's read, which had 658's rates and yards ([write-up](../experiments/results/659_sim_players_plan_timelines/README.md)).
