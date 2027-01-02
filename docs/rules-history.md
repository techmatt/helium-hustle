# Rules history

One row per `RULES_REVISION`, newest first: what changed in play and why. A row is written
short once, under about 400 bytes (a numbers-only change's is one line), and never trimmed or
edited again (Matt, 2026-12-23; 469). The detail is in git and each item's write-up.

Older rows sit in parts, unchanged: [revisions 256-280](rules-history-256-280.md),
[revisions 231-255](rules-history-231-255.md),
[revisions 204-230](rules-history-204-230.md),
[revisions 176-203](rules-history-176-203.md),
[revisions 130-175](rules-history-130-175.md),
[revisions 101-129](rules-history-101-129.md), [revisions 61-100](rules-history-61-100.md),
[revisions 1-60](rules-history-1-60.md). Only when a new row would put this page past the docs
cap does its item move every row but the newest ten, as they are, to a new part
`rules-history-<first>-<last>.md` and link it here.

| Revision | Item | What changed | Why |
|---|---|---|---|
| 295 | 665_core_sources_and_ship_prices | Every source of cores gives one a timeline: Core Reconstruction no longer repeats, and Fringe's row 11, empty until Chorus Tech opens, gives one. A light warship costs 53,000 credits (was 60,000), its good, the heavies and AEGIS in step. A hand action that changes nothing ends no hands-free streak. 294 → 295. | Matt (Jan 1): more cores should come from new things to do; 659's read of the ship price. |
| 294 | 664_chorus_tech_draft | Chorus Tech, a draft: from the timeline after the first win over the Resonator, each starts with 1 core; Core Reconstruction and Resonance Theory give more; cores buy seven picks for the timeline. The hidden research Modular Construction is gone; its rule is a pick. Plays the same before that win. 293 → 294. | Matt (Jan 1): the first built piece of Act 3, to play with. |
| 293 | 663_resource_reserves_and_short_numbers | One reserve for each resource, by hand or by `reserve` lines, with one switch: projects, Load Pads and the Mass Driver never take a stock below it. `load pads ... above` is gone. Numbers in programs may be short (`1k`, `1.5M`). Plays the same until a reserve is set. 292 → 293. | Matt (Jan 1): an `if` can't hold a line for projects, and only Load Pads had a true reserve. |
| 292 | 658_warn_earth_and_alert_rates | New command Warn Earth (timeline 2 on): 2 credits, 1 energy, +0.75 alert; done at a full bar. The Telescope fills 25% of the bar by the first scout (was 50%); a scout adds 2 a day (was 10). Full yard output 1,950 to 3,150 a year (was 1,350 to 3,750). Ship prices in their rows, as charged; `ship_price_mult` gone. 291 → 292. | Matt (Jan 1): alert should be planned for, by every ideology, and the years before the scouts should count. |
| 291 | 654_finer_intel_ranks | A swarm intel rank takes 2,000 intel (was 5,475) and makes the arrival's ships 1.05 times as strong (was 1.14): the same curve in smaller steps, about 4% stronger on average, as less is lost to rounding down. 290 → 291. | Matt (Dec 31): killing a scout a few years sooner usually changed nothing the player could see. |
| 290 | 652_weaker_gardens_and_dream_rank | Each Meditation Garden adds 0.25 to every Dream (was 0.5). Dream gains 5% a Humanist rank (was 10%) and loses 2.5% below 0 (was 5%); the Dome and Theorize keep theirs. 289 → 290. | Matt (Dec 31): one Dream a day lasted a 14-year run; the Gardens and the rank multiplied each other. |
| 289 | 651_whole_unit_loads_and_small_fixes | Load Pads and the Mass Driver take whole units only, a Load's size rounded down too (was: fractions; 8.8 is now 8). `speculators countdown` has no value until the career has met them (was: the number). 288 → 289. | Matt (Dec 31): cargo is counted in whole units; a typed line read a countdown that could run out with no wave. |
| 288 | 645_retry_a_fixed_load_after_a_break | New action `retry_line`: as play goes on from a break on a `load` line, that line runs again on its program's next step if it was changed or would work now. The pointer stays. 287 → 288. | Matt (Dec 31): fixing a failed load changed nothing until the program came round again, which in a startup program may be never. |
| 287 | 641_breakdown_hovers_and_counts | The Foundation Grant costs 6,000 energy (was 8,000). 286 → 287. | Matt (Dec 31): 8,000 is sometimes hard for a novice, and the Grant is the project that makes early runs easier. |
| 286 | 635_talent_balance_act1_ideology_reset_and_two_cards | 13 weak talents are stronger; Lean Grid also covers Cryo Data Centers and cuts 1 Energy a copy. Act 1's end sets every ideology score, best and record to 0 (was: scores faded, bests kept). New card Retirement, at half the boredom cap. 285 → 286. | Matt (Dec 31): raise weak talents rather than cut strong ones; a long Act 1 carried ideology into Act 2. |
| 285 | 634_fixed_scout_flights_and_seeded_world | Scouts come by one fixed table, the same in every timeline (was: 1 to 4 drawn, every 7 to 9 years). A scout's stops and stays, and each run's price swings, are drawn from the seed and when they happen (was: from shared streams that play moved). 284 → 285. | Matt (Dec 31): playing a stretch again should never win or lose because the dice moved. |
| 284 | 633_quest_story_kept_when_its_turn_came | Plays the same. A quest counts as never opened only if its trigger never held before it was completed or skipped; one done the day its turn comes keeps its story (was: lost it). 283 → 284. | Matt (Dec 31): Act 1's story text must reach every player, and Supply Line's credits can be earned during Double Duty. |
| 283 | 630_act1_quest_double_duty | New main quest Double Duty, between Full Load and Supply Line: own two Data Centers and run a line in two programs on one day. No reward, no unlock moves; later Act 1 quests move up a number. 282 → 283. | Matt (Dec 31): nothing in Act 1 asked for a second program, so Parallel Processing jumped from one to five. |
| 282 | 629_quest_story_only_if_it_opened | Plays the same. The career records the quests, main or side, completed or skipped before they opened; their opening story is never shown, in a popup or in Story. 281 → 282. | Matt (Dec 31): a wave 1 won in timeline 1 told First Encounter's opening, untrue there, just before its closing text. |
| 281 | 627_speculators_wait_for_third_launch | Until a career has met the speculators, no wave lands before its third launch (any launch, in any run); one due sooner is passed over, as one too small is. 280 → 281. | Matt (Dec 31): cloud compute alone brought them before any launch, and their popup says they trade ahead of launches. |
