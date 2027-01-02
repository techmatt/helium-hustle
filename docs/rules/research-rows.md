# Research: the rows

Part of [research.md](research.md) (a sibling page, split in 375 at the size margin): the content, its groups and when each row shows. Buying, costs and effects follow research.md.

`content/research.json`: rows (some opened by Earth Tech rows, 271: a `visible_when`
`earth_tech {tech}`, `tech` an Earth Tech row's id, shown while the row is held: `git grep
'"earth_tech"' content/research.json` lists them, Grid Recalibration and Rich Fuel Mix among them; a `modifiers` effect sets several keys at
once: [earth_tech_rows.md](earth_tech_rows.md)), each with `cost`, optional `requires`, optional `effect`,
`visible_when`, `reveal_when`, a `category` and a placeholder `description`. A group (a
category) is revealed by its rows' `reveal_when`, a trigger of this run (the same on each row,
but for Recreation Dome Blueprints and the rows an Earth Tech row opens, revealed always, so
shown with their Earth Tech row before a Lab):

| Group | Revealed |
|---|---|
| Blueprints, Political Influence, Programs, Overclock Algorithms, and Accelerated and Priority Scheduling (*Self-Maintenance*) | always (their `visible_when` gates them) |
| Self-Maintenance, Extraction, Abstract Theorems, and Recreation Dome Blueprints | once a Research Lab is built this run (the silent one-off `research_lab_built` fired) |
| Market Analysis | once the first speculator wave has landed this run (the one-off `speculators_arrive` fired); Threat Forecasting alone also once ATLAS is met (`atlas_arrives` fired this run) |

The *Blueprints* category comes first: Basic Blueprints (always visible; no quest asks for it) unlocks the
Smelter, Launch Pad and Storage Depot, and the Refinery once the quest First Shipment is completed
in the career (until then its card lists "Refinery (after First Shipment)"); Advanced Blueprints (visible once
First Shipment is completed) the Battery, Fabricator and Research Lab; and
Recreation Dome Blueprints (placeholder, visible from the first retirement, Act 1's end, once its run's
Research Lab is built) the Recreation Dome, through those buildings' `requires`
([economy.md](economy.md)). Within a revealed group, items open by their `visible_when`
([events.md](events.md)):

| When | Shows |
|---|---|
| Its group revealed | Regolith Processing, Panel Efficiency, Liquid Cooling (*Self-Maintenance*; no effect of its own: Run Simulations `requires` it, [commands.md](commands.md)), Market Awareness, Threat Forecasting |
| First retirement (flag `retired`; Act 1's end, so from Act 2's first run, 288) | Daydreaming (Dream Protocols) and Thought Experiments (*Self-Maintenance*: Theorize, [commands.md](commands.md)); Efficient Dreaming once Daydreaming is bought; Class D Theorems once Thought Experiments is, each later tier (C, B, A, S) once the one before is (361, [boredom.md](boredom.md)) |
| The research it builds on owned (its flag) | Conditional Logic after Programming, Metaprogramming after Conditional Logic, Priority Scheduling after Accelerated Scheduling ([research.md](research.md)) |
| Market Awareness bought | Speculator Analysis and Trade Promotion |
| 10 shipments over the career (`shipments_completed`) | Shipping Efficiency |
| The quest Friends in High Places starts | Geopolitical Intelligence, Programming, Accelerated Scheduling |
| Earth Tech's Overclocking held (350; it opens the overclock commands) | Overclock Boost |
| Flag `swarm_revealed` (Act 2) | Precision Lithography (once its group is revealed: [research.md](research.md)); Proving Grounds Charter (250, *Blueprints*, no effect: the Proving Grounds' `requires`, [earth_tech.md](earth_tech.md)) |
| Chorus Tech open (flag `chorus_open`, 664) | Resonance Theory (*Chorus Tech*, last in the panel: a core, kept until the timeline ends, [chorus.md](chorus.md)) |

Propellant Synthesis shows once the career has seen the propellant discovery event (`event_seen`, 401), once its group is. The event fires once a career (`once`), on its shipment count (`content/events.json`) in whichever run first reaches it (in practice Act 1); from then on the item shows from the start of every run (its group once revealed), still bought each run, and the event's card never shows again. A save that already saw it counts. Act 2's side quest 2.a
Full Cluster's `research_count` counts the items bought this run (Archive-granted Blueprints
included); Market Awareness's one effect reveals demand, and it opens the Arbitrage Engine; Trade Promotion opens Promote and the
Market Cornering Analysis project, which only strengthens it ([projects.md](projects.md)); Speculator Analysis makes each
Arbitrage Engine remove more speculators and opens Speculator Dossier ([speculators.md](speculators.md)). The `research` panel
id is fixed in code (`research::RESEARCH_PANEL`). Unlocks live on the unlocked rows'
`requires` (`content/commands.json`, `content/buildings.json`), not here.
