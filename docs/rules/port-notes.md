# Port notes

Where the Godot build's handoffs and its data disagreed, and what the engine took, by the rules page
each belongs to ([README.md](README.md)); revision 1's own list:
[port_notes.md](../../experiments/results/004_rules_revision1/port_notes.md).

## Boredom

Of [boredom.md](boredom.md).

- Conflict: cap. The handoffs say 500 + 100 per Recreation Dome; the data's `boredom_max` is
  1000. By ruling the base is 1000 in config (`base_cap`, as in the Godot build Matt played;
  rules revision 3), and the dome's 100 is its content `store` effect.
- Conflict: the phase 3 to 5 event texts' Dream figures: [Dream](#dream);
  the phases change only the growth rate.
- Candidate: the day. A tick grows boredom at the run's current day, the day count rises at
  the end (Godot's "advance day" last), forced retirement is checked after it, and the next
  run starts at once.
- Candidate: a project's command boredom values replace the commands' own (the AI
  Consciousness Act's on Introspect since 283; Sell Cloud Compute's before); the handoffs say
  only that it modifies them.
- Changed: Sell Cloud Compute adds 0.5 boredom an execution (Matt, 191; 0.3 since 163, the
  Godot data's 0.1 before): boredom is its deterrent.

## Career

Of [career.md](career.md).

- Conflict: starting credits (the Selene stipend's share). The handoffs say best run credits / 100; the data's
  `career_credits_bonus_fraction` is 0.02 (/50). The engine takes neither: its fraction is
  sized so each run's head start makes up for the retirement gap's fewer runs (358).
- Starting land, milestones and quests' run filter: [economy](#economy),
  [events](#events).
- Candidate: peak power is the gross energy buildings made in a day.
- The port put every processor on Program A at a run's start; since 436 one, the rest free.
- Candidate: the day. Forced retirement is checked after the day count rises, and the next
  run starts at once, in the same tick.

## Commands

Of [commands.md](commands.md).

- Conflicts, the engine's pick: the overclock cap is `overclock_base_cap`, raised by Overclock Boost (the text
  said "+200%"); Buy Ice needs nothing (handoffs wanted an Ice Extractor); research
  `unlocks_commands` is dropped for each command's `requires`.
- Candidates (Godot port): a repeat count; the output-cap skip, on any product its output
  would pass (Matt); every command needs its full cost, conversions too (Matt); one x1.05 overclock stack per execution; AI Consciousness Act's
  boredom values replace the commands'.

## Demand

Of [demand.md](demand.md).

The level, its launches and Promote are this game's own (Matt, 483). What is left of the old
build is the swing:

- Conflict: noise frequencies were 0.025-0.07 in the handoffs, 0.018-0.05 in the data; the
  engine takes the data.
- Candidate: 4 octaves with gradients hashed from a per-good key drawn each run, all fixed point.
- Candidate: the tiers shown before Market Awareness and their bounds (config).

## Dream

Of [dream.md](dream.md).

- Conflict: Dream. Handoffs: flat, -2 boredom x 1.05^humanist rank. Data: effect
  `dream_echo`, and phase events say Dream effectiveness falls to 20/15/10%. Ruling: flat
  Dream (module `dream`, variant `flat`); the phase events are gone (309). The rank factor is linear (Matt, 515:
  [ideology.md](ideology.md)).

## Economy

Of [economy.md](economy.md).

- Conflict: land purchase. Handoffs: 15 credits, x1.5, 10 land; data: 200 credits, x1.5,
  15 land. The engine takes the data.
- Conflict: starting land. Data starts a run with 30 land, a Solar Panel and a Data Center;
  the 30 is free land, and starting buildings take none.
- Changed: the data's Arbitrage Engine requires research `market_analysis` (not a research id);
  the engine requires research Market Awareness (Matt, 2026-11-26), so it isn't buildable the
  moment the first speculator wave lands.
- Candidate: starting buildings take no land and selling one refunds none; they still count
  toward the price (the second Solar Panel costs 30 credits, as in Godot's opening).
- Candidate: a new Data Center's processor starts unassigned; losing processors unassigns
  from the last program first.
- Candidate: cost curves use exact whole powers ([the rounding rule](numbers.md#rounding)).

## Events

Of [events.md](events.md).

- Candidate: quests ignore a `game_start` run filter (First Light's would strand the chain after run 1).
- Candidate: one-off events fire once per run; `shipment_completed` counts this run's
  shipments.

## Ideology

Of [ideology.md](ideology.md).

- Conflict: ranks. The handoffs make rank *n* cost 100 × 1.5^(n−1) (a geometric series); the
  data has `rank_thresholds` 70/175/333/570/925. The engine is geometric: the item's design
  doc and `handoff_active` ("formula has changed") make the thresholds stale. The base and
  growth are config.
- Decision (rounding): rank thresholds use exact whole powers (`Fx::pow_int`). Only the gap's
  daily decay factor goes through `libm`.

## Programs

Of [programs.md](programs.md).

- The processor rules are Godot port candidates; everything past commands is new (picks:
  docs/rulings/programs.md). Commands': [commands](#commands).

## Projects

Of [projects.md](projects.md).

- Changed: the first retirement enables Foundation Grant, and Friends in High Places' start
  the Projects panel (the Godot data had Market Awareness, a quest no longer in the line).
- Changed (246): Grid Recalibration is a research item ([research.md](research.md)); Market Cornering Analysis and Speculator Dossier are global,
  with their Godot costs and effects kept (Matt judges their strength later).
- Candidate: a `quest_active` gate holds while the quest is active or after it is
  completed (the Deep Space Telescope stays fundable after its quest completes).
- Candidate: a project's `command_boredom` values replace the commands' own boredom per
  execution rather than adding to it; the AI Consciousness Act's only entry is Introspect's
  (283; it replaced Cloud Compute's ×1.5).

## Research

Of [research.md](research.md).

- Godot's overclock cap text and data disagreed: the base cap is config
  (`programs.overclock_base_cap`), Overclock Boost's `overclock_cap` raises it. Its research
  `unlocks_commands` lists were dropped (a command's `requires` is the one home), and
  Shipping Efficiency's per-Load base lives once, in `shipments.load_per_execution`.

## Shipments

Of [shipments.md](shipments.md).

- Conflict: load per execution was 5 in both the command effect and `game_config`; the engine
  keeps one home, the config's `load_per_execution`.
- Ruling (Matt, Dec 18; revision 155): the launch cooldown is a return timer, blocking loading
  as well as launching (the handoff's 10-day launch-only cooldown before); its days
  (revision 209) and the pad's capacity (revision 215) are Matt's numbers (Dec 26).
- Candidate: a manual launch needs only some cargo (not a full pad) and fuel, and works on a
  paused pad.
- Ruling (revision 4; 267): a loaded pad may switch goods; its cargo returns to the stockpile,
  past the cap if need be (an unload is a one-off transfer).
- Ruling (Matt, 2026-11-23; revision 22): players must learn to pick a pad's cargo, so a new
  pad, and every pad a run starts with, has No cargo; the quest First Shipment teaches it.
- Candidate: `shipment_completed` events and the shipments-this-run achievement count this
  run's shipments.
