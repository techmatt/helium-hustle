# Rules history

One row per `RULES_REVISION`, newest first: what changed in play and why. A row is written
short once, under about 400 bytes (a numbers-only change's is one line), and never trimmed or
edited again (Matt, 2026-12-23; 469). The detail is in git and each item's write-up.

Older rows sit in parts, unchanged: [revisions 231-255](rules-history-231-255.md),
[revisions 204-230](rules-history-204-230.md),
[revisions 176-203](rules-history-176-203.md),
[revisions 130-175](rules-history-130-175.md),
[revisions 101-129](rules-history-101-129.md), [revisions 61-100](rules-history-61-100.md),
[revisions 1-60](rules-history-1-60.md). Only when a new row would put this page past the docs
cap does its item move every row but the newest ten, as they are, to a new part
`rules-history-<first>-<last>.md` and link it here.

| Revision | Item | What changed | Why |
|---|---|---|---|
| 268 | 605_timeline_1_fall_summary | A fight records how many times timeline 1's first wave came again (`WaveFight.came_again`), for the battle summary's new Reinforcements row and reason. Display only: every battle plays as before. 267 → 268. | Matt (Dec 30): the summary said no fleet could have won; the numbers explain the loss and the scene after it carries the meaning. |
| 267 | 604_energy_shortage_order | On a day that can't pay every building's upkeep, buildings are paid by the rows of `content/upkeep_order.json`, the propellant chain and power plants first, each row settled before the next (was: content order, cheaper buildings slipping past ones that couldn't be paid in full). Days with enough are unchanged. 266 → 267. | Matt (Dec 30): a short dip in energy left his Fuel Cells off for good. |
| 266 | 602_busy_skies_and_ships_from_timeline_2 | Busy Skies follows The Base Runs Itself and opens once a timeline has ended; First Encounter follows it. So do the Ships group, AEGIS and A Ship of Your Own (were at Busy Skies' and Act 2's start); a card says so, and timeline 1's last credits are lost. Wave 1's strength shows once met. 265 → 266. | Matt (Dec 30): timeline 1's fleet read stronger than wave 1 and always falls. |
| 265 | 600_fleets_for_eighty_years | Own ships cost 40% less (`projects.ship_price_mult` 3.4 → 2.04). Shipyard output +25% (`production_base` 600 → 750, `production_growth` 24 → 30). Timeline Tycoon asks for 600,000 credits (was 850,000). 264 → 265. | Matt (Dec 30): 598's shorter timelines took the fleets; restore them, not smaller waves. |
| 264 | 599_intel_one_multiplier | Each swarm intel rank makes the swarm 1.14 times as strong (was 1.1) and no longer adds ships to the arrival's waves (`intel_extra`, `intel_extra_ranks` gone). 263 → 264. | Matt (Dec 30): two parts, one stopping at rank 4, were too much for something this simple. |
| 263 | 598_timelines_from_2120_and_talent_prices | Every timeline starts in 2120 with the tracks at 50,000 (was 2100 and 0 after the first); a Telescope fills 50% of the alert bar by 2160. Each talent point costs ×1.5 the last (was ×1.15); Logic's Introspect half +50% (was +25%); Conscience Vote and Broad Front by 2190. 262 → 263. | Matt (Dec 30): less to plan, and always eighty years; 20 points came too easily. |
| 262 | 596_space_view_scout_hunts_and_cards | A warship reaches its scout in one trip of about a week (was: a month a leg, a new leg each time the scout moved) and then fires every day, through its darts, until the scout is destroyed or teleports away; a ship whose scout goes turns at once. A day's fire is ×0.71, so scouts live as long as before. 261 → 262. | Matt (Dec 30): his ships drifted toward a scout without engaging it. |
| 261 | 595_hands_free_quests_need_new_run | Letting Go and The Base Runs Itself count only a run that starts after the quest opens (was: goals already met count, in the run it opened in too). That run's status says so before any other reason. 260 → 261. | Matt (Dec 30): in his play Letting Go opened and finished the same day, at no cost of a retirement. |
| 260 | 594_atlas_land_tax_and_system_cards | ATLAS's Land rush is now Land tax: 25% of every credit earned at 90 land to 60% at 300, fading as his other actions do (was: the land price ×2 to ×4). His share of new Insight is 0% unless set, and after a fall (was 100%). Four cards explain a new system once a career. 259 → 260. | Matt (Dec 30): the rush could be waited out; the player learns to pay him by choice. |
| 259 | 592_research_cheapest_goal | In an `until done:`, `research cheapest` (`below N` too) is done only when nothing it could buy is on sale (was: after one purchase), and holds the block when an `if` skips it; so does a `pick` until its row is picked. A skipped `set pads` no longer does. 258 → 259. | Matt (Dec 30): the block means "until all of these are bought"; pads are a setting. |
| 258 | 590_busy_skies_and_thirty_launches | Feed the Shipyards asks for 30 full pads (was 12). Earth's Armada is now Busy Skies, with a new story and payoff; its goal and what it opens stay. 257 → 258. | Matt (Dec 30): it opened in 2152, years before the first scouts; the new text holds in any year. |
| 257 | 587_garden_effectiveness | Meditation Gardens share one effectiveness, 100% as a run starts: each day it moves 10% of the way to the share of their energy that was paid. A Dream gains 0.5 × Gardens owned × it (was: × Gardens working then). 256 → 257. | Matt (Dec 30): on, Dream, off in three programs paid no energy for full relief. |
| 256 | 586_promote_buff_and_big_launch | Each Promote closes 1.5% of its gap to a 125% ceiling (was 1%, 100%), demand capped at 125% too, for 2 credits and 1 energy (was 3, 2); Trade Promotion 1,000 science (was 1,500). Big Launch asks for 110% demand (was 90%) and sells each run's first full launch at 125% (was 100%). 255 → 256. | Matt (Dec 30): promoting is worth doing in Act 2 without being a must. |
