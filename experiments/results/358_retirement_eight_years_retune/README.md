# 358: retirement gaps of 8 years, and the re-tune

Dated write-up (2026-12-14, rules revision 133).

## Inventory: what reads the gap, runs through it, or is paid per run

**The gap's length.** `career.gap_days` (2920 since 358; was 1825), less a year per
`retirement_years_cut` (Serenity, 1 year), × `gap_days_mult` (Fringe R11 ×0.6, achievement row
2 ×0.9), in `career::gap_len`. Read by `career::gap` (the fades), `timeline::on_retire` (the
calendar), the view's `retire_years` and next-run-year preview (`view/saga.rs`, so the
Timeline intro's `{years}` follows), `cortex_read`, and the autopilot test's calendar check.
The Act 1 end's retirement runs the same gap with no calendar: only the fades.

**Fades through the gap (moved by 358, ×1.6 slower so a retirement fades as before):**

| system | before | after |
|---|---|---|
| ideology carried scores | `half_life_days` 365, gap-only | 584 (= 365 × 1.6): 2920 / 584 = 5 halvings, as 1825 / 365 |
| speculators' Attention | `speculator_decay` 0.002 a day, played and gap alike | gap days keep `(1 − decay)^(1 / gap_fade_slow)`, `gap_fade_slow` 1.6 (new, attention module) |
| ATLAS's effects (Land rush, Grid drain, fracking days) | the played day's fade at his `slow` | gap days at `slow × gap_fade_slow` |
| speculators' count | drops to what the Attention holds | unchanged rule (reads the faded Attention) |
| Low profile's Attention clear | clears at the gap's end | unchanged (no time in it) |

No other gap-time decay exists: Friends Everywhere's ×2 half-life and the Cortex's
`ideology_gap_decay_mult` and `attention_decay_mult` multiply on top as before.

**Systems that run per calendar day through the gap (not moved per year; each retirement now
gives 8 years of them, not 5):** Earth Tech's passive and project growth per day
(`earth_tech::gap_day`, upgrades reached); scouts (waves, escapes, `scouts::day` with
`in_gap`) and Earth concern, the alert bar (with the talents' `gap_concern_growth_mult`);
shipyard output and the warships it builds (calendar-year production); the chronicle (display).
The gap still stops on the arrival's eve and is 0 from the arrival.

**Paid or granted per run (none reads the gap; each is worth less per calendar year now,
since a timeline fits fewer runs: R ≤ 80/8 + 1 = 11 in timeline 1, was 17):** starting
credits (`credits_bonus_fraction` of the best run's credits; timeline 1's first runs from
Act 1's 5,000 record), the Blueprint Archive (2,000 credits, 300 science: blueprints as
starting research, Blueprint research −20%), the Foundation Grant (starting buildings), the
Universal Research Archive (research kept), 100 starting science (a `forever` project),
carried Insight, the Cortex's start-of-run talents and queued plan, boredom resilience and Buy
Power from career bests, a super timeline's carry, the startup program.

**Sim player rules that assume the gap.** The generalist (`strong` and every tier) retires
when nothing has moved for `stale_days` (400), which in practice never fires before boredom's
cap: Act 2 runs end at the cap. Its `boredom_price` values a point of boredom as a day of the
run (it names "the years-long gap" but reads no gap length). The author and hands-off players
retire stale the same way. The autopilot test's calendar check reads `gap_len`. No player
rule reads the gap's length or plans per-run goals against it.

## Untuned: the 8-year gap alone

`strong`, two timelines, tuning seeds 5323-5346 (24 paired), main d294a59 vs the rules
change: Artificial Cognition +14, Feed the Yards +13 (timeline 1), Earth's Armada +8
(timeline 2); Lunar Frontier, First Encounter and Act 1's Telescope tick unmoved. Runs per
timeline 9 → 7 and 10 → 8.

**Why the medians jump.** Quests land at run boundaries, and a run plus its gap is now about
11.5 calendar years (was about 8.5): a quest that slips by one run slips by a whole cycle, so
the ±3-year bar is met or missed by whole runs, not by a gentle drift. The first Act 2 run
starts at the timeline's year, so Lunar Frontier (in run 1) and First Encounter (the
arrival's date) cannot move.

## Levers tried (tuning seeds 5323-5346; move in years against main, quests got of 24)

| arm | AC1 | FtY1 | EA2 | note |
|---|---|---|---|---|
| untuned | +14 | +13 | +8 | |
| `stale_days` 4000, `tool_procs` 2 | +14 | +13 | +8 | no effect (runs end at boredom's cap) |
| `fund_share` 80 | +14.5 | +9 | +11.5 | Telescope moved on 21 seeds |
| `max_gap` 5, `table_hold` 0 | +14/+25 | +19/- | +9/- | Act 1 moved; worse |
| `tool_at` 10 | +14 | +13 | +13.5 | |
| `payback` 200 | +14 | +9 | +8 | |
| `proj_payback` 100-1000 (new knob) | +15 | +7 | +9.5 | |
| `scope_first` (new knob) | +14 | +13 | +9 | |
| `credits_bonus_fraction` 0.08 | +4 | +7 | +8 | |
| **`credits_bonus_fraction` 0.1 (shipped)** | **+3** | **−2** | **+8** | |
| `credits_bonus_fraction` 0.12 | +3 | −4 | +8 | |
| `credits_bonus_fraction` 0.25 | +3 | −4 | +6 | far past a 0.02 game's starts |
| 0.1 + `funnel_day` 300, `stale_days` 800, `ships` 2, `pg_run` 12 | +3 | −2 | +7 to +8.5 | |
| 0.1 + `act2_rank` 0 / 4 / 5 / 7 | +3 | −2 | never / +9 / +7 / 11 of 24 | |
| 0.1 + `act2_rank` 5 + `proj_payback` 100 | +2 | −6 | +6 | FtY past the bar |
| 0.1 + `introspect` 20, `idle_ships` 0 | +3 | −2 | +16 / +8 | |
| 0.1 + `dome_proj` (knob, dropped) | +3 | −2 | +8 | timeline 2 is not under a project aim |
| 0.1 + `save_all` (knob, dropped: Fund pauses while saving for any building) | +3 | −2 | +7 | +7 with `scope_first` or `proj_payback` too |
| `grant` (knob, dropped) | +28 | +20 | +6.5 | |
| Earth Tech gap rate ×2-3 (trial param, dropped) | erratic | | | AC +26 at ×2, −7 at ×2.5 |

Shipped: `credits_bonus_fraction` 0.02 → 0.1 (starting credits a tenth of the best run's,
500 from Act 1's 5,000 record), no sim player change.

## Fresh confirm (seeds 5371-5394, 24 paired; main d294a59 vs b3445ad)

| quest | timeline | before | after | move | within 3 y | after earlier / later / tied |
|---|---|---|---|---|---|---|
| Telescope (Act 1 end, tick) | - | 3510 | 3510 | +0 | yes | 0 / 0 / 24 |
| The Lunar Frontier | 1 | 2122 | 2122 | +0 | yes | 0 / 0 / 24 |
| Artificial Cognition | 1 | 2166 | 2169 | +3 | yes | 4 / 20 / 0 |
| Feed the Yards | 1 | 2174 | 2171 | −3 | yes | 9 / 15 / 0 |
| Earth's Armada | 2 | 2179 | 2186.5 | +7.5 | **no** | 2 / 22 / 0 (23 of 24 got it) |
| First Encounter | 2 | 2200 | 2200 | +0 | yes | 0 / 1 / 23 (23 of 24) |

Runs per timeline (median, min-max): timeline 1 9 (8-10) → 7 (7-7); timeline 2 10 (10-10) →
8 (7-9). Silence the Resonator is reached on neither side within two timelines.

**Why Earth's Armada misses.** Timeline 2's fleet is built over fewer played years: about 20%
fewer, since 8 runs of play fit where 10 did. On seed 5323's traces the timeline makes less
Earth Tech (88k vs 116k), launches less (80 vs 93) and earns less (235k vs 311k credits), so the
Industry rows that multiply yard output come later, and the fleet at arrival is weaker (115 vs
157). Starting credits help timeline 1's quests (whose runs are short of a building or two)
but not a fleet whose output is set by played years. `strong`'s timeline 2 runs are also weak
on their own: one waits about 500 days for a launch pad while Fund takes the credits for the
rank, but pausing Fund for it (`save_all`) gained a year, not a run. Closing the gap would
take a timeline-2 fleet lever (the Industry multipliers on yard output, or what the yards
build through a gap's years), which is a rules call, not a sim or per-run economy one.

Reads: `out/keep/358_retirement_eight_years_retune/` (`fresh_*`, `pick_*` jsonl);
`measure.py BEFORE AFTER` prints the tables above.
