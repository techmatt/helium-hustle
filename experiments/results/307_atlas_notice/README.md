# 307: ATLAS notices the player at epic land

Rules revision 112. ATLAS's land-bought Attention (306) is replaced:

- **Notice.** In Act 2, he notices the player the first day the land owned passes
  `atlas_notice_land` (X). The first notice in a career brings his story card.
- **Strength.** It follows the land owned past a wake share of X, and is 0 before the notice.
- **Attention.** It is strength × (1 − calm), with no decay.
- **The ask.** It follows his strength.
- **Calm.** A settling account sets the calm from the share of the asks paid.
- **Actions.** All three are shares (Land rush, Grid disruption, Lunar fracking), and they linger.

Rules: [docs/rules/atlas.md](../../../docs/rules/atlas.md). Rulings:
[docs/rulings/adversaries.md](../../../docs/rulings/adversaries.md).

## The measure: the fleet the player directly makes

`hh-sim timelines --json` now writes each timeline's `fleet` (`crates/hh-sim/src/timelines/player_fleet.rs`):

- **The whole fleet.** Earth's fleet at the arrival is its yards' ships plus the player's own
  (Ships-group and AEGIS project completions), all at the combat strength.
- **Earth's own part.** This is the yards' ships at the points Earth's calendar curve alone gives:
  `units_yard × points_base / points`. The points that shipments' launch factor and Earth Tech's rows
  add are excluded. It is counted at the base combat strength, so ship tech counts as the player's.
- **The player's part.** `player_made` is the rest: the whole fleet less Earth's own.
- **Counted as Earth's.** The bonus ship and Earth Tech's ship-type unlocks: no counterfactual draw is played.

The bars use `player_made` over the timelines from the first one he noticed the player in
(per seed, the earlier of the two ATLAS arms), paired by seed and timeline.

## Arms and scripts

- **Ignore:** the generalist with `--knobs appease=0`.
- **Pay:** the generalist's default, which pays 120% of the ask. Full calm comes at
  `calm_max / calm_per_ask` ≈ 111%.
- **Inert:** `atlas_notice_land` set to 1e8, so he never notices.

Each career runs 8 timelines (`hh-sim timelines --seed S --timelines 8 --json`).

Scripts, all run from the repo root; each writes to `out/307_atlas_notice/runs/`:
- `arms.py` plays the arms.
- `bars.py IGN PAY INERT` builds the table.
- `parts.py` gives what moved: ships, launches and units.

## The fresh read: the bars

72 fresh seeds (4219-4290), 8 timelines a career, all three arms on the shipped build.
That makes 423 paired timelines from each seed's first notice on. Most seeds are first noticed
in timeline 3; 13 in timeline 4 and 4 in timeline 2. The output is [fresh_bars.txt](fresh_bars.txt),
and the rows are in [fresh_rows.csv](fresh_rows.csv) (from `rows.py`).

| timeline | n | ignore | pay | inert | ignore vs inert | pay vs inert |
|---|---|---|---|---|---|---|
| 2 | 4 | 174.5 | 174.5 | 174.5 | 0.0% | 0.0% |
| 3 | 59 | 229.5 | 247.4 | 250.1 | -8.2% | -1.1% |
| 4 | 72 | 228.1 | 257.6 | 280.9 | -18.8% | -8.3% |
| 5 | 72 | 234.4 | 271.0 | 298.4 | -21.5% | -9.2% |
| 6 | 72 | 234.7 | 262.6 | 272.6 | -13.9% | -3.7% |
| 7 | 72 | 230.7 | 250.8 | 233.5 | -1.2% | +7.4% |
| 8 | 72 | 225.8 | 234.0 | 214.4 | +5.3% | +9.1% |

The values are the player's fleet (`player_made`, mean per timeline).

| bar | all 423 timelines | up to each seed's first win (289) |
|---|---|---|
| ignore vs inert (bar: -15 to -25%) | **-10.8%** (SE 1.2): missed | -18.0% (SE 0.6): met |
| pay vs inert (bar: within ~5%) | **-1.7%** (SE 1.3): met | -7.1% (SE 0.5): missed by 2 points |
| pay vs ignore, against the Insight paid | **+10.1%** (SE 1.1) vs **4.9%** of Insight: met | +13.3% vs 4.9%: met |
| timelines won (ignore / pay / inert) | 8 / 35 / 62 | |

Earth's whole fleet moves less: ignoring costs 4.9% and paying gains 1.1%.

**Wins confound the late timelines.** A won timeline ends in a reset, as a fall does. After a
win, the generalist's next timelines make a smaller fleet. Inert's player fleet peaks at 298 in
timeline 5, then falls to 214 by timeline 8, as its wins pile up (62 timelines won, against 8
for ignoring). So in timelines 7-8 the arms that won less read higher, and the all-timelines
mean understates what ignoring him costs. The second column cuts each seed at the first
timeline any arm won, usually inert's. That cut has its own bias: it keeps the timelines where
inert is strongest relative to the others.

The wins tell the goal's story directly. Ignoring him cuts the timelines won from 62 to 8, and
paying keeps 35.

**Ignoring misses its bar on the literal read.** The driver is the self-limit (above), and it
showed through every size I tried. On the pre-win read ignoring sits inside the band. Paying
is then 7% short of inert. That gap is the Insight paid (4.9%), plus the days before an
account settles, when he hits at full strength.

A check: one inert career replayed on the final build (seed 4219) matches the earlier batch's,
timeline for timeline. That batch was played before the diff-review fixes to the generalist's rate.

## Tuning: each choice and its read

Tuning ran on spent seeds 4031-4036, later 4031-4042, with 8 timelines a career. Between arms
the careers diverge chaotically: an ATLAS made toothless still moved one timeline's player
fleet by ±12-22%. So 6 seeds read an arm's mean to SE ~4.5%, and 12 seeds to ~2.7%.

**X = 120.** At three quarters of the second-to-last run, the generalist owns a median of 120 land
over timelines 4-8 (range 75-180). The generalist is the skilled tier. Land comes in steps of 15, so the
first notice comes at 135, in timeline 3 for most seeds (4 for some). A run's peak land is well
above its three-quarter mark, so timeline 3 can already pass it.

| round | change | ignore vs inert | pay vs inert | finding |
|---|---|---|---|---|
| c1-c2 | 306's sizes on the new driver | ~-2% | ~-2% | noise |
| c3-c4 | absolute effects ×2-10 | ~-10% | ~-10% | pay did no better than ignore: his first action landed the next day, before any payment |
| c5 | a countdown before his first action; calm 0.9 per ask, cap 1 | ~-10% | ~-10% | the ask (0.02 × strength) outran in-run Insight income (~0.8 a day), so calm fell; a part payer lost the whole grid, then the Introspect Insight that paid him |
| c6 | actions as **shares** (grid, fracking); ask 0.01 | X=140: -9% | -7% | X=120 read as noise |
| c3z | a toothless ATLAS (control) | -0.3% | | per-timeline chaos ±12-22% |
| c7 | extreme sizes, ignore only | X=120: -4%, X=100: -25% | | **strength limits itself**: damage cuts land, which cuts strength |
| c8b | effects **linger**: grid fade 0.1, land rush fade 0.2, fracking 3000 days; wake 0.6 | -13.4% (SE 4.5) | -7.1% (SE 5.2) | a run's damage now carries into the next run |
| c9 | c8b sizes ×1.5 (12 seeds) | -13.1% (SE 2.8) | -6.9% (SE 2.5) | pay beats ignore by 7.1%, against 5.2% of Insight paid |
| **c10 (shipped)** | c9 sizes ×2 (12 seeds) | **-14.1% (SE 2.7)** | **-5.0% (SE 2.4)** | pay beats ignore by 10.6%, against 4.9% of Insight |

Notes on the tuning reads:
- c1-c10 were read with the generalist paying 125% of the ask, before its zero-ask fix (below).
- The Insight shares in the c9 and c10 rows were figured before the read counted paid Insight
  as gained (a diff-review fix).

**Why ignoring stops near -14%.** Raising sizes 3× from c8b moved ignoring by about a point. The
cause is the strength curve, which follows today's land owned. His Land rush and fracking cut the land
the player buys, which cuts his strength, so he limits himself. Lowering X past the ruling's anchor
(X=100) reached -25%, but it notices a median player in timeline 2: not "epic land". An option
for Matt, in the report: hold strength at the run's peak land past the wake share.

**Appeasement fit.** The ask is `ask_per_attention` (0.01) × strength, kept under in-run Insight
income. An account settles once paid up, or after `atlas_backlog_days`. Its share of the asks paid
sets the calm: `min(calm_max, calm_per_ask × paid / asked)` = `min(1, 0.9 × share)`.
- Paying exactly the ask holds off 90%.
- Paying about 111% or more holds him off entirely.
- Paying part buys part of the calm.

**Generalist.** It pays 120% of the ask once Insight is open (`appease`, a knob).

The diff review found one bug in its play. With no ask (a new run's land below the wake share), it set the
rate to a fixed 0. It looks again only every 1-10 days, so once land grew it paid nothing and
the calm fell to 0 until its next look. Now a zero ask leaves the rate following the ask.
