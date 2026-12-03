# Rulings: the game

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Programs have their own part ([programs.md](programs.md)); boredom and ideology theirs
([boredom.md](boredom.md)); projects, bonuses and retirement theirs
([projects.md](projects.md)); Act 2's calendar, falls and timelines theirs ([act2.md](act2.md)).

- **Pillars (locked).** Plans beat waiting: the game is solved by clever plans, manual early and
  programs later at high speed ("unlimited speed" is about 200x for now). Programs are the core
  identity. Boredom is a speed governor. No loss: stages are wins, and a finale is far off. No
  offline time: the game advances only while it runs in the browser. Numbers grow naturally.
- **Be intentional about what can be gamed (2026-11-21).** A solution that sounds "too
  boring" (idling, waiting it out, repeating the last run) must never work well. Every gate and
  quest condition states which boring strategies it rules out.
- **Speed.** Decisions happen at 1-3x with brief bursts to 5-20x. 200x comes later, once
  programs can automate more, behind tech not yet in the game. 200x is the player's fastest
  speed (2026-11-25): the Game Speed row ends there, cheats on or off. Act 1's speeds are
  ❚❚ 1x 3x 10x (Matt, 2026-11-26): 50x and 200x wait for Accelerated Scheduling, a permanent
  research unlock from Act 2 for about 2,000 science; a Cheats toggle, on by default, offers
  them for debugging ([act2.md](act2.md)); a save at 50x or 200x without it reloads at 10x. A new run
  starts at 1x after a retirement, whatever speed was set (Matt, 2026-11-26; 117).
- **Run-1 real time.** 1x stays 1 tick a second; the 25-35 real-minute target for run 1 is what
  moves ([principles.md](../principles.md)).
- **Tuning.** Every number is open. Matt plays the UI build and decides where fine-tuning
  starts. A better main story quest is designed later.
- **Placeholder content.** Many thresholds, texts and numbers are placeholders. Don't spend
  items adjusting them (reachability, wording) until content is designed for real; bug hunts
  and QA may list them, not fix them.
- **Act 1 follows the design doc's beats (2026-11-21).** Quests carry beat ids;
  [arc.md](../arc.md) is the beat → quest → status map, current state only. Performance
  tests (Open Horizons, Signal Detected) belong in achievements, not the quest line (not
  built yet; candidates in arc.md).
- **No legacy numbers (2026-11-25, standing).** When things are renumbered, nothing keeps the
  old numbers: no mapping column, alias or "was" note in content, code or docs. Content ids
  may stay as they are.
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
  Act 1 (*default (095):* land draws rival Attention only once the swarm is revealed), and
  Contest Claims goes with them (open once rivals first arrive). Speculators are Act 1's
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
  boredom, meant to pair with the Ice Extractor). Process Telemetry is out of Act 1: shown
  nowhere until Act 2 places it. The first retirement opens the Retirement panel and Chemical
  Energy, and from then on Daydreaming, the boredom research and Recreation Dome Blueprints
  with each run's Lab. Each run's speculators' arrival opens Market Analysis (Speculator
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
- **Prose round-trip (2026-11-25).** Every player-facing string in `content/` exports to one
  Markdown file grouped by screen (`content/prose.md`, committed) and imports back by id
  (`python scripts/prose.py`); ids never change, a missing id leaves its string alone. Each id
  carries a fingerprint of its exported text; import takes a partial file and skips an entry
  whose id is gone or fingerprint stale, unread (2026-11-27). Text Matt writes fresh comes
  unstamped and is applied by id (`import --unstamped`; 2026-11-28, 136). UI
  prose the engine's view carries (the run summary's line on why the run ended, the boredom
  phases' effect line) is content
  too, in `content/messages.json`. **One text per purpose (Matt, 2026-11-28, 141):** no field
  repeats or near-repeats another's; a pair collapses to one source the UI reads in both
  places (an event with a `story` has no `body`: its popup shows the story; the boredom
  phases share one `boredom_growth` effect line). Fields with a distinct purpose stay (a
  feed `summary`, mechanics `effect`/`reward`/`goal`), but a one-off's `summary` that
  near-repeats its own popup text is dropped and the feed shows the title alone (Matt, 142).
  Side quests may have a `payoff` too (amendment #4248), shown above the Reward on their
  completion.
- **Story modals (2026-11-23).** Each chain quest's transition pauses the game with two
  modals (Matt, 2026-11-28, 139): the finished quest's completion (its payoff, its reward
  under it), then the next quest's intro (its story, its goal under it, no reward; at an act's start its
  scene instead), in the
  mechanics style (story-ui.md, *Quest mechanics text* and *Popups*). **Text format (Matt, 2026-11-27; 135):**
  a quest has `title`, `story` and an optional `payoff`, each one text, panels split by a
  line holding only `--` and paragraphs inside a panel kept (no `body`: that is a one-off's);
  one panel a modal, one button, play resumes
  after the last; a chain's unread pages and the speed it resumes are in the save, so a
  reload mid-chain shows them again (082's deferral). No modal at game start but Act 1's scene (story-ui.md, *Act scenes*); side quests and one-off events pop up too (story-ui.md, *Popups*); sims
  never see them (UI only). Placeholder story for every Act 1 beat lives only in content
  (`story` and `payoff` on the quest rows); docs point at it, never copy it. Matt's story
  pass comes much later.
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
- **Adversaries are counts of entities (Matt, 2026-11-28; 155; candidate, design doc's
  Adversaries tab, *Entities*).** An adversary is a count of concrete entities (speculators,
  rival crews); zero is the goal. Attention is the pressure, hidden from the tracker:
  success in its domain raises it, and it sets the odds of a new entity arriving (the formula
  sets the odds, not the outcome). Entities act and stack (effects add; tiers are count
  thresholds). Counters remove entities (Disrupt Speculators drives out one speculator), and
  entities drift away on their own as pressure falls, in place of a decay number. A named
  rival is the character who talks to you; its count is its agents ("Halcyon · 2 crews").
  Open: arrival odds and drift as functions of pressure, per-entity effect sizes, count tiers.
  *Defaults (155):* pressure decays proportionally; the n-th entity's mark is first ×
  step^(n−1); a burst scales linearly with the count; the rival AIs share one count (crews)
  and keep their one tier (dumps and the land price while any crew is here). All
  placeholders ([rules/attention.md](../rules/attention.md)).
- **Speculators scale with the economy and splash (Matt, 2026-11-28; 162).** Manageable at
  typical early year-counts, critical late in a long run if ignored. Pressure rises with
  credits earned, not cargo. A plain count, "Speculators: N" everywhere (no "funds"), a pool
  per market; "Speculators" is the noun for the count and the pool's units alike (Matt, 165). A burst adds its full size to its target and `size × splash_scale(count) × u`
  to each other good (`u` per good), so the chart moves unpredictably; the scale is minor at
  1, major when many pile up. Engines drain a flat amount from every pool a day; the counters
  work on splashed pools unchanged. No Nationalist burst cancellation (never approved).
- **The day's rate is production less demand (2026-11-20).** What buildings and programs
  wanted counts, met or not, so Energy reads negative all through a brownout; a capped
  resource's rate is its uncapped rate. It is the Resources panel's per-day number (for the
  next day). *Defaults (035):* unmet demand counts only on an input that ran short; the rate
  counts everything the day's tick did to the stock (purchases by program lines, pad
  loading, boredom growth and Dream too).
- **Rules port picks (004, defaults).** The starting-credits bonus is 0.02 of the best run
  (`career.credits_bonus_fraction`), not the Godot build's /100. Ideology ranks are geometric
  ([rules/ideology.md](../rules/ideology.md)), not the data's `rank_thresholds`. Lunar
  Cartography and Deep Core Survey stay unreachable until the narrative pass. The boredom cap
  grows per Recreation Dome. Invented numbers (demand base, noise, coupling, cooldowns)
  are config candidates.
