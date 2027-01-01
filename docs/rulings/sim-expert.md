# Rulings: the expert, plans and the planner

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Split from [sim-players.md](sim-players.md) in 440: the two players, the generalist and the
tiers are there. What each knob named here is: [sim-knobs-act2.md](sim-knobs-act2.md), *The expert*.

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
  holds on at least 7 of 8 seeds: rank 5 and the capstone done, in whichever run (Matt, Dec 31; 642).
  The run-3 bars were set on the three-run arc; since 288 Act 1 is one run, and they are not restated. If a measure conflicts with the goal, the goal wins and
  both are reported. *Default (189):* the script is two Solar Panels, Excavators, a Smelter,
  a Launch Pad and two Refineries, fuel bought (`configs/sim/reference_opening.json`).
- **Players run plans (Matt, 2026-11-28; 147; the expert's since 221).** *What to do* is a
  plan (data: phases keyed to landmarks, never days); *how to play it* is the agent. The
  expert plays the one hand-written arc plan (since 288 one Act 1 run, [sim.md](sim.md)), the planner under the author choosing what to
  build and research. *Sparse looks (Matt, 2026-11-28; 154):* at a look every player
  resolves a whole purchase chain (buys what the target needs, inputs included, from
  credits past the price) and never leaves a dependency for the next look; casual leans on
  programs between looks, and where it can't, that is reported as a design finding about
  automation. *Teach casual first (Matt, 2026-11-29; 171):* its sparse-look purchases
  include land, as a casual human glancing in would.
