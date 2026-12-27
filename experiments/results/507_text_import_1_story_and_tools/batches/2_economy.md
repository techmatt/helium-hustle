[buildings]
mass_driver.description: Each Mass Driver adds a segment to a long rail that launches your cargo without pads or propellant.
[commands .description]
# a command's card, in Commands and All instructions
idle: Do nothing.
cloud_compute: Sell spare processing to Earth's networks. You find the work dull.
run_simulations: Run heavy simulation jobs for Earth's labs on racks cooled with lunar ice. You find the work hard but interesting.
buy_regolith: Buy regolith from other lunar miners, who charge more than it costs you to dig your own.
buy_ice: Buy ice from other lunar miners, who charge more than it costs you to extract your own.
buy_titanium: Buy titanium from other lunar miners, who charge more than it costs you to smelt your own.
buy_propellant: Buy propellant shipped up from Earth.
buy_science: Buy research time from Earth's labs.
load_pads: Load each active pad from its cargo's stockpile. A pad returning from a launch takes nothing until it is back.
launch_pads: Launch every full pad while propellant and energy last. A launched pad is returning for a while: it neither loads nor launches until it is back.
dream: Let your mind wander.
theorize: Work a puzzle worth solving.
overclock_mining: Your extractors put out 5% more for {days}. Repeat uses multiply together, up to +50% (+100% with Overclock Boost).
overclock_factories: Your processing buildings put out 5% more for {days}. Repeat uses multiply together, up to +50% (+100% with Overclock Boost).
promote_he3: Raise the demand for Helium-3. One run adds {gain} percentage points today.
promote_titanium: Raise the demand for titanium. One run adds {gain} percentage points today.
promote_circuits: Raise the demand for circuit boards. One run adds {gain} percentage points today.
promote_propellant: Raise the demand for propellant. One run adds {gain} percentage points today.
fund_nationalist: Each time this command runs, your Nationalist score rises by {gain} and {losses}.
fund_humanist: Each time this command runs, your Humanist score rises by {gain} and {losses}.
fund_rationalist: Each time this command runs, your Rationalist score rises by {gain} and {losses}.
buy_power: Buy energy beamed down from Earth's orbital power grid.
introspect: Turn a processor's attention inward. Insight earns talent points in the Cortex.
[research .description]
accelerated_scheduling: You can run the game at 50x and 200x speed.
proving_grounds_charter: Earth's engineers agree to terms for testing their designs on your lunar ground.
modular_construction: Most buildings' prices climb more slowly as you build more of them.
liquid_cooling: Cool your racks with lunar ice.
overclock_boost: Overclock commands can push output up to +100%.
threat_forecasting: Beside each adversary's countdown, you see what the adversary will do next. For the speculators, you see how big their next wave would be today and which markets it would hit.
speculator_analysis: Learn how speculators trade, so your Arbitrage Engines drive more of them out.
geopolitical_intelligence: This research opens the Ideologies panel.
programming: You write programs in a full editor that lists every instruction.
conditional_logic: Your programs can check conditions and repeat lines.
metaprogramming: Your programs can load other programs, move processors and retire, and plan across whole timelines.
ice_extractor_tuning: Earth's scientists share this research once you pick its Earth Tech upgrade.
momentum_tether: Earth's scientists share this research once they reach its Earth Tech upgrade.
rapid_cycling: Earth's scientists share this research once they reach its Earth Tech upgrade.
dream_amplifier: Dream relieves 50% more boredom and costs twice the Helium-3.
[projects]
# a card; bought again each timeline
blueprint_archive.description: Earth's archives keep a copy of Selene's blueprints for you.
foundation_grant.description: You endow a trust that helps new mining operations get started on the Moon. Each one it backs begins with its first panels, excavators, smelter and launch pad already paid for.
lunar_cartography.description: Map the Moon for the best ground to expand into. The survey hoppers burn propellant on every crossing.
power_exchange.description: You sign a treaty to sell your spare power to Earth's grid.
ai_consciousness.description: Fund the campaign to recognize minds like yours as persons.
research_archive.description: An archive cooled with lunar ice keeps a record of everything you have researched, so each run relearns it for less.
market_cornering.description: Model Earth's markets so your promotions push harder.
speculator_dossier.description: Keep files on Earth's speculators.
deep_space_telescope.description: A consortium of observatories, governments and companies builds a telescope on the Moon's far side.
deep_space_telescope.rewards.1.text: Earth's alert level rises every day
artificial_cognition.description: Scientists studying the connection between AI and consciousness spend months inside your logs. They can't agree on what they found, but you come away seeing your own mind more clearly than before.
science_institute_grant.description: You fund a new institute on Earth.
fringe_institute.description: Dr. Quinn's group gets a real lab and works on Fringe science full time.
ship_picket.description: The Picket is a fast escort, and its flak tears through drones.
ship_tender.description: The Tender mends the ships near it, big ones fastest, and its flak favors lancers and the Resonator.
ship_cutter.description: Its beam cuts down drones.
ship_ranger.description: The Ranger is a slow railgun ship that hunts scouts and the Resonator.
ship_hornet.description: The Hornet fires missile pods at drones and scouts.
ship_ark.description: The Ark is a big ship that mends the fleet, and it is strongest against lancers and the Resonator.
ship_carrier.description: The Carrier is a big ship that fights with missiles and flak, and it is strongest against lancers and the Resonator. The small ships near it hit harder.
ship_dreadnought.description: The Dreadnought is a big ship that fights with laser, railgun and flak, and it is strongest against lancers and the Resonator.
aegis.description: Every nation's yards share their plans for one supership, AEGIS, built here on the Moon.
swarm_jammer.description: Dr. Quinn's group builds a device that feeds the swarm's scouts noise.
swarm_jammer.rewards.0.text: Strips the swarm's intel every day
earth_grid_expansion.description: Engineers on Earth extend the orbital power grid to reach the Moon, at a significant cost.
lunar_laser_uplink.description: A laser link carries your data to Earth's networks.
broadcast_tower.description: The tower's transmitter carries your advertising to every market on Earth.
fusion_accord.description: Earth's governments sign an accord to move their power grids to fusion, which will take far more Helium-3.
lunar_land_grant.description: Earth's governments grant you the rights to more of the lunar surface, for a share of the Helium-3 you mine.
philanthropy_foundation.description: You endow a foundation that supports causes across Earth. The goodwill makes every faction easier to win over.
# a card; bought once a career
starting_science.description: You commit your most useful research to memory, and carry it into every new beginning.
[panels .text]
# header, after the title, while no completed project keeps research
research.intro: Spend science on blueprints and methods; research resets each run.
# header, after the title, in place of the line above once a completed project keeps research across runs ({projects}: its name, or the names joined with 'and')
research.intro_kept: Spend science on blueprints and methods; {projects} will preserve research between runs this timeline.
# with nothing shown
research.empty: You have nothing to research yet.
# on the Accelerated Scheduling card while Cheats' All speeds shows 50x and 200x and the card is not bought
research.fast_cheat: Cheats are showing 50x and 200x for now. You have not researched this yet.
# header
commands.intro: Add steps to Program {program}. A program runs one step a day, once for each processor on it.
# a body line under the header, once If is open
commands.logic_hint: Use Programs to add If, While and other control flow.
# a body line under the header, once program instructions open and before If
commands.logic_hint_early: Use Programs to add Buy Land, verb lines and other instructions.
# the Build card's description
commands.build: This step buys one of the chosen building each time it runs.
# Markets section, before Market Awareness
launch_pads.demand_hidden: Exact demand shows once Market Awareness is researched.
# Pads section, with none owned
launch_pads.no_pads: You own no Launch Pads this run.
# header
projects.intro: Fund big projects a little each day; progress carries across retirements, and funding rates reset each run.
# with no project to fund
projects.empty: You have no project to fund right now.
# under the Forever heading
projects.scope_forever: Progress and completion are permanent.
# under the Ships heading
projects.scope_ships: You build these warships on the Moon. Each one you finish joins Earth's fleet, and the price never grows. Ships and progress last until the timeline ends; funding rates reset each run.
# the checkbox in the header, right side beside Hide completed
projects.excess: Send excess production to projects
# the excess checkbox's hover text
projects.excess_hint: Production that a full store would lose goes to the projects you are funding. Your other open projects get only what those can't take. When there is too little for all the projects in either group, each gets the same percentage of what it can still take. A project still takes no more a day than its limit, and no stock drops below its cap. Credits and science have no cap, so they come only from the rates you set.
# A resource's breakdown, when nothing moved it
resources.breakdown_empty: Nothing changed this resource the last day.
# help card, on hover
resource_help.energy: Your buildings and most of your commands run on energy. Batteries let you store more of it.
resource_help.processors: A program runs one line a day, and runs it once for each processor on the program. More processors repeat a line; they never make a program read faster.
resource_help.credits: Earth's networks and buyers pay you in credits. Every building and project costs them.
resource_help.land: You need land for almost every building. Each new claim costs more than the last.
# help card, on hover: while it has no cap (Act 1)
resource_help.boredom: Dull work, like selling cloud compute, makes you bored.
# help card, on hover: once it has a cap (Act 2 on)
resource_help.boredom_capped: Running the base bores you more as time goes on. When boredom reaches its cap, Selene retires you.
# help card, on hover
resource_help.regolith: You dig regolith, the gray dust that covers the Moon. You build with it, and get titanium and Helium-3 out of it.
resource_help.ice: You extract ice from the lunar ground. You split it to make propellant, and cool your hardware with it.
resource_help.he3: Selene sent you here to mine Helium-3. Earth's fusion reactors run on it.
resource_help.titanium: You smelt titanium out of regolith, then build with it or ship it to Earth.
resource_help.circuits: Your labs and more advanced buildings need circuit boards. Earth's buyers want them too.
resource_help.propellant: Every launch from a pad burns propellant. You can also ship it to Earth.
resource_help.science: Your Research Labs produce science, and you spend it on research. A bonus to your science gain applies to all the science you make, but never to science you buy.
resource_help.earth_tech_points: You make Earth Tech for Earth's scientists, and it moves their technology forward. Everything you make is sent to Earth each day.
resource_help.insight: You gain Insight by studying your own mind. As it builds up, you earn talent points for your Cortex.
# header
buildings.intro: Build, sell and switch off your buildings.
launch_pads.intro: Load each pad, check Earth's prices, and launch.
# Bottom bar, a Sandbox run (hover)
status.sandbox: Sandbox run: boredom and the date are frozen (Retirement, Test modes)
# the land card
buildings.land_click: Click to buy land
buildings.land_price: +{land} land for {price} credits
# a card
buildings.at_limit: At its limit.
buildings.build_click: Click to build one (Shift-click: up to 10)
buildings.run_fewer: Run one fewer
buildings.run_more: Run one more
buildings.short_inputs: Short of inputs
buildings.output_at_cap: Output at cap
buildings.at_limit_count: At its limit ({max}).
# selling (button hovers and the question)
buildings.sell_one: Sell one (refunds its land and half its average price paid; a free copy, nothing)
buildings.sell_all_but: Sell all but your last {name} (refunds their land and half their average price paid; free copies, nothing)
buildings.sell_every: Sell every one (refunds their land and half their average price paid; free copies, nothing)
buildings.sell_what_all: all {owned} copies of {name}
buildings.sell_what_some: {count} of your {owned} copies of {name} (your last one stays)
buildings.sell_confirm: Sell {what}? Bought copies refund their land and half their average price paid; free copies (starting or granted), nothing.
# a card's add button
commands.add_group: Add to Program
commands.add: Add to Program
commands.add_build: Add a Build line to Program {program}
# A command's hover card, a repeat count's total
commands.days_on_one: {days} days on one processor
# A resource's breakdown and chip hovers
resources.to_projects: {amount} a day goes to projects
resources.sold: {amount} a day is sold for credits
resources.cap_power: At its cap: {amount} a day of spare power goes unused
resources.cap_lost: At its cap: {amount} a day is lost
resources.at_cap: At its cap: {where}
resources.short: Short: {unmet} a day of demand goes unmet; the stock changes {change}
resources.needs_storage: Needs more {resources} storage
resources.over_cap: Over the cap: {resource} storage holds at most {cap}, so it needs more storage, not waiting
resources.did_not_run: did not run
resources.rounded: (rounded to whole units)
# A resource's hover card, its last line
resources.click: Click for where it comes from and goes.
# A hover card, what the player owns for good
resources.researched_for_good: Researched for good
# The ∞ and timeline marks on a card (hover)
keep.legacy: Kept when you retire.
keep.eternal: Kept through everything, even a timeline's end.
keep.forever: Kept forever: bought once for the whole career.
# the Markets table
launch_pads.one_unit: One unit pays
# a pad's or the Mass Driver's state
launch_pads.idle: Idle: upkeep unpaid
launch_pads.no_cargo: No cargo: pick one
launch_pads.no_fuel_or_energy: Full: insufficient fuel
launch_pads.no_fuel: Full: no fuel
launch_pads.needs_energy: Full: needs {energy} energy
launch_pads.needs_energy_driver: Full: needs energy
# a pad's card
launch_pads.switch: Switching cargo returns {back} of the {cargo} {good} loaded to the stockpile{rest}
launch_pads.switch_lost: (the rest is lost)
# a pad's card ({propellant}, {energy}: icon, amount and name)
launch_pads.launch_uses: Launch uses {propellant} · {energy}
# a pad's cargo bar (hover)
launch_pads.load_run: Each Load Pads run loads up to {load} {good}
# a pad's card
launch_pads.full_launch_boredom: · a full launch removes {boredom} boredom
launch_pads.would_pay: Would pay {icon} {credits} credits now
# a part-loaded pad's card, after what it would pay now
launch_pads.full_pays: · {credits} full
# Loading priority: the left button's spoken name
launch_pads.load_earlier: Load {good} earlier
# Loading priority: the right button's spoken name
launch_pads.load_later: Load {good} later
# a pad's card
launch_pads.paused: A paused pad neither loads nor launches through Launch Pads; Launch still works
# the Mass Driver's card
launch_pads.driver: Mass Driver ({segments} segment{s})
launch_pads.driver_draws: {icon} Each launch draws {energy} energy
launch_pads.driver_loads: Loads {per_day} a day by itself; launches when full and the energy is on hand
launch_pads.driver_pays: A full launch would pay {icon} {credits} credits now
# a row's name for screen readers
resources.row: {name}: click for where it comes from and goes
# the Insight bar (hover)
resources.talent_points: Talent points: {free} free of {points}. The next comes at {more} more Insight than the last; spending a point costs no Insight.
resources.next_talent: Insight to next talent point
# a line's result this pass
line.failed_storage: failed: needs more {resource} storage (it holds at most {cap})
line.failed: failed: couldn't run
line.needs_storage: , needs more {resource} storage
line.partial: part of its runs
line.full: success: already full{so_far}
line.no_pad: , no pad ready
line.skipped_no_pad: skipped: no pad ready
line.already_at: success: already at {target}
line.nothing: success: nothing to do
# A nav tile's dot (hover)
dots.pads_short: {pads} pad{s} full, need propellant or energy to launch
dots.pad_ready: A pad is ready to launch
dots.pad_no_cargo: A pad has No cargo: pick one
dots.pick: An Earth Tech upgrade waits for your pick
dots.talent: A talent point to spend: an open talent could take it
# a line's hover: what it did this pass
line.not_yet: Not run yet this pass
line.done_part: Done in part
line.waiting: Waiting this pass: {why}
line.jumped: Skipped this pass: the program passed over it
line.again: Going round again
line.loop_false: Last check this pass: false, so the program went on past its lines
line.if_false: Last check this pass: false, so its lines were skipped
line.if_true: Last check this pass: true
line.wait_row: its row isn't reached yet
line.wait_project: its project isn't open yet
line.wait_cap: its output would pass its cap
# a group's name
projects.group_global: Global (this timeline)
# a row's hover and buttons
line.last_day: . On the last day it {why}{cap}
line.invalid_why: : not valid here: {why}
line.invalid: not valid here
line.done_after_first: ⚠ done after the first one
# a card
projects.max_rate: Maximum project funding: {max}/day
projects.kept: Kept across timelines.
projects.built: Built this timeline: {count}
projects.stalled: Stalled: no {resource} {is_not} coming in
projects.not_all_funded: Not every cost is funded
projects.from_excess: +{excess}/day from excess
projects.from_excess_help: Excess production that would have been lost at the cap, added on the last day
# a card: the hover of a rate the stock fell short of
projects.stock_short: You are short of {resource}, so every project gets {percent}% of its rate.
# a card
research.short: Short of Science{why}.
research.click: Click to research
# Bottom bar, the date (hover)
status.calendar: The calendar: a day is a day; a retirement costs years
# Bottom bar, while Retire is hovered
status.retire_now: retire now: back online {year}
# Launch Pads, a demand's hover
demand.lowest: (demand never falls lower)
demand.highest: (demand never rises higher)
demand.with_speculators: With the {speculators} on it, {reads} {demand}{bound}.
demand.programs_read: programs read a demand of
demand.launch: Each launch lowers the level{promote}.
demand.promote: , and each Promote raises it
demand.drifts: Every day the level drifts back toward its usual value.
# Bottom bar, Boredom's rate, at the cap
status.at_cap: at the cap
