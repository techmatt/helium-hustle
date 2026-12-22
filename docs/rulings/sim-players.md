# Rulings: sim players, plans and the planner

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean),
split from [sim.md](sim.md) (188). What each knob named here is (`table_hold`, `rush_day`,
`cap_at`, ...): [sim-knobs.md](sim-knobs.md).

- **Two players (Matt, 2026-12-03; 221).** The **generalist** is the default everywhere a
  player is used: the skilled tier (casual and medium are the same player knowing less:
  *Tiers*, below), the live autoplay (`strong` by default since
  354, below), `gameAtQuest`, the
  checkpoints, and sizing or pacing reads. The **expert** is the search-then-play player
  (below), kept intact and run only when Matt asks. Its stored strategies leave routine
  work: no stale marks or warnings in reports, no regenerating after rules changes.
  The debug autopilot's drivers (Accelerate) stay the expert's: they chase side content and
  later acts the generalist does not play. *Defaults (221, open):* "expert" is the live
  autoplayer's last Player choice and
  never the default; the judge's tiers are the generalist too. *(default, 354)* The live
  autoplay's default Player is `strong`, since 369 the generalist as skilled.
  **`table_hold` in every tier (Matt, 2026-12-14; 354, 366, 369):** `table_hold=1` is the
  generalist's default, so skilled, medium, casual, strong and the checkpoints all play it
  (354 had it strong's alone; what it is: [sim-knobs.md](sim-knobs.md)). 366 read skilled
  ahead of medium only with it, on rules 136; on rules 138 369 read the two about even
  either way (its write-up). The hands-off measure's
  pre-`if` player stays the expert at medium's looks: on the generalist its loadout's run 2
  never researches (under the multi-run Act 1 of 221 it needed the Blueprint Archive the
  expert finished in run 1; since 288 the Archive is an Act 2 project and the loadout buys
  both Blueprints itself), a red
  test (221).
- **The players work as a pair (Matt, 2026-12-03; 222).** The expert does the specialized,
  very clever techniques, with as much learning and search time as it needs. The generalist
  copies those ideas and directions as heuristic rules (behaviors, "X before Y", not counts
  or day timings), using the expert as its guide; copied rules are frozen, never regenerated
  per rules revision.
- **The generalist's play (Matt, 2026-12-03; 221;** [generalist.md](../generalist.md)**).** A boring,
  heuristic player: no search, no regenerating when the rules move. Starve nothing: keep
  each resource's production at or above its consumption, the worst bottleneck first. A bit
  of everything. Excess resources go toward the single current objective (the main quest's
  next step, or a project). Plain rules for research, retirement, ideology and programs.
  *(default, 299; the prompt asks for "a simple rule")* Ships: once the Ships group opens,
  of the open classes within 4/5 (`ship_band`) of the best battle strength per whole price, the one
  completed least (319, `view::ship_project`), funded as the axis's rank-5 project is (credits at no less than
  `ship_share` of income), every completion again; excess funding left on. *(default, 378)*
  Only a class whose credits still owed the timeline's earning pace can pay by the arrival
  (`ship_reach`). *(default, 326)* Once the career has felled the mothership and until it
  holds Full Roster, a class within a third (`roster_band`) of the best not yet built this timeline comes first; in Act 2 the Telescope's rebuild
  takes a ship's place while its worth (its Alert's Earth warships plus its extra science, as
  credits) a credit is at least the best class's (off by default since 366). *(default, 366)*
  From run day 1400 of an Act 2 run the ship takes its most a day and idle credits wait for
  it (`rush_day`), as the hands-free set funds its Cutters once its economy is built.
  **Special cases** for this game are allowed, kept in one short, readable table
  (*default, 221:* Rust, `agents/generalist/cases.rs`). The no-content-names rule binds the
  expert only.
- **Simplicity prior (Matt, Dec 9; 317).** Programs the sim players write or search are
  simple and human-understandable: the shorter program wins unless the longer one is
  clearly better; Matt would rather have a program 5-10% worse on some measure if it is
  about half as long. Length is counted in program entries (statement lines, `if`, `while`
  and `else` included; notes not). *Form (default, 317):* a searched or compared program is
  ranked on its measure × (len / len_ref)^−0.11 when higher is better (a score where lower
  is better: × (len / len_ref)^0.11), len_ref the program it replaces, so halving the length
  is worth ×1.08; the heuristic players' plain lines take it as a tie-break (no line that
  does not earn its place). `hh-sim timelines --json` reads each timeline's mean
  `program_len`.
- **The bar (Matt, 2026-12-03; 221).** The generalist builds the Telescope by run 5 (since
  288 Act 1 is one run, so it builds it in run 1 or not at all; the bar is not restated). Other
  numbers are readouts, not bars: a rules tweak that slows the generalist fails nothing.
  *Default (221, open):* the bar is a readout (`hh-sim generalist`) and the report, no test.
  **Act 2:** the generalist need only get through Act 1 well; it may use the autoplay's
  click-through. Act 2's sim bars and pacing reads are judged on timeline 2 (Matt, Dec 6;
  273; [act2.md](act2.md), *Act 2's yardsticks*).
- **Checkpoints (Matt, 2026-12-03; 221).** Made by the generalist and rebuilt automatically
  when the rules change. *Default (221, open):* a full-lane test rebuilds stale ones (another
  rules revision, config or player) into the tree; the stale-checkpoint warning stays as a
  backstop ([checkpoints.md](../checkpoints.md)).
- **The expert: search, then a fast player (Matt, 2026-12-01; 197;**
  [strategies.md](../strategies.md)**).** The planner under the author (below), on stored
  strategies (191's `econ`). A search may take minutes to hours offline; the player plays
  what it found in seconds, with no rollouts of its own. A strategy is compact and readable,
  stored per rules revision, and is choices at the level of lines and timing, never a build
  order of counts: the player's model still handles the mechanics. *Objective (Matt, 200):*
  a run is scored on the career, by what the runs after it do with what it leaves: the
  goals done, the fewest days to the last of them, and for a goal still open the shares of
  its costs paid by then, summed, before its least-paid cost. *Matt's logs are a yardstick
  only:* the player may not learn from or replay his actions. Tools on (boredom tools,
  Promote), the Nationalist first. No rule in the expert names a specific building, command
  or research (test-enforced; the hand-written arc plan's projects and quests stay named).
  Its boredom tool and Promote each have an off switch (`tool=0`, `promote=0`). *Defaults
  (199, 200, open):* one strategy choice for the least-paid cost (`goal_from`); research for
  the runs after is one strategy choice (`learn`), chosen only by the career score. *199:*
  the old stack (arc-plan search, oracle, old skilled players, `size.py`, the search's farm (308
  rebuilt a farm for careers, [sim.md](sim.md)), the rollout code) is removed; *200:* so are the plain author, its tier plans and their search.
- **The planner (Matt, 2026-11-30; 188).** A good player is the goal: earlier guidance
  ("players run plans; a search finds the plans", below, and the view-only rule,
  [sim.md](sim.md) *View*) does not constrain the planner. Sim players read the content
  tables and config directly. The planner may know the seed and play ahead on a fork. It
  should not depend on fine-grained market timing: decisions at the granularity a person
  plays at. It is player code: no rules or content change comes with it
  ([agents.md](../agents.md), *The planner*).
- **The planner under the author (Matt, 2026-11-30; 189).** The planner goes under the
  author, not beside it: it replaces the builder's weights and the fixed research order, and
  nothing else. Fund, projects, Dream, pads and retirement stay the author's. *Default
  (189):* a project and Fund take nothing the planner's pending purchase asks for, labs pause
  when nothing asks for science, and a run earning above its own average is not retired as
  stale ([planner.md](../planner.md), *What yields under the planner*).
- **The yardstick is a hand-written reference opening (Matt, 2026-11-30; 189),** not Matt's
  logs: a fixed, obvious build script played by the engine from the state the compared run
  starts from. The bars it sets (8 fresh seeds): median credits a day strictly above it in
  run 1 and run 3; launches pay more than half of run 3's credits, any export good; the arc
  holds on at least 7 of 8 seeds (set on the three-run arc; since 288 Act 1 is one run, and
  these run-3 bars are not restated). If a measure conflicts with the goal, the goal wins and
  both are reported. *Default (189):* the script is two Solar Panels, Excavators, a Smelter,
  a Launch Pad and two Refineries, fuel bought (`configs/sim/reference_opening.json`).
- **Tiers differ by what the player knows to do, not by how often it looks (Matt,
  2026-12-21; 433;** it replaces 200's "the handicap is sparser looks alone"**).** All three
  are the generalist, each looking at a pace a person could keep. **Casual:** plain-line
  programs only, no speculator counters (no Arbitrage Engines, no Promote, none of their
  research but Market Awareness, which reveals demand), ATLAS's rate left at the engine's default, the simple ship rule (the best open
  class; no band, roster or rush rules). **Medium:** casual plus Promote, Arbitrage Engines
  and ATLAS appeasement. **Skilled:** everything (strong stays skilled). The tiers' measure:
  fleet battle strength held at the arrival, timelines 2-4, paired seeds, casual < medium <
  skilled, each step clear of one SE. *Defaults (433):* the knobs are
  `agents::CASUAL_KNOBS` and `MEDIUM_KNOBS` ([sim-knobs.md](sim-knobs.md), *Tiers*); the
  simple ship rule also drops the late-run saving and the reach test (`ship_day`,
  `ship_reach`); skilled and medium look every 15 days (`LOOK_GAP`; skilled's 1 to 10 read no
  stronger), casual every 45 (`CASUAL_GAP`). *Open (433, put to Matt):* at medium's looks
  casual's missing knowledge alone read within one SE of medium, so casual's place under
  medium also rests on its looks.
- **Programs in the current language (Matt, 2026-12-21; 433).** The players write programs
  with what the language now has where a line earns its place (processors repeat, `until
  done:`, `fund <x> up to rank K`, `buy land up to N`; `if` and `while` for medium and skilled
  once Conditional Logic is had), under the simplicity prior; casual stays plain. *Defaults
  (433; each read is in its write-up):* a Fund line for a rank the run plays to carries `up
  to rank K`. Read no better and off: the target's `buy land up to N` and `build ... up to N`
  lines (`build_line`), and an `if` on the pad fuel's buy with Programming and Conditional
  Logic bought in Act 2 (`ifs`). No use found for `until done:` or `while`.
- **Tiers keep their order (Matt, 2026-12-01; 200).** Casual slower than medium, medium
  slower than skilled. Hands-off is the expert at
  medium's looks (Nationalist) until `if` opens, and starts with it open (203: [sim.md](sim.md),
  *Hands-off*). With no ideology every tier commits to the Nationalist, as skilled does.
  *The tier test (Matt, Dec 20; 417):* casual ≤ medium ≤ skilled on projects and rank, ties
  allowed, no Act 1 length tie-break, while no tier finishes the Blueprint Archive (1,000
  science); strict order again once the generalist saves science for it. *Off in 429, on
  again in 430 (Matt, Dec 20; `TIER_ORDER_CHECKED`):* red from 428's Depot stores until 430
  fixed the players' play; on seed 1 medium and skilled now both finish the Archive in run 3,
  a tie on reach the test still passes. *Settled (the planner's review of 430, Dec 21):* ties stay
  allowed though two tiers now finish the Archive; the check guards only against a lower
  tier passing a higher one.
- **Players run plans (Matt, 2026-11-28; 147; the expert's since 221).** *What to do* is a
  plan (data: phases keyed to landmarks, never days); *how to play it* is the agent. The
  expert plays the one hand-written arc plan (since 288 one Act 1 run, [sim.md](sim.md)), the planner under the author choosing what to
  build and research. *Sparse looks (Matt, 2026-11-28; 154):* at a look every player
  resolves a whole purchase chain (buys what the target needs, inputs included, from
  credits past the price) and never leaves a dependency for the next look; casual leans on
  programs between looks, and where it can't, that is reported as a design finding about
  automation. *Teach casual first (Matt, 2026-11-29; 171):* its sparse-look purchases
  include land, as a casual human glancing in would.
- **The Telescope in run 2 is fine (Matt, Dec 5; 255, parked P1).** A skilled player
  finishing the Telescope in run 2 is fine; most new players will be far worse than the
  skilled sim. Since 288 Act 1 is one run, so the Telescope always finishes in run 1 and its checkpoint
  is taken there (the checkpoint maker matches the run Act 1's end just closed). The Telescope debug checkpoint (`telescope_run`, was `run3_telescope`) takes
  the run that finishes the Telescope, whichever run that is, instead of searching for rare
  run-3 seeds ([../checkpoints.md](../checkpoints.md)).
