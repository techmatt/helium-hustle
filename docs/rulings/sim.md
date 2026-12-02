# Rulings: simulation, measurement and tooling

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).

- **Sim players.** The default sim player is independent of game speed: it acts whenever a
  decision is useful and skips ahead through stretches that need none. Attention and speed are a
  separate, occasional human model that maps ticks to real minutes ([agents.md](../agents.md)).
- **Sim players are proxies (Matt, 2026-11-30; 178).** When a sim player under-plays (a weak
  economy, never funding something, stalling), fix the player. Never size content down to fit
  it. *The skilled players play Act 1's three-run arc (Matt, 2026-11-30; 180; the arc:
  [projects.md](projects.md)):* each `axis_<axis>_skilled` search scores, after rank 5 by run
  2 (within the parity bars, below), the Telescope completed by the end of run 3, then the
  career days to rank 5 and to the Telescope, summed (*default, 180*). Plans may key phases to
  `run:2` (run 2 before 1.5: economy where it pays) and `run:3` beside 178's post-1.5 phase
  (`quest:qa_voice`). *Run 2 retires at rank 5 (Matt, 2026-11-30; 180, replacing his first
  answer to hold it open with Dream):* run 2 is not held open with Dream or a boredom tool (a
  little Telescope funding in it is fine, not the plan); run 3 is the payoff, its economy
  built and the Telescope funded from it, and the search's effort goes into run 3's phase
  (a phase's `retire`: the run retires as soon as it can). *Defaults (180):* a phase's
  `sustain` means Dream for a committed player too, who then buys a Refinery when nothing
  makes He-3; once a phase's build order is done, nothing else is bought while the capstone
  owes credits; the oracle plays its plan without rollout changes while an act capstone is
  open. While a phase's build order is short and still progressing, an act
  capstone takes only spare science and circuits, and a building eating a cost it is taking
  pauses once the capstone needs none of what it makes (*defaults, 178*). *Arc plans (Matt,
  2026-11-30; 183):* the skilled axis players' plans are a small integer vector for the
  whole arc (per-run building targets, research, a retire trigger, the Telescope's share of
  each resource), stalled building targets skipped (labs kept), run 3's Fabricator target
  built with its inputs first (Matt, 186: fix the player), searched by ±1 ascent and scored
  by what run 3 funds of a Telescope no run completes, each cost normalized by its rules-59
  cost (`4 × min + sum`: *default, 183*); no He-3 requirement. A climb step is one batch,
  farmable on remote workers (`hh-sim farm`). 185 ran the searches on the farm and re-sized
  the Telescope from run 3's net funding (Matt, message 5534). *Since 191* these searched
  arc players are the old stack: the skilled tier and the Telescope's sizing are the planner
  under the author's ([sim-players.md](sim-players.md), [projects.md](projects.md)).
- **Agent code is player code (022, default).** Sim agents' numbers (knob defaults, weights,
  caps) are strategy, not rules, so CLAUDE.md's "no defaults in code" does not cover them; a
  number that mirrors a config or content value says so in a comment.
- **Hands-off measure (036, default; redefined 2026-11-22).** "Runs are smooth" (Act 1's exit)
  is read by the `handsoff` player: it loads the best known loadout at every reset; its only
  hand move is a stale-run retirement (`stale_days` with nothing bought), a backstop since 062's `retire` line.
  Its programs are data, a loadout file in the repo, updated when the rules or the best
  loadout change; runs until `if` opens (and that one) are the author's, again after a
  timeline's end closes `if` (084) until the author re-funds Conditional Logic. Its
  measure is its credits a run and milestones from run 2 on as a share of the author's on the
  same seeds (the ladder's *Hands-off* table, [experiments.md](../experiments.md#measures)).
- **View (009, default).** `per_day` and `next_run` keep playing a day or a retirement on a
  copy (exact; they show the next day, not the last). *Sim players get their own view (Matt,
  2026-11-28; 138, overturns 009's "full view"):* `Rules::agent_view`, the one builder with a
  skip flag, leaves out the fields no sim player reads (`view::Shown`: next-run preview,
  breakdown, story, event texts, nav and others); reading one panics. Play is identical to
  the full view, checked on the pinned careers.
- **Oracle (013, defaults).** The oracle lives in `experiments/ceiling.json`; `hh-sim ladder` stays fast and `vs-human` excludes the
  oracle; it takes `--milestones`. Its strategies were a fixed table; on a plan (Matt,
  2026-11-28, below) they are the plan's options, and the table stays only for specs
  without a plan (`ceiling.json`'s oracle, `axes --fixed`). Its `Looks` and
  `milestones::Tracker` judge history milestones differently: the next oracle item moves it to
  `Tracker` semantics and re-pins.
- **Play logs across rules changes (Matt, 2026-11-27; 135).** A log loads tolerantly (a
  missing config key takes its default, with a warning); every log carries a play record
  written as the game plays (snapshots about every 10 days; milestones, projects, first
  rank 5, credits a day by run), never recomputed, kept small; `vs-human --skilled` reads
  the record, no replay; best-effort replay on today's rules reports where a log stops
  working; exact replay at the log's revision stays `scripts/baseline.py`'s.
- **Ideology parity (Matt, 2026-11-27; 130, targets placeholders).** One committed player per
  axis at each skill (funds its axis, uses its boredom tool, buys its tagged buildings, a
  sensible retirement), read by `hh-sim axes`. *On plans (Matt, 2026-11-28; 148):* each is
  a plan-run player on a plan searched to play its axis well (`axis_<axis>_<skill>`),
  replacing the strategy table and 131's hard-wired run-1 rule; `axes` reports each axis's
  result against the bars below, so a weak or broken axis shows as a number. Skilled (the oracle): run 1 finishes Blueprint
  Archive and Lunar Cartography but ends under ~80% of the rank-5 score; run 2 reaches rank 5
  on every axis, each axis's day within ±15% of the three-axis mean. Medium (the author, from
  Blueprint Archive, Lunar Cartography and Foundation Grant done): rank 5 within one run (its plan searched from a new game since 170; *171:* scored on both cases, the new game first, then this medium start).
  Levers: `rank_base_score` for when, per-axis tool strength and nudges for parity, Fund
  identical on every axis. *Default (130):* rollouts keep their foresight.
- **Players run plans; search finds the plans (147), and the planner (188):**
  [sim-players.md](sim-players.md).
- **Human floor (Matt, 2026-11-28; 147).** `vs-human --skilled` reports per milestone
  whether the skilled player is at or ahead of each logged human career; behind on a run-1
  milestone is a warning (kind `human`, `warning_checks.py --human`), never gating.
- **Projects in skilled run 1 (Matt, 2026-11-27; 131).** Projects open at Friends in High Places' start;
  finishing Blueprint Archive and Lunar Cartography in run 1 is the player's job: bank
  ahead, then fund both at the cap from the day they open (how long that takes is their
  costs over the funding cap). On rules 52
  (Matt, 2026-11-28) the agent and its plan meet it, never a rules change.
- **Roster (131, default).** Fixtures `random`, `greedy`; tiers casual (`casual`), medium
  (`author`), skilled (the planner under the author, Matt, 191:
  [sim-players.md](sim-players.md)); the ceiling `oracle`; the measure `handsoff`; the human
  models ([agents.md](../agents.md), *Roster*).
- **Set current quest (Matt, 2026-11-29; 173).** A debug dropdown (Cheats on) of every main
  quest in chain order. A pick starts a fresh career that the skilled player (`agents::skilled`,
  whatever the toolbar's Player; *default, 191:* committed to the Nationalist) plays headless, no boost, until that quest is
  current (autopilot target `current:<quest>`), with a progress line. Where it stalls short
  (`STALL` days with no main quest done), the game is taken from the day it last finished
  one (a scout run finds it; play is deterministic) and the complete-quest cheat finishes
  each quest left; the notice says so. Every scene up to the quest's act counts as seen.
  *Checkpoints (Matt, 2026-12-01; 193):* a quest with a saved checkpoint loads it instead
  (live play in the page took minutes from 191 until 197's rollout-free player); a quest with none (later acts) keeps the
  behaviour above.
- **Debug checkpoints (Matt, 2026-12-01; 193;** [checkpoints.md](../checkpoints.md)**).** A
  checkpoint is a saved game at the moment a quest becomes current, made natively by the
  skilled player (`agents::skilled`, committed to the Nationalist, its tools on) on one
  fixed seed: one career, a save as each Act 1 quest starts; the seed's run 2 reaches rank 5
  and its arc completes. Each records the rules revision it was made on; the debug menu
  marks one from another revision stale and still loads it if the save loads. One command
  regenerates them all. A checkpoint may also be named, not tied to a quest, and carry
  debug overrides that apply only to games started from it (cheats on), with no rules or
  content change for any override; the first, `run3_telescope`: run 3's first moment with
  the Telescope open and nothing funded, its four costs at 20,000 each. A play log started
  from one names its checkpoint and rules revision, and the sim player can start from the
  same checkpoint, seed and override to be read beside it. *Defaults (193):* an override is
  a cheat action in the game's state; a stale one that loads plays as this build's save.
- **The live autoplayer (Matt, 2026-11-28; 158).** A sim player Matt hands his live game to
  and takes back (web/README.md, *The autoplayer*): a debug toolbar in the bottom bar, cheats
  on only: On/Off, Player (casual, medium, skilled: the planner under the author, on its
  stored strategies with no rollouts, 197; *default:* with no ideology, the Nationalist), Ideology (none or an axis,
  which picks its axis plan); more
  parameters may come. It plays live at the speed set, through the UI's action path, with
  no stop conditions, waiting while a modal is open. Off saves a named checkpoint that
  reloads. It writes its own programs into the loadouts (its tooltip says so). The
  plan-runner runs in wasm through `hh-wasm`, on the committed plan files, no agent logic in
  TypeScript. One bot: the autopilot shares its seat. Its moves are tagged `by: autoplayer`;
  `vs-human` reads a mixed career as human only from where Matt took over. *Defaults
  (158):* not marked `accelerated`; casual with an ideology plays the axis's medium plan at
  casual's looks; Off after a reload; the 10 newest checkpoints kept. *Axis medium
  plans from a new game (Matt, 2026-11-29; 170):* searched from a fresh game, so medium and
  casual with an ideology play the axis medium plan from the start; this replaced 165's
  stopgap (Matt's ruling: their own plan committed to the axis until the medium start's
  projects; the reads: experiments/results/170_casual_and_axis_plans/).
- **Warning checks.** Surfaced, never gating; which are on: CLAUDE.md, *Warning checks*.
- **Judge paused (Matt, 2026-11-27).** The judge's M2-M14 lines and run 1's length bands
  (ticks and real minutes) for author and casual are off (`judge.paused` in
  `configs/sim/milestones.json`; no `balance:` lines from them) until the balance work
  starts, when they are rebased from Matt's play records. M1 stays judged, and 130's `axes`
  parity bars stay live.
