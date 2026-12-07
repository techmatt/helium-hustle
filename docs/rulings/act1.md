# Rulings: Act 1

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Split from [game.md](game.md) (230) when that part reached the docs size margin: Act 1's
beats, quest line, side quests and unlocks, and its pads.

- **Act 1 follows the design doc's beats (2026-11-21).** Quests carry beat ids;
  [arc.md](../arc.md) is the beat → quest → status map, current state only. Performance
  tests (Open Horizons, Signal Detected) belong in achievements, not the quest line (not
  built yet; candidates in arc.md).
- **Act 1's main quest line (2026-11-26, numbers placeholders, in `content/`).** 1.1 First
  Light (Solar Panels), 1.2 First Shipment (a titanium launch), 1.3 Full Load (a full He-3
  pad; Launch Full Pads opens), 1.4 Supply Line (credits from launches this run), 1.5 Friends in High Places (rank 5 on
  any axis; Geopolitical Intelligence and Programming open as it starts), 1.6 Deep Space
  Telescope. A quest's number comes from its place in the chain, never the data. No Science
  quest (deleted 2026-11-26): players find Research Labs useful on their own. Blueprints is no quest: players work it out
  (Basic Blueprints shows from 1.1 and unlocks the Excavator, Smelter, Launch Pad
  and Storage Depot; Advanced Blueprints, on sale once 1.2 is done: Battery, Refinery,
  Fabricator and, from 2026-11-25, the Research Lab, no longer gated on 2 Data Centers). A new game builds only Solar Panels and Data Centers; 1.1 opens Buy Science
  (credits and energy into science) and the research view. 1.1's completion
  grants a pad launch's propellant once a career (Matt, 2026-11-27); pads carry Titanium only while it is active; a partial pad launches by
  hand from its card. Load Launch Pads opens with the first pad. 1.4 never mentions
  speculators, who arrive on their own (playtest batch 1, 2026-11-25). *Default (095):* 1.5
  reads this run's rank.
- **Burnout and rivals leave the line (2026-11-25).** Burnout: the first time boredom bites is
  a modal story event (*default (095):* boredom's phase 2, once a career, `boredom_bites`);
  every forced retirement is a modal saying why the AI retired and that years passed, in words:
  Act 1 has no calendar and never mentions timelines. Rivals move to Act 2: none appear in
  Act 1 (*default (095):* land draws rival Attention only once the swarm is revealed). They
  have no counter (Matt, 266: Contest Claims removed, not an approved feature). Speculators are Act 1's
  adversary.
- **Side quests give permanent rewards (2026-11-25, placeholders).** They outlive every reset,
  as completions do (goals and rewards' numbers: `content/events.json`). 1.a Big Launch: one
  big launch's pay; a launch-pay bonus. 1.b Full Cluster: research 12 items in one run (Matt,
  2026-11-26); every run starts with some science. 1.d Friends Everywhere:
  career-best rank 5 on each axis, across runs; ideology decays slower in the
  retirement gap. 1.c Blueprints for Everyone is cut (Matt, 2026-11-27, 129); its Blueprint
  Archive stays a global project (placeholder costs): while it counts
  as completed both Blueprints are bought at every run's start (lost at a timeline's end,
  back when re-funded), and every blueprint research ever bought in the career is
  cheaper (its `research_discount`). *Defaults (095):* 1.b counts every item bought this run, the Archive's
  Blueprints too; 1.b hangs beside 1.3 (once a Research Lab is built), 1.d follows 1.5.
- **Staggered unlocks (2026-11-26).** Research groups reveal by this run's triggers, so every
  run unfolds like run 1 (Matt, 117; research.md). Each run's first Research Lab opens
  Self-Maintenance and Extraction: Regolith Processing (more excavator output),
  Panel Efficiency (more energy per Solar Panel; a placeholder, Matt, 2026-12-01)
  and Liquid Cooling (opens Run Simulations, energy and ice into credits, no
  boredom, meant to pair with the Ice Extractor). Process Telemetry shows once Programming
  is bought (Matt, Dec 6; 281: placed, its readings lifetime). The first retirement opens the Retirement panel, and from then on Daydreaming, the boredom research and Recreation Dome Blueprints
  with each run's Lab. Each run's speculators' arrival opens the Market Analysis group (Speculator
  Analysis opens Disrupt Speculators). Friends in High Places' start opens Geopolitical
  Intelligence, its completion Overclock Protocols. **Global projects open at Friends in High Places (Matt,
  2026-11-26):** Friends in High Places' start opens the Projects panel and Blueprint Archive, Conditional
  Logic, Lunar Cartography and Foundation Grant (placeholder costs since 130:
  [rules/projects.md](../rules/projects.md), *Content*). A first retirement
  before Friends in High Places still opens Projects with Blueprint Archive, Conditional Logic and Foundation
  Grant, as before.
  The Recreation Dome is never ungated (Matt, 2026-11-25): it needs its own Blueprints research,
  Recreation Dome Blueprints, shown from the first retirement; Programming shows from
  Friends in High Places' start on, every later run too (Matt, 2026-11-26, question 111_1); Propellant Synthesis shows with the propellant discovery alone. The main quest
  line marks only significant things: never "research this"; a beat may be an untelegraphed
  expectation. A Refinery's regolith upkeep is more than one excavator makes
  (`content/buildings.json`).
- **Act 1 is mostly a tutorial (2026-11-22).** The phase before programming is fully
  unlocked gets no special design effort, trivial special cases at most. So program players
  get no count or rate readings before research unlocks them (059's default stands).
- **Pads start with No cargo (2026-11-23).** Players must learn to pick a pad's cargo: a new
  Launch Pad mid-run and every pad a run starts with has No cargo, idle until a good is picked
  (Load skips it, `idle_pads` counts it); No cargo stays one of a pad's choices. Old saves keep
  their pads' goods (a state reads back as saved; the web autosave of another revision is still
  discarded, by *Saves* in [engine.md](engine.md)). Every sim player and script picks a cargo. *Defaults (069, 074):* quest 1.2
  teaches it; the sim players' pick is one fixed hand, the first good a pad may carry now
  (`agents::pick_cargo`: Titanium during 1.2, else the loading priority's first); the Launch Pads tile shows a red dot while a working pad has No cargo.
- **No self-launching pads (Matt, 2026-11-28).** No self-launching pads and no extra pre-1.3
  launch automation for idle play; playtests decide if anything is needed. Design goal:
  self-launching should be unwise, since adversaries (speculators) can drive a good's value so
  low that launching blindly is unprofitable. Casual's pre-1.3 sensitivity (154) is accepted,
  not a rules problem.
