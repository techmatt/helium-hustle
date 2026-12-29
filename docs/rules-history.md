# Rules history

One row per `RULES_REVISION`, newest first: what changed in play and why. A row is written
short once, under about 400 bytes (a numbers-only change's is one line), and never trimmed or
edited again (Matt, 2026-12-23; 469). The detail is in git and each item's write-up.

Older rows sit in parts, unchanged: [revisions 204-230](rules-history-204-230.md),
[revisions 176-203](rules-history-176-203.md),
[revisions 130-175](rules-history-130-175.md),
[revisions 101-129](rules-history-101-129.md), [revisions 61-100](rules-history-61-100.md),
[revisions 1-60](rules-history-1-60.md). Only when a new row would put this page past the docs
cap does its item move every row but the newest ten, as they are, to a new part
`rules-history-<first>-<last>.md` and link it here.

| Revision | Item | What changed | Why |
|---|---|---|---|
| 243 | 555_fleet_strength_and_battle_view | Shown fleet strength is a soft mean of three color strengths (`mix_power` 2/3; two colors 82%, one 58%; a colorless ship 62%), replacing "every 2% short costs 1%"; Armada and Overwhelming Force read it. No odds: strength left after a wave, in words. Space gets a battle-ahead view. No fight changes. 242 → 243. | Matt (Dec 29): the odds were badly wrong for uneven fleets. |
| 242 | 551_fleet_balance_two_ways | Own ships cost 8% less (`projects.ship_price_mult` 3.7 → 3.4). The Orbital Drydock costs half (25,000 credits, 1,300 titanium, 2,000 propellant), each copy ×1.3 (was ×1.25). The swarm is 7% stronger (`waves.swarm_scale` 7 → 7.5); wave 1 still reads 100. 241 → 242. | Matt (Dec 28): about 20 Earth ships and 5 own at the first win, won either way; a few early Drydocks pay. |
| 241 | 550_growth_without_ceilings | No ceilings: the credits record is (1 + C / 1M)^0.35, C before its own bonus; 8 launches give +1% shipyard output. Own ships ×5 dearer; the Orbital Drydock, +5% output a copy. Earth Tech rows 8 and 9 swap; Laser Uplink R1, cheaper; Vault R6; Rapid Cycling halves Mass Driver energy. Swarm scale 14.2 → 7. 240 → 241. | Matt (Dec 28): room to improve through Act 5; Earth builds most ships. |
| 240 | 549_programs_stay_across_runs | A new run keeps every program tab: its lines, source, unsaved mark and draft (was: every tab emptied); each starts from its top, processors as before. The startup program no longer loads over Program A's unsaved edits: A runs them, its light yellow. 239 → 240. | Matt (Dec 28): a new run should not destroy unsaved work. |
| 239 | 548_market_gates_and_carry_cutoffs | Market Awareness 250 science (was 100); Market Cornering Analysis opens with Trade Promotion. Ideology half-life 620 days (was 584), a carried score under 5 starts at 0; a crowd under 1 leaves. 2.1 removes 400 boredom, once. Timeline 1 starts Industry, Aerospace and Society at 50,000. 238 → 239. | Matt (Dec 28): potent engines cost more; no tiny leftovers; an easier first Act 2 run. |
| 238 | 545_fleet_balance_run | Every arrival wave is about three times as strong (`waves.swarm_scale` 4.8 → 14.2); shown strengths are rescaled so wave 1 still reads 100 (`waves.strength_scale` 0.03978 → 0.013447). 237 → 238. | Matt (Dec 28): the Resonator first falls about timeline 2 with optimal play, 4 for an average player. |
| 237 | 544_excavator_free_refinery_basic | The Excavator needs no research, only First Light done once in the career; the Refinery needs Basic Blueprints (was Advanced) and First Shipment done once. A Solar Panel makes 7 energy a day (was 6). 236 → 237. | Matt (Dec 28): something meaningful to do before Advanced Blueprints; energy was too tightly tuned early on. |
| 236 | 542_fleet_three_colors | Ships are three colors, light and heavy (Tender, Hornet, Cutter; Dreadnought, Ranger, Carrier), one price and strength a size; the Ark, counters and pairs go; the swarm gains Monoliths, each wave a third each type; a fleet short of a color loses strength; Earth builds its open types level; launches raise shipyard output up to 150%. 235 → 236. | Matt (Dec 28): simple to understand, diversity clearly good. |
| 235 | 541_easier_early_launches | A Load places 4 cargo (was 3; Shipping Efficiency's stays 5 and costs 250 science, was 500); a pad launch burns 16 propellant (was 20), 8 with Momentum Tether; the Selene stipend gives 20 propellant beside its credits. 234 → 235. | Matt (Dec 28): getting the first launches out was too painful early in a run. |
| 234 | 539_starter_projects_to_6k | The Foundation Grant (was 10,000) and Blueprint Archive (was 12,000) cost 6,000 credits; their other costs stay. 233 → 234. | Matt (Dec 28): a high price on the starters mostly delays the game. |
| 233 | 538_project_costs_round_2 | Six projects ([costs](rules/costs.md), *Projects*): the Foundation Grant costs more, Regolith among it, and gives 2 free Solar Panels (was 3); Lunar Cartography costs half, cuts land 20% (was 15%) and Excavators make 15% more; Blueprint Archive, Speculator Dossier and Universal Research Archive cost more, the AI Consciousness Act fewer circuits. 232 → 233. | Matt (Dec 28): his rulings on 537's proposal. |
| 232 | 537_project_costs_and_sim_players | Thirteen projects cost more, mostly two to three times the credits ([costs](rules/costs.md), *Projects*); ships and the rest as they were. 231 → 232. | Matt (Dec 27): projects were too cheap; funding one should be a real tradeoff. |
| 231 | 536_selene_stipend | The Selene stipend: every run after Act 1 starts with 10% of the timeline's best run's credits, at least 1,000 (was: no least, and a made-up 5,000 record from Act 1's end). Platform Vote counts a rank-5 project only if one run starts and finishes it. Railgun and Generous Neighbor swap rows. 230 → 231. | Matt (Dec 27): the first runs of Act 2 and of each timeline were brutal for new players. |
