# 180: Act 1 as a three-run arc

Rules revision 59. The Deep Space Telescope costs **2,900 credits, 570 titanium, 1,250
circuits and 800 science** (was 8,000, 2,000, 2,000 and 3,000).
- Circuits and science were set at 70% of a skilled run 3's output on the rules-58
  calibration read (1,751 circuits, 1,142 science).
  - The shipped run 3 makes less: 1,706 circuits and 945 science.
  - So they stand at 73% and 85% of it.
- Credits and titanium are about 90% of what that run 3 actually pays toward the Telescope.
- The rule is Matt's: message 5438, then his answer to question 180-2.

## What the arc became (Matt, four steps)

1. **The prompt.** Run 1 retires as standard, run 2 reaches rank 5, run 3 finishes the
   Telescope. The player gets fixed first. Then only circuits may be cut.
2. **Answer 1 (message 5420).** Hold run 2 open past rank 5 with Dream or the axis's own
   tool. No cuts beyond circuits.
3. **Correction (message 5438).** Run 2 retires at rank 5. Run 3 builds the economy and
   funds the Telescope. Each cost is about 70% of a skilled run 3's output. The 2× floor is
   only a reported check.
4. **Question 180-2 (message 5455), shipped.** Credits and titanium go to about 90% of what
   run 3 pays, since its build-out spends the rest. Circuits and science stay at 70% of
   output.

## The player

- **Search score** (`search::axis_case`, `Score::capstone`). A skilled axis case plays to
  run 3's end. It scores, in order:
  1. Run 1's projects.
  2. Rank 5 in run 2 (the parity bars).
  3. The Telescope done by run 3's end.
  4. Career days to rank 5 plus days to the Telescope.
  5. What run 3 made (`ECONOMY`), as a tiebreak.
  - A missed Telescope scores `ARC_MISS` plus twice its unpaid thousandths, whatever the
    days played.
- **Plans** may key phases to `run:2` and `run:3` (`plan::met`). A phase's `retire`
  retires the run as soon as it can.
- **The skilled axis search keeps only arc plans** (`retires_at_rank5`): the 1.6 phase
  retires and holds no Dream, and only `run:3` phases follow it. It moves only the arc's
  phases (`Mode::moves`).
  - The first every-phase search moved 1.6's phase onto a run-1 landmark. Nationalist's
    run-1 projects on fresh seeds fell to 1.25 a seed.
  - Unconstrained, the search re-found the run-2 Dream hold.
- **Agent rules (defaults, 180):**
  - Once a phase's build order is done, nothing else is bought while the capstone owes
    credits. A Rationalist run 3 had earned 8,846 credits and paid 552.
  - A phase's `sustain` means Dream for a committed player too, who then buys a Refinery
    when nothing makes He-3. No shipped plan sets it.
  - The oracle makes no rollout changes to its plan while an act capstone is open. On rules
    58 its rollouts removed a lab and kept one Fabricator, so run 3 paid 577 of 2,000
    circuits.
- **The shipped plans.** All three axes play the same `run:3` phase: one lab, then
  excavators 4, ice extractors 2, smelters 2, fabricators 3, solar panels 3, fabricators 4,
  and three research items. So run 3's output is axis-independent.
- **Rationalist and Nationalist** also drop their start phase's `pause: false` (below).

## Reads (oracle unless named)

| File | Rules, player | Seeds |
|---|---|---|
| `dev_dream_hold_3206_3209.txt` | 58, answer 1's Dream hold | dev 3206-3209 |
| `calibration_rules58_3210_3217.txt` | 58, the corrected arc: run 3's output, the first calibration | fresh 3210-3217 |
| `fresh_70pct_3218_3225.txt` | 59 at 4,250 / 750 / 1,250 / 800 (70% of output) | fresh 3218-3225 |
| `completion_70pct_3218_3221.txt` | the same, played to run 6 | 3218-3221 |
| `final_before_pause_3226_3233.txt` | 59 as shipped, but Rationalist and Nationalist on the searched plans | fresh 3226-3233 |
| `final_shipped_3234_3241.txt` | 59 as shipped | fresh 3234-3241 |

**Answer 1's player** (Dream holds run 2 open; dev seeds).
- Runs 2 lasted 1,200-1,600 days past rank 5.
- Telescope by run 3: Rationalist 3 of 4, Humanist 1, Nationalist 0.
- The walls were titanium and circuits.

**At 70% of output** (4,250 / 750 / 1,250 / 800).
- 0 of 24 finish by run 3. Every case pays all circuits and science.
- Credits reach 3,197-3,280 and titanium 624-641.
- Played on, all 12 cases finish in run 4, on days 855-884.
- **The wall:** run 3's build-out runs to about day 680 and spends about half the run's
  credits and titanium on the buildings that make the circuits and science.
- **No fix found:**
  - The run-3 search at those costs found no improving move.
  - A tenth of the spare credits to the Telescope during the build-out starved it: run 3
    made 633 circuits instead of 1,823.

**Before the start-phase fix** (seeds 3226-3233, the searched plans).

| Axis | Telescope by run 3's end | Rank 5 in run 2 | Run 1 BA and LC |
|---|---|---|---|
| Humanist | 8 of 8 | 8 of 8 | 8 of 8 |
| Rationalist | 7 of 8 | 7 of 8 | 7 of 8 |
| Nationalist | 6 of 8 | 6 of 8 | 6 of 8 |

- Every case reaching rank 5 in run 2 finished except one: Nationalist 3228 paid 2,708 of
  2,900 credits and 497 of 570 titanium.
- The other misses came from run 1. 1.4 Supply Line came late (day 900-1,226) and the
  projects went unfinished. Then rank 5 slipped past run 2: Nationalist 3227 reached 99%.
  This is 178's Nationalist parity warning.

**The start-phase fix (Nationalist and Rationalist).**
- A one-off search over every phase, Nationalist only, on seeds 3226-3233, found one move.
  It drops the start phase's `pause: false`, so the author's own pausing is back.
- On the plan-runner over 16 seeds (100-107 and 3226-3233), Telescope by run 3:
  - Nationalist 11 → 14;
  - Rationalist 13 → 14;
  - Humanist 14 → 12, so the Humanist kept its plan.
- On the search seeds alone it scores lower. So it is a hand-picked tier (`chosen`), as
  164's skilled plan was. The searched plans are kept as seeds `*_searched_180`.
- Seeds 3226-3233 chose this change, so they are not a fresh read of it.

**As shipped** (final read, fresh seeds 3234-3241).

| Axis | Telescope by run 3's end | Rank 5 in run 2 | Run 1 BA and LC | Run-2 day vs mean |
|---|---|---|---|---|
| Humanist | **8 of 8** | 8 of 8 | 8 of 8 | +7% |
| Rationalist | **8 of 8** | 8 of 8 | 8 of 8 | −6% |
| Nationalist | **8 of 8** | 8 of 8 | 8 of 8 | −1% |

- Every parity bar is met.
- Across this item's three fresh 8-seed reads on rules 59, Nationalist rank 5 in run 2 was
  8, 6 and 8 of 8. The 6 was before the start-phase fix.

## Daily output after 1.5, against 178

178 measured run 2 from rank 5 to its retirement. 180 retires run 2 at rank 5, so the output
after 1.5 is run 3's. **This comparison changed two things at once:** the player and which
run is measured.

| | credits | titanium | circuits | science | He-3 |
|---|---|---|---|---|---|
| 178, run 2 after rank 5 (median a day) | 11.37 | 0.55 | 0.48 | 1.33 | 0.87 |
| 180, run 3 (median output over a median 1,260-day run) | 4.6 | 0.89 | 1.35 | 0.75 | 0 |

- Run 3 makes 5,777 credits, 1,125 titanium, 1,706 circuits and 945 science. These are
  medians from the shipped read, over 1,248-1,314-day runs.
- The three axes agree within about 1%: run 3 plays the same plan on each.

## Sanity floor (reported, not a bound)

| Cost | Floor (2× Act 1's largest other) | Shipped | Shipped / floor |
|---|---|---|---|
| credits | 8,000 | 2,900 | 36% |
| titanium | 2,000 | 570 | 29% |
| circuits | 2,000 | 1,250 | 63% |
| science | 3,000 | 800 | 27% |

Credits fall below Foundation Grant's 4,000, an Act 1 side project. That is a sign the run-3
economy is thin: about 4.6 credits a day, with no He-3 exports in the searched run 3.
