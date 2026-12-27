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
| `never` | never |
| `all_of` | every sub-objective is latched ([events.md](events.md), *The quest chain*) |
| `all_now` | (299) every condition in `all` holds now, nothing latched (no `all_of` inside): a project unlock needing two things, the Ships group's rows ([projects-ships.md](projects-ships.md)) |
| `ideology_rank_any` | some axis's current rank this run is at least `rank` |
| `ideology_rank` | never in Act 1 (288); else this timeline's best rank on `axis` reached `rank` and the run's rank is at least `rank / rank_fund_divisor` (2) rounded down (246; [projects.md](projects.md)) |
| `project_enabled` | an event's `enable_project` enabled the project this run |
| `quest_active` | the quest is active now or completed in any run |
| `flag_set` | the flag holds: a career flag, a live project `flag` reward's ([projects-rewards.md](projects-rewards.md)) or a held Earth Tech `flag` ([earth_tech.md](earth_tech.md)) |
| `retirements` | the career's retirements, forced or chosen, reach `count` |
| `adversary_present` | the adversary has shown itself (`adversaries::present`): a speculator wave has landed this run ([speculators.md](speculators.md)); ATLAS has been met in the career ([atlas.md](atlas.md)) |
| `boredom_near_cap` | boredom is at least the boredom module's `fumes_share` of its cap; never in Act 1, which has no cap ([boredom.md](boredom.md); Running on Fumes) |
| `trade_credits` | this run's launches paid at least `amount` credits in all (`stats.trade_credits`, [shipments.md](shipments.md)), from before the quest's start too |
| `launch_demand` | one full launch this run, a pad's or the Mass Driver's, sold at a demand of at least `at_least`: the good's market demand then, speculators counted, a completed project's multiplier (the Fusion Accord's) not; 1 for a first full launch sold at 100% ([shipments.md](shipments.md); 513) |
| `launch_cargo` | one launch this run carried at least `amount` of `resource` |
| `launch_full` | one launch this run carried a full pad (the pad capacity, [shipments.md](shipments.md)) of `resource` |
| `quest_launches` | (363; 299's `timeline_launches`) the launches made this timeline while the active quest's condition is this one, each weighted by how full it was and the Mass Driver's included (`Timeline::quest_launches`, [shipments.md](shipments.md)), reach `count`; launches before the quest opened don't count, and a fall starts the count again (2.3 Feed the Yards) |
| `research_count` | at least `count` research items are bought this run (any, the Blueprint Archive's included) |
| `ideology_rank_each` | this timeline's best rank on every axis is at least `rank` (a timeline's end clears the bests) |
| `ideology_ranks_now` | (501) the run's rank on every axis is at least `rank` now, on one day; bests don't count (2.e Known on Earth) |
| `land_owned` | (501) at least `amount` land owned now, free and built on (`economy::land_owned`, what ATLAS reads; 2.f Early Warning) |
| `resource_held` | (501) at least `amount` of `resource` in stock now (2.g Charged Start) |
| `project_completed` | the project is completed ([projects.md](projects.md)) |
| `ship_built` | (299) a Ships-group project has completed this timeline (2.d A Ship of Your Own) |
| `earth_builds` | (299) Earth's yards build the warship class `ship` this timeline: the battle config's starting classes and each held Earth Tech `ship` effect (`earth_tech::open_ships`) |
| `talents_spent` | (299) at least `count` talent points are spent in the Cortex's active build (2.c Know Thyself; [cortex.md](cortex.md)) |
| `calendar_year`, `battle_won`, `quiet_days`, `earth_tech_points`, `earth_tech`, `swarm_repelled`, `vault_holds`, `super_timeline`, `victory` | the later acts': [timeline.md](timeline.md), [earth_tech.md](earth_tech.md). `calendar_year` holds once a calendar runs and reads `year` or later (`act2_opened`'s 2100); `quiet_days` is unused; `battle_won`: a timeline ended `won` ([arrival.md](arrival.md)) |
| `fleet_share`, `wave_won` | 258: Earth's fleet strength at least `share` of wave 1's; the arrival's wave `wave` beaten, this timeline or an ended one ([arrival.md](arrival.md)) |
