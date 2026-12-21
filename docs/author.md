# The program author (`author.rs`)

The `author` rung: the frame the planner runs under, for the expert and the hands-off
player before `if` (casual, medium and skilled are the generalist: [agents.md](agents.md),
the roster, the rules every player follows, when it looks).

What it builds and researches is the planner's ([planner.md](planner.md)); the author buys
that pick and nothing else, and owns programs, pads, projects, Dream, Fund and retirement.
What the committed players' and a plan's goals change is in `author/directives.rs` (a plan's
phase is set on them at each look: *Plans*, below); every program text it
writes, saved or not, is built in `author/templates.rs`. A target past a cap is skipped.

**The whole chain at a look** (Matt, 2026-11-28; 154). Every player's main program bridges
what the target is still short of past what its makers make before the next look (the hand
plan from credits past the price; the standing cycle from what it earns during the gap). At
sparse looks (gap past `hand_gap`, the builder's `horizon`): a full pad launches before
building; a building whose every product sits at its cap, with no pad or building taking it,
pauses while another is short of an input it eats (never a power maker); a target short of
land buys land once credits cover the land alone (171), then tries the target again.
How it writes the main program depends on the gap to its next look ([agents.md](agents.md#when-it-looks)):

| Program | Template | Processors |
|---|---|---|
| 1, gap ≤ `hand_gap` | a plan to the next look: `launch_pads` if a pad is full and fueled (with `wait_demand=1`, only into HIGH demand or better, MEDIUM once the good piles at its cap); `buy_propellant` × the fuel short when a pad is within 25 of full; `load_pads` × the loads that would move cargo, at most `loads` before rounding to days (while every pad with room is returning: after the bridges, the filler until the soonest is back, less the days of the lines ahead, then the loads); `buy_*` × the target's missing titanium, regolith or ice as far as spare credits go before rounding to days; then the filler (`Author::filler`) for 2 × `max_gap` days | the rest |
| 1, longer gaps | a standing cycle that earns before it spends: `load_pads × loads`, `launch_pads`, the filler for `loads` days, `buy_propellant × fuel`, `buy_*` × the target's missing inputs past what their makers make before the next look, at most `loads` before rounding to days | the rest |
| 2 | `dream` | 1 while boredom is past `dream_at`% of its cap and the run still builds |
| 3 | `fund_<axis>`, none while a capstone is open. Committed (`commit`, `fund_procs` > 0): its own axis from the strategy's `pay_from` day, seats at most `fund_procs`, the processors left less one, what the credits past the planner's held price pay for to the next look, and `Brain::fund_seats`. Else (`fund` on): the first of humanist, rationalist, nationalist whose persistent project isn't done | committed: that count; else 1 when 3 or more are left |
| 4 | `promote_<good>` per pad good | 1 when 3 or more are left |
| 5 (`construct`) | construction: `if Free land < its land and Credits > the land price` / `buy land` (while short of land); `if Credits > the target's price and <its scarcest other input> > its price` (a capped input as a percent of its cap now) / `build <target> up to owned + 1`; then the filler × 1 | 1 when 2 or more are left, once the game unlocks `if` and `build` (not under a plan's `main_last`: the main program takes the slot) |

**Counts are days** (430: a line runs once per processor on its tab each day, for as many
days as its count). A count of units in the main program's templates (propellant, loads, a
bridge's input, Buy Science) is written as that over the main program's processors, rounded
up (`author::days`), so on several processors a line can run up to one day's runs past
its cap or its credits; the filler's count and the rewrite test (`idle_same`: filler days left
against the gap) are days. `launch_pads` holds the whole tab for its day: the hand plan writes it
only when a pad is full, the standing cycle every cycle. Every other slot is one processor, or one line on several (Fund,
the boredom tool), which plays as it did when processors took steps.

Each look decides every one of these slots afresh (`Author::programs`): its processors are
set to the table's count, and a slot whose template changed is rewritten; one given nothing
keeps its lines with no processors. So a program another layer (the side driver) puts in
these slots lasts only to the author's next look.

**Condition programs** (`cond` 1 once `if` is open; the expert runs the table's, `cond` 0)
read the game, not this look's counts, so each is saved once by name; side programs load at
each reset and keep their lines while unassigned (`author/templates.rs`). Every `if` costs its
tab a day (rev 19; 430) and a bare line that can't act costs the same day, so they guard only what
a bare line would waste: `ship` (1, its numbers percents of the caps when written; with
no pad, the filler alone; once one stands, fuel while Propellant is under a launch's worth
and a pad holds cargo, `launch pads` bare, `ship_loads` loads in `load pads` lines of one
load a processor once Helium-3 holds that many loads; with two pads or more, `set pads he3 up to 1` bare and the same
`up to 1` for a good `> 99%` while two are idle; then the filler × `fill`; a hand plan
replaces it while the target waits on a bought input), `dream watch` (2: dream past
`dream_at`, else the filler × `dream_fill`), `fund`, `market`, and `build order` (5: the last run's
purchases as bare `build X up to N`, one line a building in the order first bought (no count
reading, so a line can't wait on the one before; short of credits it fails in a
day), a short input bought first under `if` it is short `and` credits cover it, bare
`research` lines; rewritten when a run bought past it). Done lines (a researched item, a
finished `build`) cost a day each loop.

A program is rewritten only when its text changes (a rewrite restarts its pointer), through
the library (`Player::put_program`). Extra pads carry a good other
than He-3 at its cap. Looking often (gap ≤ `hand_gap`), it pauses buildings that eat a
material its target is short of, and runs them again once it isn't (the builder's energy
check counts them as running, so a pause doesn't change the target). **Launch hold** (406, any
act): while a full, fueled pad back from its trip waits only on a launch's energy and energy
isn't gathering toward it within 10 days (`agents::launch_energy_short`), every maker with
energy upkeep pauses, every program drops its energy-costing lines (the main program keeps a
`launch_pads`), and it looks again the next day (seed 1 sat at 0 energy all of Act 1's run
without it). Side-by-side projects
each move on their own: credits spent to zero don't stop the others' rates for a look.

**Science.** Research resets each run; a `timeline` project's progress doesn't. The research
wanted is the planner's pick (`next_research`); while its advice says so (`buy_science`) the
main program opens with Buy Science × the science still short, from every credit.
**Projects:** under the planner only the goal's projects: the plan phase's side-by-side ones
together, each cost at its most a day (science only when no research waits, credits past the
phase's `reserve`), else the act's capstone (below), all under the funding caps
(`configs/baseline.json` `projects`). The day runs programs before projects
drain (docs/rules/README.md, steps 6 and 8), so a credits rate gets nothing on a day a
program line spent the credits first. An act's capstone (`CAPSTONES`, 177:
the Deep Space Telescope, until its quest completes) takes each cost at a tenth of what is on hand a day (credits at their most a day, so each day's
income goes to it before the next look's purchases; no Fund line meanwhile), but only
spare science and circuits while a plan phase's labs or build order are short and still
reaching new counts (`BUILD_OUT_TAKES`, `BUILD_STALL_DAYS`; 178: the build-out first); a
building eating a cost it is taking pauses once the capstone needs none of what it makes
(labs, once its science is paid, leave it their circuits, research or not); once it owes no
credits (outside a build-out), a building eating an input its unpaid costs' makers need,
where the owned buildings would eat more of it than they make, pauses when it makes none of
those costs, nothing those makers eat and nothing an owned power maker eats (430: Refineries
leave the regolith to Smelters and the Fabricator);
it takes no science while the planner's research is a `must` step; and while
it is the one funded the run never retires as stale. Once a phase's build order is done,
nothing else is bought while the capstone owes credits (180). A plan phase's `sustain` sets
Dream as a committed player's tool too, and then it buys a Refinery when nothing makes He-3
(`DREAM_FUEL_LOW`, 180); a phase's `retire` retires the run as soon as it can (180). It retires
once the run has bought nothing for `stale_days` days.

**Under the planner** (189; every author since 200: [planner.md](planner.md)). The target and
the research wanted are the planner's (`Author::consult`, at each look and after each
purchase; one purchase, then it is asked again), so a plan's `build`, `labs` and `research`
play no part, and nothing is bought from spare credits. A look ends at a retirement. What
else yields to it: planner.md, *What yields under the planner*. Since 191: Fund seats no more
processors than the model's credits a day pay for; the filler is the credit command the
planner's model picks (`Brain::filler`); the boredom tool takes processors by its relief a
run as the view gives it (Theorize's small relief takes many), and one whose run relieves
less than a day's growth takes only spare processors, never Fund's seat; the `tool` and
`promote` knobs at 0 switch the tool and Promote off. A plan's `only` (the reference opening)
makes the author a fixed script, the planner not asked: the build order's next entry and the
plan's research, Cloud Compute as the filler, no project funded, no stale retirement.

## Plans (`agents/plan.rs`)

Matt's ruling (2026-11-28): players run plans. One plan is committed, the hand-written
`econ_arc` (`configs/sim/plans/econ_arc.json`, built in; planner.md), one Act 1 run (no
retire phase, no `run:` phases), and the expert plays it (the generalist tiers play none; a
`plan=<path>.json` still plays any plan file). A **plan** is data (serde JSON): phases in
order, each starting at a landmark (`start`, `quest:<id>` done, `research:<id>` bought this
run, `project:<id>` done, `building:<id>:<n>` owned this run, `run:<n>` run n or later),
never a day; the current phase is the last whose landmark is met, so a phase with a later
one's landmark never plays (a test asserts `econ_arc` has none); `quest:` and `project:` are
career-wide, so the last such phase met opens every later run until a this-run or `run:<n>`
landmark is met (quest, research and project ids, and what each quest opens: `hh-sim
gates`). A plan may name an `axis` (148): the player then funds it, uses its boredom tool and
scores its tagged buildings up, as the `commit` knob does. A phase's fields (`plan::Phase`'s
doc comments say each), all optional (unset: the author's own rule): `labs`, `build`,
`research` and `science` (set aside each look but under `only`: the planner picks what to
build, research and buy science for), `bank`, `fund`, `reserve`,
`diversify`/`market`/`main_last`, `sustain`, `pause`, `hold` and `stale_days` (these two run
1 only), `retire` (180), `share` (183), `only` (189). The author plays the phase at each look
(`Author::follow_plan`).
