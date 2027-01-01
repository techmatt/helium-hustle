# Rulings: sim players

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean),
split from [sim.md](sim.md) (188). What each knob named here is (`table_hold`, `cap_at`, ...):
[sim-knobs.md](sim-knobs.md); the ship knobs (`ship_day`, ...): [sim-knobs-act2.md](sim-knobs-act2.md).

- **Two players (Matt, 2026-12-03; 221).** The **generalist** is the default everywhere a
  player is used: the skilled tier (casual and medium are the same player knowing less:
  *Tiers*, below), the live autoplay (`strong` by default since
  354, below), `gameAtQuest`, the
  checkpoints, and sizing or pacing reads. The **expert** is the search-then-play player
  ([sim-expert.md](sim-expert.md)), kept intact and run only when Matt asks. Its stored strategies leave routine
  work: no stale marks or warnings in reports, no regenerating after rules changes.
  The debug autopilot's drivers (Accelerate) stay the expert's: they chase side content
  the generalist does not play. *Defaults (221, open):* "expert" is the live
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
  the color the fleet strip shows weakest, its heavy if one can be finished, else its light (Matt, 542:
  the new rule used plainly, no tuning; `ships::ship_project`), funded from what the projects that pay and the next purchase
  leave (no least share of income since 519), every completion again; excess funding left on. *(default, 378)*
  Only a class whose credits still owed the timeline's earning pace can pay by the arrival
  (`ship_reach`).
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
  rules revision, config, content, player or, since 495, engine code) into the tree; the stale-checkpoint warning stays as a
  backstop ([checkpoints.md](../checkpoints.md)).
- **The expert, the planner, the reference opening and players run plans:**
  [sim-expert.md](sim-expert.md) (split in 440).
- **Tiers differ by what the player knows to do, not by how often it looks (Matt,
  2026-12-21; 433;** it replaces 200's "the handicap is sparser looks alone"**).** All three
  are the generalist, each looking at a pace a person could keep. **Casual:** plain-line
  programs only, no speculator counters (no Arbitrage Engines, no Promote, none of their
  research; Market Awareness only outside Act 2, *default, 498*), the simple ship rule (the shortest
  color's ship, 542; no late-run rules). **Medium:** casual plus Promote, Arbitrage Engines
  and paying ATLAS (below); both take the simple talent order (449: no War Footing).
  **Skilled:** everything (strong stays skilled). The tiers' measure:
  fleet battle strength held at the arrival, timelines 2-4, paired seeds, casual < medium <
  skilled, each step clear of one SE. *Defaults (433):* the knobs are
  `agents::CASUAL_KNOBS` and `MEDIUM_KNOBS` ([sim-knobs.md](sim-knobs.md), *Tiers*); the
  simple ship rule also drops the late-run saving (`ship_day`); the reach test (`ship_reach`) is every tier's
  since 550; skilled and medium look every 15 days (`LOOK_GAP`; skilled's 1 to 10 read no
  stronger), casual every 45 (`CASUAL_GAP`). *Open (433, put to Matt):* at medium's looks
  casual's missing knowledge alone read within one SE of medium, so casual's place under
  medium also rests on its looks.
  *Defaults (498; [../generalist-research.md](../generalist-research.md)):* every tier prices Act 2's
  research by what it returns (a fixed order left casual at an untouched player's fleet), so research
  is not what sets the tiers apart.
  **Every tier sells whatever pays best (Matt, Dec 28; 545):** casual too, at its own looks, still with no Promote and
  no Arbitrage Engines; only `simple` sells Helium-3 alone (`steer=0`). *Defaults (484):* Skilled alone pays its leading ship class first and funds
  several projects at once; medium and casual play the simple ship rule; medium may fund a second
  project once credits pile up, while it gains and the tiers stay in order (Matt, 2026-12-27; 519): a second ship
  class beside the first, and since 545 casual's does too.
  *Default (545; read again with Warn Earth and kept, 659):* from timeline 2 every tier committed to the Nationalist plays for its rank 3 early in each run until the alert bar is full (`alert`): it is
  the plan any player is told, and a casual that knew it over a medium that didn't would cross the tiers. *Default (537):* of the timeline's own projects that pay, skilled funds
  all at once, medium two, casual one, and each the Foundation Grant first, before any of them, until all of its costs are paid (Matt, 538, 540) ([../generalist-projects.md](../generalist-projects.md)). *Defaults (519):* skilled alone gives the pads' loads
  and launches seats of their own (`quay`, only while something is promoted) and puts its best
  class's goods first (`lead`; since 551 `owed` does it for every ship and project already paid into, in every tier:
  [../generalist-growth.md](../generalist-growth.md)); skilled and medium buy energy
  daily, weigh a maker by what it saves (`grid`, `save`) and play a Humanist's free runs to rank 3 and a
  Rationalist's to rank 5 (`act2_rank`); every tier prices growth and energy at its buildings' real rates. Medium and skilled price an
  Arbitrage Engine with the waves still to come counted (Matt, Dec 29; 574). Resting a good, which 484's prompt expected of
  skilled, read level or worse, so no tier does. The **simple** player
  (`agents::SIMPLE_KNOBS`: two Helium-3 pads, one processor on Promote, no engines) is a measuring
  player for `hh-sim`, not a tier and not in the live autoplayer.
  *Default (575):* a `timelines` read warns of a tool a tier knows and stopped using; weak play is the first suspect
  ([../simulator.md](../simulator.md), *A tool a tier stopped using*).
- **Each timeline has an objective (Matt, Jan 1; 659; [../generalist-plans.md](../generalist-plans.md)).** "A key design goal of the game is that
  different timelines have different objectives", so a career no longer plays one ideology and every timeline alike. An objective is a few plain rules on the generalist, its
  ideology among them, in one short table. *Defaults (659, by reads):* three, Credits (Rationalist), Insight (Humanist) and Fleet (Nationalist). Skilled plays the best
  order found: Insight in timeline 1, then Fleet. Medium plays one an average player would think of: Credits, then Fleet (a second record timeline read no better). Casual has no
  plan: Fleet every timeline (Matt). A named ideology holds for every timeline while the objectives follow the plan, and the debug checkpoints play Fleet throughout
  (Matt, #23457).
- **Every tier warns Earth (Matt, Jan 1; 659):** while it is worth its processors, until the alert bar is full, by one estimate that asks less of a Nationalist by itself.
- **How they play Insight (Matt, Dec 30; 601; [../generalist-insight.md](../generalist-insight.md)).** Skilled keeps 2 to 3 processors on
  Introspect, medium 1 to 2, casual no more than medium. An Insight has one plain estimate of its worth, from what its talent points
  return over the career, used wherever Insight is weighed. Artificial Cognition is built again after timeline 1 only when it
  pays by that estimate. ATLAS is paid only for an action that would cost more than its Insight price, decided action by action (this
  replaces 477's 100%); paying is something medium and skilled know, not casual. Early runs use Dream.
- **How they play boredom (*default, 657*, under 652's weaker Dream; [read](../../experiments/results/657_sim_players_dream_and_current_rules/README.md)).** Every tier on every axis runs Dream from a third of
  the boredom cap, on at most two processors, and buys a Meditation Garden ahead of a Dome while the days it adds are worth its price.
  This is a plain correction, so casual plays it too, and so is the other: no tier begins a ship whose goods can't come in time
  (`ship_reach`: [../generalist-ships.md](../generalist-ships.md)). Longer runs still pay: retiring by hand at 75% of the cap read worse on the Nationalist
  and the Humanist. Re-read on the same rules and kept: both talent orders after 635, the 6% a talent point returns, the ranks an Act 2 run
  plays to, what Earth Tech is steered to, and the Laser Uplink funded when it pays.
- **Programs in the current language (Matt, 2026-12-21; 433).** The players write programs
  with what the language now has where a line earns its place (processors repeat, `until
  done:`, `fund <x> up to rank K`, `buy land up to N`; `if` and `while` for medium and skilled
  once Conditional Logic is had), under the simplicity prior; casual stays plain. *Defaults
  (433; each read is in its write-up):* a Fund line for a rank the run plays to carries `up
  to rank K`. Read no better, so not written: the target's `buy land up to N` and `build ... up to N`
  lines, an `if` on the pad fuel's buy with Programming and Conditional Logic bought in Act 2,
  and Overclock on a tab of its own. No use found for `until done:` or `while`.
- **Tiers keep their order (Matt, 2026-12-01; 200).** Casual slower than medium, medium
  slower than skilled. Hands-off is the expert at
  medium's looks (Nationalist) until `if` opens, and starts with it open (203: [sim.md](sim.md),
  *Hands-off*). With no ideology every tier commits to the Nationalist in Act 1, then to each objective's (659).
  *The tier tests (Matt, Dec 21, through the planner; 440; they replace 417's and 430's order
  check):* the order's measure is 433's (above; `scripts/farm_pair.py`), a read, not a test. Two
  tests stand beside it: each tier knows what the one below it does, and, on seed 1's first
  three runs, no tier gets farther than the one above it, ties allowed, counted in quests done and
  rank (*default, 537, open:* it counted projects paid, which a player may now decline or put off (all but the Foundation Grant, 538);
  all 16 seeds tie, so it shows only a stall)
  (a regression guard: a red one calls for the read, never for reworking the players' play; a
  stall it shows on many seeds is fixed in the player, *default, 501*:
  [../rules-changes.md](../rules-changes.md)).
- **The Telescope in run 2 is fine (Matt, Dec 5; 255, parked P1).** A skilled player
  finishing the Telescope in run 2 is fine; most new players will be far worse than the
  skilled sim. Since 288 Act 1 is one run, so the Telescope always finishes in run 1 and its checkpoint
  is taken there (the checkpoint maker matches the run Act 1's end just closed). The Telescope debug checkpoint (`telescope_run`, was `run3_telescope`) takes
  the run that finishes the Telescope, whichever run that is, instead of searching for rare
  run-3 seeds ([../checkpoints.md](../checkpoints.md)).
