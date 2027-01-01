# Rulings: Act 1

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Split from [game.md](game.md) (230) when that part reached the docs size margin: Act 1's
beats, quest line, side quests and unlocks, and its pads.

- **Act 1 is one run (Matt, 2026-12-07; 288, replacing the three-run arc,
  [projects.md](projects.md)).** No boredom cap in Act 1: boredom grows as before (Burnout
  starts the daily growth, commands add theirs) with no clamp from above and no forced
  retirement, and voluntary retirement isn't available either. *Default, not Matt's (288):*
  the yearly escalation after the last phase is off in Act 1, so a long idle run doesn't
  reach absurd numbers. Boredom shows as a plain number with its daily rate wherever it
  shows: no "/ 1,000", no bar, nothing that reads as a threat; Running on Fumes (309)
  doesn't fire in Act 1, and Burnout keeps its first paragraph and loses the second. **The Telescope ends the run at once:** when its
  quest first completes the run retires with no player choice, and Act 2 always starts on a
  fresh base; the calendar starts at 2120 on that new run's first day (this retirement's gap
  doesn't push it). Otherwise it is a normal retirement
  (`first_retirement` and what it opens); its scene replaces the forced-retirement modal, so
  the player isn't told twice. **Records:** the Act 1 run sets no personal best (longest
  run, credits, shipments, peak power); lifetime totals count it, achievements don't (321:
  earned from Act 2 on, [achievements.md](achievements.md)). The runs after it start with the
  Selene stipend ([game.md](game.md); 536, in place of a made-up record set at Act 1's end); Act 1's
  own gets none. **Ideology starts Act 2 at 0 (Matt, Dec 31; 635):** Act 1's end clears every axis's score, best rank and best score, and the
  career's best rank, so a rank-5 project needs rank 5 reached in Act 2. *Why:* Act 1 has no limit on its length, so a long one
  carried scores forward, and a rank 5 reached there opened its project in Act 2 at rank 2; it matches Act 1 setting no
  records. Friends in High Places still completes in Act 1, and later retirements are unchanged. **Moved to Act 2** (from its first run, and later timelines as before): side quests
  Full Cluster and Friends Everywhere (Act 2 side quests 2.a and 2.b; 2.b
  from timeline 2 since 489), projects Blueprint Archive and Foundation Grant, and the three rank-5
  ideology projects, held together so no axis looks better in Act 1; Big Launch too since 513
  (2.h). Act 1 keeps Lunar Cartography, Conditional Logic (a research since 452) and the Telescope; nothing replaces
  what moved. **Market Cornering Analysis and Speculator Dossier may open and be built in Act 1 too (Matt, Dec 31; 642):**
  they teach Promote, and what they carry into Act 2 doesn't help much. The Telescope's cost is Matt's; he adjusts it from play ([projects.md](projects.md)).
- **Act 1 follows the design doc's beats (2026-11-21).** Quests carry beat ids;
  [arc.md](../arc.md) is the beat → quest → status map, current state only. Performance
  tests belong in achievements, not the quest line (Signal Detected is built as the hands-free
  Set in Stone, 532; Open Horizons isn't built, a candidate in arc.md).
- **Act 1's main quest line (2026-11-26, numbers placeholders, in `content/`).** First
  Light (Solar Panels), Smelting (a Smelter; Matt's parked edit, 288), First
  Shipment (a titanium launch), Full Load (a full He-3 pad; the Launch Pads command opens),
  Double Duty (two Data Centers, two programs on one day; below), Supply Line (credits from launches this run), Friends in High Places (rank 5 on any
  axis; Geopolitical Intelligence and Programming open as it starts), Deep Space
  Telescope. A quest's number comes from its place in the chain, never the data. No Science
  quest (deleted 2026-11-26): players find Research Labs useful on their own. Blueprints is no quest: players work it out
  (Basic Blueprints shows from First Light and unlocks the Smelter, Launch Pad, Storage Depot and, once
  First Shipment is done, the Refinery; Advanced Blueprints, on sale from then too: Battery,
  Fabricator and Research Lab). **The Excavator needs no research, and the Refinery comes with Basic
  Blueprints (Matt, Dec 28; 544),** so a run has something meaningful to do before Advanced Blueprints: it digs
  from day one, and digs, refines and launches Helium-3 on 10 science. Two quest gates, each passed
  for good, protect a new player only: the Excavator opens with First Light (before it, one takes scarce energy
  while power is taught), the Refinery with First Shipment (before it, one starves the Smelter of Regolith for Helium-3 no
  pad takes yet). *Default (544):* until then Basic Blueprints' card lists "Refinery (after First Shipment)". A new game builds only Solar Panels and Data Centers; First Light opens Buy Science
  (credits and energy into science), the Excavator and the research view. First Light's completion
  grants 20 propellant once a career (Matt, 2026-11-27), a little over one pad launch's since 541; pads carry Titanium only
  while Smelting or First Shipment is active; a partial pad launches by
  hand from its card. Load Pads opens with the first pad. Supply Line never mentions
  speculators, who arrive on their own (playtest batch 1, 2026-11-25). *Default (095):* Friends in High
  Places reads this run's rank.
- **Double Duty teaches a second program (Matt, Dec 31; 630),** between Full Load and Supply Line: two Data
  Centers owned and two programs each running a line that takes a day, all on one day; programs already
  running count. *Why:* nothing else in Act 1 asks for a second Data Center or a second program, so Act 2's
  Parallel Processing would jump from one program to five, and Act 1 has no boredom cap, so it is the safe
  place to try two. It gives nothing (the processor is the reward) and no unlock waits on it. Programming
  isn't open yet, so all of it works from the right column, with no tutorial popup. Sim players pass it by
  *Sim quest* ([rules/cheats.md](../rules/cheats.md)). *Default (630):* the quest shows one bar, the programs
  that ran a line today, with no ticked parts (Matt: stands); its picture is The Base Runs Itself's.
- **Burnout and the rival AI leave the line (2026-11-25).** Burnout: the first time boredom bites is
  a modal story event (*default (095):* boredom's phase 2, once a career, `boredom_bites`);
  every forced retirement (Act 2 on) is a modal saying why the AI retired and that years
  passed. Act 1 never mentions timelines. The rival AI, ATLAS since 306, is Act 2's: he never
  appears in Act 1 (*default (095):* land draws his notice only once the swarm is
  revealed). Contest Claims was removed, not an approved feature (Matt, 266); ATLAS's counter
  is appeasement ([adversaries.md](adversaries.md)). Speculators are Act 1's adversary.
- **Side quests give permanent rewards (2026-11-25, placeholders).** They outlive every reset,
  as completions do (goals and rewards' numbers: `content/events.json`). Act 1 has none since
  Big Launch moved to Act 2 (Matt, Dec 26; 513: [act2-quests.md](act2-quests.md)). 2.a Full Cluster (Act 2 since 288): research 12
  items in one run (Matt, 2026-11-26); every run starts with some science. 2.b Friends
  Everywhere (Matt, Dec 24; 489): it starts in timeline 2 and asks for rank 5 on each axis in a
  single timeline, any runs of it; a save that completed it keeps it; ideology
  decays slower in the retirement gap. 1.c Blueprints for Everyone is cut (Matt, 2026-11-27,
  129); its Blueprint Archive stays a global project (placeholder costs, Act 2 since 288):
  while it counts as completed both Blueprints (and Propellant Synthesis, Matt, Dec 20; 417)
  are bought at every run's start (lost at a
  timeline's end, back when re-funded), and every blueprint research bought in an earlier
  run of the timeline is cheaper (its `research_discount`). *Defaults (095, 288):* 2.a counts every item
  bought this run, the Archive's Blueprints too; it hangs beside
  The Lunar Frontier once Act 2 has begun (flag `act2`).
- **Staggered unlocks (2026-11-26).** Research groups reveal by this run's triggers, so every
  run unfolds like run 1 (Matt, 117; research.md). Each run's first Research Lab opens
  Self-Maintenance and Extraction: Regolith Processing (more excavator output),
  Panel Efficiency (more energy per Solar Panel; a placeholder, Matt, 2026-12-01)
  and Liquid Cooling (opens Run Simulations, energy and ice into credits, no
  boredom, meant to pair with the Ice Extractor). The program language's researches:
  [programs.md](programs.md), *Three researches*. The first retirement (Act 1's
  end, so Act 2's first run) opens the Retirement panel, and from then on Daydreaming, Thought
  Experiments and Recreation Dome Blueprints
  with each run's Lab. Each run's first speculator wave opens the Market Analysis group (483: Speculator
  Analysis makes Arbitrage Engines remove more). Friends in High Places' start opens Geopolitical
  Intelligence (no overclocking in Act 1 since 350: Earth Tech's Overclocking opens it). **Global projects open at Friends in High Places (Matt,
  2026-11-26; 288):** its start opens the Projects panel with Lunar Cartography (its
  costs: [rules/costs.md](../rules/costs.md)), and the Conditional
  Logic research once Programming is owned (Matt, Dec 12, 348: `if` never before the Programs view
  that adds it); the first retirement adds Blueprint Archive and Foundation Grant.
  The Recreation Dome is never ungated (Matt, 2026-11-25): it needs its own Blueprints research,
  Recreation Dome Blueprints, shown from the first retirement; Programming shows from
  Friends in High Places' start on, every later run too (Matt, 2026-11-26, question 111_1); Propellant Synthesis shows with the propellant discovery alone, which fires once a career, on the 4th shipment of whichever run first gets there, the item then shown at every run's start, still bought each run (Matt, Dec 18; 401). The main quest
  line marks only significant things: never "research this"; a beat may be an untelegraphed
  expectation. A Refinery's regolith upkeep is more than one excavator makes
  (`content/buildings.json`).
- **Act 1 is mostly a tutorial (2026-11-22).** The phase before programming is fully
  unlocked gets no special design effort, trivial special cases at most. So program players
  get no count or rate readings before research unlocks them (059's default stands).
- **Pads start with No cargo (2026-11-23).** Players must learn to pick a pad's cargo: a new
  Launch Pad mid-run and every pad a run starts with has No cargo, idle until a good is picked
  (Load skips it, `idle_pads` counts it); No cargo stays one of a pad's choices. Every sim player and script picks a cargo. *Defaults (069, 074):* First Shipment
  teaches it; the sim players' pick is one fixed hand, the first good a pad may carry now
  (`agents::pick_cargo`: Titanium during Smelting and First Shipment, else the loading priority's first); the Launch Pads tile shows a red dot while a working pad has No cargo.
- **No self-launching pads (Matt, 2026-11-28).** No self-launching pads and no extra
  launch automation before Full Load is done for idle play; playtests decide if anything is needed. Design goal:
  self-launching should be unwise, since adversaries (speculators) can drive a good's value so
  low that launching blindly is unprofitable. Casual's sensitivity before Full Load is done (154) is accepted,
  not a rules problem.
