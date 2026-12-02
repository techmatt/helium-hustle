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
  the planner's rollout code. The plain author and its tiers (casual, medium, hands-off)
  stay, with their plans and plan search. The Rationalist's run-2 rank miss and the
  Humanist's later Telescope are accepted for now, not to be chased
  ([strategies.md](../strategies.md), *Known weak*). The saved checkpoints are made by
  this player and regenerated with it.
- **Search, then a fast player (Matt, 2026-12-01; 197;** [strategies.md](../strategies.md)**).**
  A skilled player with general skill at this game, the tool later acts are sized with:
  prefer what generalizes over what wins one case. A search may take minutes to hours
  offline; the player plays what it found in seconds, with no rollouts of its own (or very
  few). A strategy is compact and readable (a balance read in itself), stored per rules
  revision with a stale mark and one command to regenerate, and is choices at the level of
  lines and timing, never a build order of counts: the player's model still handles the
  mechanics. *Objective:* a goal that can finish in the run, the fewest days to finish;
  one that cannot, its least-paid cost by the run's end, the one a project completes on,
  with the sum of paid shares as the tie-break, then what the run keeps, then credits
  (*Matt, 199;* 197's sum paid all the credits and almost no circuits). *Matt's logs are a yardstick only:* the player may not learn from or
  replay his actions. Tools on (boredom tools, Promote), the Nationalist first. No rule in
  the player names a specific building, command or research. *Defaults (197, open):* "what
  the run leaves" is the kept projects and side quests done, then credits;
  the name rule covers every source file the skilled player runs, test-enforced, and
  leaves the hand-written arc plan's projects and quests named. *Default (199, open):*
  the player has one strategy choice for the least-paid cost (`goal_from`: from a
  searched day, growth buys what raises it), and credits earned stay the last tie-break
  even where that leaves a run under a human's credits.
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
- **Players run plans; search finds the plans (Matt, 2026-11-28; 147).** *What to do* is
  a plan (data: phases keyed to landmarks, never days: build order and labs, research
  priority, banking targets, project choice, order and funding, pads and market, the
  retirement trigger); *how to play it* is the agent. The author (medium) runs
  plans; tiers differ by plan quality and look frequency (*199:* the skilled tier no
  longer runs a searched plan: above). *Every tier
  (Matt, 2026-11-28; 148):* plans own the opening (build order and counts, when to buy
  science and which research), the builder the fallback for what a plan leaves unset;
  medium (`author`) runs a searched plan restricted to be coarser than skilled (fewer phases
  and fields) at its normal looks, between casual and skilled. *Casual (Matt, 2026-11-28;
  149):* its own coarse plan (`casual`, coarse or simpler), searched at casual's own looks
  (`min_gap`), no longer the medium plan; it lands below medium and still makes real
  run-1 progress (past the Blueprints, toward 1.3 and the projects); matching medium isn't
  the goal. *Casual's research phase (Matt, 2026-11-28; 164):* casual's plan keeps a fixed
  research phase after the Blueprints; the search may tune it but never take casual's
  run-1 research back to the Blueprints alone. *Casual checks in more often (Matt,
  2026-11-29; 170, answering 164-1):* a looser `min_gap` than 120 (*default, 170:* `CASUAL_KNOBS`), and
  teaching the casual agent directly is fine (170: at sparse looks a plan's waiting
  research keeps the science from projects); the test guards run 1 past the Blueprints.
  *Teach casual first (Matt, 2026-11-29; 171):* its sparse-look purchases include land and
  the Research Lab's circuits chain, as a casual human glancing in would; then loosen
  `min_gap` only as far as the bar still needs ("somewhat"; *Matt, 2026-11-29, 171-1:*
  170's gap kept, simplest and least disruptive; casual may check in more often later). *Sparse looks (Matt, 2026-11-28; 154, replacing 149's `reserve=0,loads=40`):*
  at a look every player resolves a whole purchase chain (buys what the target needs,
  inputs like a Solar Panel's titanium included, from credits past the price) and never
  leaves a dependency for the next look; casual leans on programs between looks (selling,
  loading and launching, buying inputs), and where it can't, that is reported as a
  design finding about automation; casual's only knob is `min_gap` (its look
  frequency; *default, 170:* above the author's `hand_gap`, where sparse play starts; Matt's logged gaps are reported beside it for reference), and its
  bar is real run-1 progress that doesn't hinge on a knob. *The gate (Matt, 2026-11-28;
  154):* working toward an input's maker before buying it, and the energy reserve not
  redirecting to a Solar Panel short of inputs, stay sparse-look rules (gap past
  `hand_gap`); at frequent looks they cost medium and skilled their run-1 projects.
  `hh-sim search` finds each tier's plan offline by rollout on a few seeds, scored
  lexicographically (run 1's projects, then quest and milestone timing, then wasteful
  buying, then credits; *Matt, 2026-11-28; 164:* wasteful buying is the credits spent
  buying resources the player could make, ranked below the landmark days and above the
  credits tiebreak; *default (164):* regolith, ice, titanium and propellant, all of run 1,
  not science),
  seeded with a plan from Matt's record (an existence proof, not a target) and the
  hand-tuned rule; one committed file per rules revision; its default run about 30 minutes.
  *Skilled's plan (Matt, 2026-11-29; 164):* the committed propellant-researching plan stays
  over the score's best (`skilled_score_best`), which overfit its search seeds. *Fresh seeds
  (Matt, 2026-11-29; 170):* `--write` first plays the plan on seeds outside the search's and
  refuses one that falls well short there (`--force` writes it anyway); *default (170):*
  well short is a share of landmark cases (run-1 projects, rank 5, casual's bar) under 3/4
  of the search seeds', or days a seed over 120% of theirs.
  Other rungs move onto plans only where simple; the fixtures stay ([agents.md](../agents.md), *Plans*).
