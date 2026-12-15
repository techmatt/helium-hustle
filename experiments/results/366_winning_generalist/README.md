# 366: a generalist that wins timelines

Dated write-up (2026-12-14, rules revision 136, unchanged: no rules, config or content number
moved). Two changes to the generalist, in every tier: `rush_day=1400` (from run day 1400 of
an Act 2 run with a ship class open, the ship takes its most a day and idle credits wait for
it) and the Telescope's rebuild off by default (`telescope=0`; 326's knob kept). Live
autoplay's default player is `strong`, so it plays them now.

## The trace (365's hypothesis, checked)

365 read the gap as Earth's yards (~85% of strength, following Aerospace rows). On 365's tuning
seeds (5471-5494, 8 timelines) the yards are not the gap: at timeline 4 (the cleanest
compare, before the set's winners stop) the set's yard points are main strong's (49.8 against
50.5 million) and its shipyard and ship-tech levers the same (×2.1, ×1.14-1.15); its yard
strength reads higher on draws and survivors (122 against 115). The gap is **the player's own
ships**: from timeline 4 the set fields ~36 strength of its own (2.6 Cutters), main strong 16
(1.1). And it is not income: main strong *earns more* (284k credits a timeline against the
set's 220k) but spends ~75k on buildings (Domes, Depots, labs) and, past `ship_day`, sends
its idle credits to Earth Tech as science, so ~35% of its credits reach ships to the set's
~65%. The set funds its Cutters `all` once its fixed, small economy is built and credits pile
past 10,000. Per-timeline rows: [tuning_by_timeline.txt](tuning_by_timeline.txt).

## Tuning (strong, seeds 5471-5494 reused, 8 timelines)

Full table: [tuning.md](tuning.md) (`tab.py`). Strength is the fleet at the arrival, paired
against main's strong on the same seeds:

| arm | careers felling it | strength paired (SE) | ship credits | read |
|---|---|---|---|---|
| main strong | 0 of 24 | - | 89k | |
| one class only (no 4/5 band) | 0 | −1.1 (1.8) | 88k | the stranded Dreadnoughts are small |
| `ship_day=900` | 0 | −2.8 (2.7) | 86k | stopping growth sooner frees nothing: the idle credits go to science |
| ship `all` past 5,000 credits | 0 | −24.3 (2.8) | 84k | launches 97 to 69: the drain starves the run |
| `rush_day=600` / 1000 / 1200 | 0 / 2 / 0 | −50.1 / +8.9 / +11.1 | 89k / 138k / 142k | 600: launches 34 |
| **`rush_day=1400`** | **2** | **+14.8 (2.6)** | **145k** | Earth Tech unhurt (117k against 115k) |
| `rush_day=1600` / 1800 | 0 / 1 | +13.1 / +11.4 | 136k / 130k | |
| the rush on credits alone (1000, 800) | 0 / 0 | +6.4 / −4.7 | | |

On top of `rush_day=1400` (paired against it): **no Telescope rebuild +7.3 (SE 3.0), 4 of 24
careers, own ships 2.18 to 2.76** (365 read it −2.0 without the rush: its 10k a timeline is
now a quarter Cutter); `cap_at=10` −3.8; `ship_day=1000` +1.8. The hands-free set on these
seeds: 13 of 24 careers. The arms that needed code and read flat were removed (`ship_all`,
`one_class`, `rush_credits`).

## Fresh read (seeds 5543-5590, 48 careers, 8 timelines)

Branch 1fa987ab against main e53f0aec6f (`farm-seeds --at`); timelines 2-8 (timeline 1 is a
certain loss). All rows: [fresh.md](fresh.md); per timeline: [fresh_by_timeline.txt](fresh_by_timeline.txt).

| player | careers felling the mothership | timelines won | first fall (median) | waves won | strength | own ships | ship credits | Earth Tech |
|---|---|---|---|---|---|---|---|---|
| **new strong** | **10 of 48** | **11 of 336** | t5.5 | 630 | 154.7 | 2.82 | 174k | 114k |
| hands-free set | 7 of 48 | 7 of 315 | t5 | 439 | 137.5 | 1.74 | 108k | 111k |
| main strong (the autoplay before) | 0 of 48 | 0 of 336 | - | 566 | 126.6 | 1.09 | 86k | 115k |
| new skilled | 0 of 48 | 0 of 336 | - | 580 | 132.3 | 2.04 | 130k | 106k |
| new medium | 2 of 48 | 2 of 336 | t6.5 | 599 | 135.3 | 2.10 | 140k | 107k |

- **New strong against the set:** 10 careers against 7 (both 3, strong alone 7, the set
  alone 4). The set stops at its first win, so its "timelines won" counts at most one a career
  and it plays fewer timelines (315): careers felling it is the like-for-like column. Its
  strength and waves read low beside the generalist's for the same reason (its winners leave).
- **New strong against main strong:** strength +28.2 (SE 2.7), timelines won +0.23 a career
  (SE 0.07), own ships 1.09 to 2.82, launches and Earth Tech level. It beats the autoplay it
  replaces, so it is live autoplay's default (`strong` is that default since 354).
- **Skilled against medium (part 3): not met.** Skilled 0 timelines won, medium 2; strength
  medium +2.9 (SE 1.9). They remain one player at two look rates.
- **Strong against skilled:** +22.4 strength (SE 2.2), 10 careers against 0. The only
  difference is `table_hold=1` (354, strong's alone: the Blueprint Archive leaves the
  target's credits, so Act 2's first runs grow while it funds). Beside the rush it is worth
  more than 354 read. Moving it into every tier changes skilled and the checkpoints (ruling
  354): asked Matt (`questions/helium-hustle__366_winning_generalist__1`), kept strong-only.

## Part 3 with `table_hold=1` in both tiers

[part3.md](part3.md). On fresh seeds 5591-5638 (48 careers, 8 timelines, at f3bd2066), both
tiers given `--knobs table_hold=1`: **skilled fells the mothership in 11 of 48 careers (11
timelines won), medium in 0**; paired, skilled +0.23 timelines won a career (SE 0.06) and
+6.5 strength (SE 2.7). With the hold, skilled plays like strong (10 of 48 on 5543-5590);
medium's sparser looks don't turn the held credits into ships in time. The tuning seeds read
the same way (skilled 4 careers, medium 0, with the hold; 1 and 0 without). So part 3's bar
is met when the hold is in every tier, which is Matt's call (ruling 354); as shipped it is
not. The candidate, not applied: [candidate_table_hold_all_tiers.patch](candidate_table_hold_all_tiers.patch)
(the knob's default to 1; applying it also wants `STRONG_KNOBS` emptied or left redundant, the
354 docs lines updated and `cargo test-all` to rebuild the checkpoints).

## Part 2: the boredom tools from late, successful checkpoints

[tools.md](tools.md). Checkpoints: the 13 hands-free careers that won on the tuning seeds,
saved as the winning timeline ends (every record at its career best), played one timeline per
arm by the final generalist, each tool as hard as it goes. Per timeline, paired with the same
checkpoint's base:

| tool | Nationalist | Rationalist | pays? |
|---|---|---|---|
| Domes on always (`cap_at=0`) | waves −0.2, Earth Tech −20k, runs +150 days, 0 falls (base 2) | waves +0.1, ET −9k, runs +110 days | no past the default (Domes from 20% of the cap): longer runs, more credits (+30-60k), less Earth Tech, no more waves |
| Dream with Meditation Gardens | waves −1.1, ET −48k, credits halved | waves −0.6, ET −35k | never at this economy: credits halve (8 seats on Dream), Gardens displace Domes (10 against 30) |
| Theorize (Rationalist) | - | waves +0.2, **ET +43k**, runs +170 days, credits −61k | yes, in Earth Tech: the one tool that pays; worth running hard |
| Abstract Theorems (focus) | waves −0.1, ET −7.5k | waves +0.1, ET −20k, runs −97 days | no: runs end in the last phase's first year, before escalation counts (365), so the science buys nothing |

When: none of them wins a timeline more often; the Nationalist's base (Domes at 20%) felled
the mothership from 2 of 13 checkpoints and every arm from 0. Domes pay in run length and
credits but the timeline's outcome follows Earth Tech and ships, which they cost. Theorize
pays wherever the Rationalist runs it hard: its science goes to Earth Tech once the funnel
opens. The first pass (main's player, 5 checkpoints) read the same signs.

## Imbalances seen (for tuning, not changed)

- **The first fall is far later than ruling 331's target.** 331 sized the waves so the
  strongest player's median first fall is about timeline 4 (342: the set felled it in 43 of
  48 careers at revision 129). At 136 the set fells it in 7 of 48 careers within 8
  timelines (13 of 24 on the tuning seeds: its spread between seed sets is wide), the new
  strong in 10. Both players' fleets top out near 160-170 by timeline 4; wave 3 decides.
- **Dream is a trap at a late economy** (part 2), and the Abstract Theorems do nothing (365's
  finding holds from a checkpoint at career bests).
- **The Rationalist is far weaker than the Nationalist** from the same checkpoint (waves
  0.7 against 2.0): only the Nationalist's rank raises Earth's Alert (327).

## Reads and seeds

Seeds: 5471-5494 reused for tuning; 5543-5590 and 5591-5638 fresh (taken in the ledger). Kept reads:
`out/keep/366_winning_generalist/` (the fresh read's five files, the 13 checkpoints and the
tuning arms; `part3/`, part 3's reads).
