# The program author (`author.rs`)

The `author` rung's play, the medium tier ([agents.md](agents.md): the roster, the rules
every player follows, the builder it scores with, when it looks). Split from agents.md
(133) at the docs size margin.


Its choices (target, research, projects, when to look) are in `author.rs`, what the oracle's,
the committed players' and a plan's goals change in `author/directives.rs` (a plan's phase
is set on them at each look: [agents.md](agents.md), *Plans*); every program text
it writes, saved or not, is built in `author/templates.rs`. The rung that matters most: program authoring is the core skill. Its target is the best-scored
building whose missing inputs can be made or bought; one short of an input nothing makes and no
command buys (circuits) works toward that input's maker, or the building that unlocks the maker
(`requires`). A resolved target still past a cap (a Storage Depot priced past one) gives way to the
building itself if under its caps, else is skipped (a maker step past a cap is skipped). It
buys others only from credits past the target's price.

**The whole chain at a look** (Matt, 2026-11-28; 154). Every player's main program bridges
what the target is still short of past what its makers make before the next look (the hand
plan from credits past the price; the standing cycle from what it earns during the gap). At
sparse looks (gap past `hand_gap`, the builder's `horizon`): a target short of an input no
owned building makes, whose shortfall would cost more by `buy_*` than the input's cheapest
maker (its own short inputs bought too), works toward the maker first (a Smelter, not twenty
bought titanium for a Fabricator); a full pad launches before building; a building whose
every product sits at its cap, with no pad or building taking it, pauses while another is
short of an input it eats (never a power maker). Looking often, the maker-first step cost the
medium plan its run-1 projects on seeds 100-102, so it stays a sparse-look rule. Also at
sparse looks (Matt, 2026-11-29; 171: land and the Research Lab's circuits chain, as a casual
human glancing in would buy them): a target short of land buys land once credits cover the
land alone (then tries the target again), and any step toward a Research Lab (its Fabricator
for the circuits, or what that needs first) passes the projects' bank wherever the lab would.
How it writes the main program depends on the gap to its next look ([agents.md](agents.md#when-it-looks)):

| Program | Template | Processors |
|---|---|---|
| 1, gap ≤ `hand_gap` | a plan to the next look: `launch_pads` if a pad is full and fueled (with `wait_demand=1`, only into HIGH demand or better, MEDIUM once the good piles at its cap); `buy_propellant` × the fuel short when a pad is within 25 of full; `load_pads` × the loads that would move cargo, at most `loads`; `buy_*` × the target's missing titanium, regolith or ice as far as spare credits go; then `cloud_compute` × 2 × `max_gap` × processors | the rest |
| 1, longer gaps | a standing cycle that earns before it spends: `load_pads × loads`, `launch_pads`, `cloud_compute × loads`, `buy_propellant × fuel`, `buy_*` × the target's missing inputs past what their makers make before the next look, at most `loads` | the rest |
| 2 | `dream` | 1 while boredom is past `dream_at`% of its cap and the run still builds |
| 3 | `fund_<axis>`: the first of humanist, rationalist, nationalist whose persistent project isn't done | 1 when 3 or more are left |
| 4 | `promote_<good>` per pad good, `disrupt_speculators` | 1 when 3 or more are left |
| 5 (`construct`) | construction: `if Free land < its land and Credits > the land price` / `buy land` (while short of land); `if Credits > the target's price and <its scarcest other input> > its price` (a capped input as a percent of its cap now) / `build <target> up to owned + 1`; then the filler × 1 | 1 when 2 or more are left, once the game unlocks `if` and `build` (not under the oracle's `main_last`: the main program takes the slot) |

**Condition programs** (`cond` 1 once `if` is open; the oracle runs the table's, `cond` 0)
read the game, not this look's counts, so each is saved once by name; side programs load at
each reset and keep their lines while unassigned (`author/templates.rs`). Every `if` costs a
step (rev 19) and a bare line that can't act costs the same one step, so they guard only what
a bare line would waste: `ship` (1, its numbers percents of the caps when written; with
no pad, the filler alone; once one stands, fuel while Propellant is under a launch's worth
and a pad holds cargo, `launch pads all` bare, `load pads all` `ship_loads` times once
Helium-3 holds that many loads; with two pads or more, `set pads he3 up to 1` bare and the same
`up to 1` for a good `> 99%` while two are idle; then the filler × `fill`; a hand plan
replaces it while the target waits on a bought input), `dream watch` (2: dream past
`dream_at`, else the filler × `dream_fill`), `fund`, `market`, and `build order` (5: the last run's
purchases as bare `build X up to N`, one line a building in the order first bought (no count
reading, so a step can't wait on the one before; short of credits it fails in a
step), a short input bought first under `if` it is short `and` credits cover it, bare
`research` lines; rewritten when a run bought past it). Done lines (a researched item, a
finished `build`) cost a step each loop.

A program is rewritten only when its text changes (a rewrite restarts its pointer), through
the library (`Player::put_program`). Extra pads carry a good other
than He-3 at its cap. Looking often (gap ≤ `hand_gap`), it pauses buildings that eat a
material its target is short of, and runs them again once it isn't (the builder's energy
check counts them as running, so a pause doesn't change the target). Side-by-side projects
each move on their own: credits spent to zero don't stop the others' rates for a look.

**Science.** Research resets each run; a `timeline` project's progress doesn't. Research comes
in a fixed order (`author.rs`), the Blueprints first, saving science for the first visible
item not bought (`next_research`): an unaffordable head starves all later research; while short of the next one on sale,
its main program opens with Buy Science × as many as the credits past the target's price
cover. **Projects:** the cheapest open `run` project, beside the
first open other one in a fixed order; each only when every cost can move (on hand or
made); science at the project's most a day when no research waits, else `science_share`
percent of it; credits a tenth
of those past twice the target's price plus 200 a day, anything else `project_rate`, all under
the funding caps (`configs/baseline.json` `projects`). The day runs programs before projects
drain (docs/rules/README.md, steps 6 and 8), so a credits rate gets nothing on a day a
program line spent the credits first. An act's capstone (`CAPSTONES`, 177:
the Deep Space Telescope, until its quest completes) takes the other slot ahead of the order,
each cost at a tenth of what is on hand a day (credits at their most a day, so each day's
income goes to it before the next look's purchases; no Fund line meanwhile), but only
spare science and circuits while a plan phase's labs or build order are short and still
reaching new counts (`BUILD_OUT_TAKES`, `BUILD_STALL_DAYS`; 178: the build-out first); a
building eating a cost it is taking pauses once the capstone needs none of what it makes
(labs, once its science is paid, leave it their circuits, research or not); and while
it is the one funded the run never retires as stale. Once a phase's build order is done,
nothing else is bought while the capstone owes credits (180). A plan phase's `sustain` sets
Dream as a committed player's tool too, and then it buys a Refinery when nothing makes He-3
(`DREAM_FUEL`, 180); a phase's `retire` retires the run as soon as it can (180). It retires
once the run has bought nothing for `stale_days` days.

**Under the planner** (the `econ` knob, 189; [planner.md](planner.md)). The target and the
research wanted are the planner's (`Author::consult`, at each look and after each purchase;
one purchase, then it is asked again), so the builder's weights, `RESEARCH`'s order and a
plan's `build`, `labs` and `research` play no part, and nothing is bought from spare
credits. A look ends at a retirement. What else yields to it: planner.md, *What yields under
the planner*. Since 191: Fund seats no more processors than the model's credits a day pay
for; the spare steps run the credit command the planner's model picks (`Brain::filler`); the boredom tool
takes processors by its relief a step as the view gives it (Theorize's small relief takes
many), and one whose step relieves less than a day's growth takes only spare processors,
never Fund's seat; the `tool` and `promote` knobs at 0 switch the tool and Promote off. A plan's `only` (the reference opening) makes the author a fixed script:
nothing bought past the plan's build order and research, no project funded, no stale
retirement.
