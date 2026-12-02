# Rulings: sim players, plans and the planner

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean),
split from [sim.md](sim.md) (188).

- **`econ` is the skilled tier (Matt, 2026-12-01; 191).** The planner under the author
  (below) is the skilled sim player: `axes --skills skilled`, the live autoplayer and
  `gameAtQuest`, and every sizing or pacing read use it. The standalone 188 `planner` agent
  and its rung are removed; the model it used stays. Where it mis-models new rules it is fixed there, not by hand rules
  (its strategies are re-searched when rules change: below). Its boredom tool and Promote
  each have an off switch (`tool=0`, `promote=0`): the tools-off player the Telescope is
  sized against ([projects.md](projects.md)).
- **One way to play skilled (Matt, 2026-12-01; 199).** The search-then-play player below
  is the one skilled player. The old stack is removed: the arc-plan search and its plans,
  the oracle, the old skilled players and their rungs (the proxy), `size.py`, the farm and
  the planner's rollout code. *200:* the plain author, its tier plans and their plan search
  are removed too; casual and medium are this player at sparser looks (below). The Rationalist's run-2 rank miss and the
  Humanist's later Telescope are accepted for now, not to be chased
  ([strategies.md](../strategies.md), *Known weak*; *203:* the stored Rationalist now
  reaches rank 5 in run 2 on 16 of 16 held-out seeds, so only the Humanist's is listed there). The saved checkpoints are made by
  this player and regenerated with it.
- **Search, then a fast player (Matt, 2026-12-01; 197;** [strategies.md](../strategies.md)**).**
  A skilled player with general skill at this game, the tool later acts are sized with:
  prefer what generalizes over what wins one case. A search may take minutes to hours
  offline; the player plays what it found in seconds, with no rollouts of its own (or very
  few). A strategy is compact and readable (a balance read in itself), stored per rules
  revision with a stale mark and one command to regenerate, and is choices at the level of
  lines and timing, never a build order of counts: the player's model still handles the
  mechanics. *Objective (Matt, 200):* a run is scored on the career, by what the runs
  after it do with what it leaves: the goals done, the fewest days to the last of them,
  and for a goal still open the shares of its costs paid by then, summed, before its
  least-paid cost (growing the engine first wins where that brings the goal closer over
  the career; 199's least-paid-first score of the run alone was too blunt, 197's sum of the
  run alone paid all the credits and almost no circuits). *Matt's logs are a yardstick only:* the player may not learn from or
  replay his actions. Tools on (boredom tools, Promote), the Nationalist first. No rule in
  the player names a specific building, command or research. *Defaults (197, open):* "what
  the run leaves" is read by the career score (200), no value of its own;
  the name rule covers every source file the skilled player runs, test-enforced, and
  leaves the hand-written arc plan's projects and quests named. *Default (199, open):*
  the player has one strategy choice for the least-paid cost (`goal_from`: from a
  searched day, growth buys what raises it). *Default (200, open):* research for the
  runs after is one strategy choice (`learn`: research an event of the run showed and no
  run has bought), chosen only by the career score.
- **The planner (Matt, 2026-11-30; 188).** A good player is the goal: earlier guidance
  ("players run plans; a search finds the plans", below, and the view-only rule,
  [sim.md](sim.md) *View*) does not constrain the `planner` player. Sim players read the
  content tables and config directly. The planner may know the seed and play ahead on a
  fork. It should not depend on fine-grained market timing: decisions at the granularity a
  person plays at. It is player code: no rules or content change comes with it
  ([agents.md](../agents.md), *The planner*). *191:* the standalone `planner` player is
  gone; *199:* so is the rest of the old stack (above).
- **The planner under the author (Matt, 2026-11-30; 189).** The planner goes under the
  author, not beside it: it replaces the builder's weights and the fixed research order, and
  nothing else. Fund, projects, Dream, pads and retirement stay the author's. The goal is a
  skilled player that finds a real credit engine and plays the three-run arc (run 1
  retires, run 2 rank 5, run 3 the Telescope), the base for Act 2 and later: mechanisms
  that read content over hand rules for single cases. One axis first, the other two once
  its bars hold. *Default (189):* a project and Fund take nothing the planner's pending
  purchase asks for, labs pause when nothing asks for science, and a run earning above its
  own average is not retired as stale ([planner.md](../planner.md), *What yields under the
  planner*, lists them all): with Fund and the projects first no purchase was affordable.
- **The yardstick is a hand-written reference opening (Matt, 2026-11-30; 189),** not Matt's
  logs: a fixed, obvious build script played by the engine from the state the compared run
  starts from. The bars it sets (8 fresh seeds): median credits a day strictly above it in
  run 1 and run 3; launches pay more than half of run 3's credits, any export good; the arc
  holds on at least 7 of 8 seeds. If a measure conflicts with the goal, the goal wins and
  both are reported. *Default (189):* the script is two Solar Panels, Excavators, a Smelter,
  a Launch Pad and two Refineries, fuel bought (`configs/sim/reference_opening.json`).
- **One player for every tier (Matt, 2026-12-01; 200).** The plain author is retired:
  casual and medium are the search-then-play player handicapped, and every reader of the
  old tiers (hands-off, the judge, `axes` medium, the live autoplayer) plays the one player.
  *Default (200), the handicap:* sparser looks alone, on the skilled player's own stored
  strategies: medium looks at most every 15 days (`MEDIUM_GAP`), casual every 110
  (`min_gap`, its only knob; with no search its run 1 plays the same). (No search at the
  skilled player's looks, the other candidate, never reached rank 5.) Hands-off is medium
  (Nationalist) until `if` opens, and starts with it open (203: [sim.md](sim.md), *Hands-off*). With no ideology every tier commits to the Nationalist, as skilled does.
  The bars keep their intent: casual slower than medium, medium slower than skilled. Gone
  with the plain author: its research lists and builder weights, the tier plans and their
  plan file, `hh-sim search` (the medium and axis medium plans with it: nothing needed
  them), axes' `--handoff`, and casual's run-1 plan bar.
- **Players run plans (Matt, 2026-11-28; 147).** *What to do* is a plan (data: phases keyed
  to landmarks, never days); *how to play it* is the agent. *Since 200* every tier plays the
  one hand-written arc plan, the planner under the author choosing what to build and research.
  *Sparse looks (Matt, 2026-11-28; 154):* at a look every player resolves a whole purchase
  chain (buys what the target needs, inputs included, from credits past the price) and never
  leaves a dependency for the next look; casual leans on programs between looks, and where
  it can't, that is reported as a design finding about automation. *Teach casual first
  (Matt, 2026-11-29; 171):* its sparse-look purchases include land, as a casual human
  glancing in would (the planner's picks now carry the Research Lab's circuits chain).
