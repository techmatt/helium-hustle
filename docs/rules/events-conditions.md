# Event conditions

Part of [events.md](events.md) (split in 299, when the table outgrew that page): every
`condition` a quest, a sub-objective or a one-off event may carry, and a project's
`unlock` ([projects.md](projects.md); `all_of` is refused there). A project row reads the
same conditions through `events::holds`.

| `condition` | Holds when |
|---|---|
| `building_owned` | at least `count` owned this run (bonus buildings included) |
| `shipment_completed` | this run's shipments reach `count` |
| `research_completed` | the item is bought this run |
| `immediate` | always |
| `all_of` | every sub-objective is latched ([events.md](events.md), *The quest chain*) |
| `ideology_rank_any` | some axis's current rank this run is at least `rank` |
| `ideology_rank` | never in Act 1 (288); else opened and held as [projects.md](projects.md) says |
| `project_enabled` | an event's `enable_project` enabled the project this run |
| `quest_active` | the quest is active now or completed in any run |
| `flag_set` | the flag holds: a career flag, a live project `flag` reward's ([projects-rewards.md](projects-rewards.md)) or a held Earth Tech `flag` ([earth_tech_rows.md](earth_tech_rows.md)) |
| `retirements` | the career's retirements, forced or chosen, reach `count` |
| `adversary_present` | the adversary has shown itself (`adversaries::present`): a speculator wave has landed this run ([speculators.md](speculators.md)); ATLAS or CIPHER has been met in the career ([atlas.md](atlas.md), [cipher.md](cipher.md)) |
| `adversary_here` | (666) the adversary has noticed the player this timeline and, with `after`, that project is complete this timeline (CIPHER's projects) |
| `boredom_near_cap` | boredom is at least the boredom module's `fumes_share` of its cap; never in Act 1, which has no cap ([boredom.md](boredom.md); Running on Fumes) |
| `retirement_near` | (635) boredom is at least `boredom_share` of its cap (never in Act 1), or the player has retired since Act 2 began (flag `retired_in_act2`): then it fires with no popup, in Events only (`events::told_late`; the card Retirement) |
| `trade_credits` | this run's launches paid at least `amount` credits in all (`stats.trade_credits`, [shipments.md](shipments.md)), from before the quest's start too |
| `launch_demand` | one full launch this run, a pad's or the Mass Driver's, sold at a demand of at least `at_least`: the good's market demand then, speculators counted, a completed project's multiplier (the Fusion Accord's) not; for a run's first full launch under `first_full_launch`, that row's `demand` ([shipments.md](shipments.md); 513) |
| `launch_cargo` | one launch this run carried at least `amount` of `resource` |
| `launch_full` | one launch this run carried a full pad (the pad capacity, [shipments.md](shipments.md)) of `resource` |
| `quest_launches` | (363; 299's `timeline_launches`) the launches made this timeline while the active quest's condition is this one, each weighted by how full it was and the Mass Driver's included (`Timeline::quest_launches`, [shipments.md](shipments.md)), reach `count`; launches before the quest opened don't count, and a fall starts the count again (Feed the Shipyards) |
| `research_count` | at least `count` research items are bought this run (any, the Blueprint Archive's included) |
| `ideology_rank_each` | this timeline's best rank on every axis is at least `rank` (a timeline's end clears the bests) |
| `ideology_ranks_now` | (501) the run's rank on every axis is at least `rank` now, on one day; bests don't count (2.e Known on Earth) |
| `land_owned` | (501) at least `amount` land owned now, free and built on (`economy::land_owned`, what ATLAS reads; 2.f Early Warning) |
| `resource_held` | (501) at least `amount` of `resource` in stock now (2.g Charged Start) |
| `project_completed` | the project is completed ([projects.md](projects.md)) |
| `ship_built` | (299) a Ships-group project has completed this timeline (2.d A Ship of Your Own) |
| `ships_open` | (625) the Ships group is open: Earth Tech has opened a warship class this timeline (`projects::ships_open`; the card Your Own Warships) |
| `earth_builds` | (299) Earth's yards build the warship class `ship` this timeline: each a held Earth Tech `ship` effect opens, or the battle config's starting one while none is (`earth_tech::open_ships`) |
| `programs_same_day` | (564) today, at least `count` programs each ran a line that takes its program's day, a line that failed included; a note or another free line doesn't count, nor a program with no processor; and (630) at least `data_centers` Data Centers are owned that day, Cryo ones too (0: none asked). Nothing latches; the bar shows the programs, never full before the condition holds (Double Duty, Parallel Processing) |
| `hands_free_run` | (564) every condition in `parts` holds now and the run counts, having begun after the quest opened (595; *A run that counts*, below); nothing latched (Letting Go, The Base Runs Itself) |
| `credits_made` | (564) at least `amount` credits made this run (`stats.credits_earned`: before spending, a run's starting credits aside) |
| `buildings_total` | (564) at least `count` buildings owned now, every kind, free starting ones included |
| `full_pads` | (564) at least `count` full pads launched this run, every good's (the Mass Driver's launches aside) |
| `research_done` | (564) at least `count` research items completed this run (`stats.research_completed`) |
| `boredom_relieved` | (564) at least `amount` boredom taken off this run (`stats.boredom_relief`): what each source that can do it again really removed (Dream, Theorize, Domes, talents, project effects); a quest's one-time relief (The Lunar Frontier's 400) and a cheat's don't count (2.i Electric Sheep) |
| `talents_spent` | (299) at least `count` talent points are spent in the Cortex's active build (2.c Know Thyself; [cortex.md](cortex.md)) |
| `calendar_year` | a calendar runs and reads `year` or later (`act2_opened`'s 2100; [timeline.md](timeline.md)) |
| `battle_won` | a timeline ended `won` ([arrival.md](arrival.md)) |
| `earth_tech` | the Earth Tech row is held ([earth_tech_rows.md](earth_tech_rows.md)) |
| `scene_come` | (582, 594) the scene `scene` has come in this career, now or before (`timeline::scene_come`): an act's once its first quest opened, ATLAS's once he is met, a `year` or `scouts` one from its first occasion on, every later timeline past it (the moment stays on the scene row). The new systems' cards |
| `fleet_share`, `wave_won` | 258: Earth's fleet strength at least `share` of wave 1's; the arrival's wave `wave` beaten, this timeline or an ended one ([arrival.md](arrival.md)) |

**A run that counts** (564; `events::run_standing`): it began with the quest already open (Matt, 595;
`Run.quest_at_start`, set as every run starts: the run a quest opens in never counts for
it), began on the startup program
([programs-startup.md](programs-startup.md)) and is still hands-free, as the achievements mean it
([achievements.md](achievements.md)). When it doesn't, the quest gives the reason, the first that
fits: it began before the quest opened (595; no `needs` then); Metaprogramming isn't owned; it is the run's first day, so it still can (573: `needs` is then the step that does it from where the player stands,
`programs::first_day_step`, never one already done); no startup program is set; it didn't load this run; what the
player did by hand, and when. The view carries it as the quest's `run`, with each part's progress and, once it can't count, what the next run needs
besides (`needs`: a startup program, or Program A's unsaved edits saved or cleared).
