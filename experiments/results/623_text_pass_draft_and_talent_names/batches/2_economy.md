[commands .description]
# a command's card, in Commands and All instructions
load_pads: Load up to {load} cargo from your stockpiles, onto one pad until it is full and then the next.
  # card prints: each run: -2 Energy, does load pads
overclock_mining: Your extractors put out {bonus} more for {days}. Repeat uses multiply together, up to +30% (+50% with Overclock Boost).
  # card prints: each run: -3 Energy, -1 Science, does overclock
overclock_factories: Your processing buildings make {bonus} more and use {bonus} more materials for {days}. Repeat uses multiply together, up to +30% (+50% with Overclock Boost).
  # card prints: each run: -3 Energy, -1 Science, does overclock
buy_energy: Buy energy beamed down from Earth's orbital power grid. If your storage has room for only part of it, you buy and pay for that part.
  # card prints: each run: -30 Credits, +20 Energy
[research .description]
accelerated_scheduling: You can run the game at 50x speed.
  # card prints: Opens research: Priority Scheduling
priority_scheduling: You can run the game at 200x speed.
overclock_boost: Overclock commands can push output up to +50%.
  # card prints: Overclock commands: 50% Bonus at most
metaprogramming: Your programs can load other programs, move processors between them, and keep variables.
[projects .description]
# a card; bought again each timeline
foundation_grant: You endow a trust that helps new mining operations get started on the Moon. Each one it backs begins with its first panels, excavators, smelter, and launch pad already paid for.
  # card prints: Every run starts with 2 Excavators, 1 Launch Pad, 1 Smelter, and 2 Solar Panels.
lunar_cartography: Map the Moon for the best ground to build on and the richest soil to dig. The survey hoppers burn propellant on every crossing.
  # card prints: Land costs 20% less. | Excavators make 15% more Regolith.
power_exchange: You sign a treaty to sell your spare energy to Earth's grid.
  # card prints: Energy past its cap sells for 0.25 credits each, before projects get any.
deep_space_telescope: A consortium of observatories, governments, and companies builds a telescope on the Moon's far side.
  # card prints: You make 10% more Science. | Earth's alert level rises every day. | Earth's scientists make 4 more Earth Tech a day.
orbital_drydock: You build a drydock in orbit for Earth's shipwrights.
  # card prints: Shipyard output is 5% higher.
microwave_receiver: You build a receiver on the Moon, and the orbital power grid beams energy down to it.
  # card prints: Replaces Buy Energy: 40 credits for 40 energy.
[panels .text]
# a card: how much more Science it needs, when that is less than 0.1
research.short_under: under 0.1
# a body line under the header, once If is open
commands.logic_hint: Use Programs to add If, While, and other control flow.
# the Build card's picker, its name for a screen reader
commands.build_target: Build target
# a card, over its effects
commands.each_run: Each run
# the Mass Driver's state while no segment works (all switched off)
launch_pads.driver_idle: Idle: no segment is working
# the Mass Driver's state while the energy cap is under what a launch draws
launch_pads.needs_storage_driver: Full: needs storage for {energy} energy
# a pad's card ({propellant}, {energy}: icon, amount and name; {returns}: days)
launch_pads.launch_uses: Launch uses {propellant} · {energy} · back in {returns}
# a pad's card: how long it is away after a launch
launch_pads.days: {days} days
# a pad's cargo bar (hover)
launch_pads.load_run: One Load puts up to {load} cargo on your pads. It goes to the first good in the loading priority, on its fullest pad first, then the next.
# a pad's card
launch_pads.full_launch_boredom: · a full pad launch removes {boredom} boredom
# the Mass Driver's card on No cargo
launch_pads.driver_keeps: The Mass Driver keeps the {cargo} {good} aboard until you pick a good.
# a pad's and the Mass Driver's card, until the run's first full launch, once Big Launch is done
launch_pads.top_price: This run's first full launch sells at 125% demand.
# under the Markets table, until the run's first full launch, once Big Launch is done
launch_pads.top_price_table: This run's first full launch sells at 125% demand, whatever the demand here.
# the hover of what the first full launch pays, each line
launch_pads.credits: {credits} credits
# a pad's cargo picker
launch_pads.no_cargo_pick: No cargo
# a pad's state
launch_pads.returning: Returning ({days} day{s})
# a pad's button (hover)
launch_pads.resume: Resume loading
launch_pads.pause: Pause loading
# a column's head
launch_pads.base_price: Base price
# a section
launch_pads.priority: Loading priority
# the Mass Driver's state
launch_pads.launches_today: Launches today
# the excess checkbox's hover text
projects.excess_hint: Production that a full store would lose goes to the projects you are funding. Your other open projects get only what those can't take. When there is too little for all the projects in either group, each gets the same percentage of the most it can take in a day, up to what it still needs.
# the excess checkbox's hover text, once a project that sells a full store's surplus is completed ({project}: Power Export Treaty; {resource}: Energy)
projects.excess_sold: The {project} sells {resource} past its cap first, so no project gets any of it. A project still gets {resource} at the rate you set.
# a Forever project's ∞ mark (hover)
projects.kept: Once finished, it is kept across timelines.
# a Forever project's card until it is finished
projects.one_timeline: Finish it in one timeline: if the timeline ends first, everything paid in is lost.
# a card: the hover of a rate the stock fell short of
projects.stock_short: On the last day, you were short of {resource}, so this project got {percent}% of its rate.
# Projects and Research, the checkbox over the list
projects.hide_completed: Hide completed
# a card, over its effects
projects.when_completed: When completed:
# a repeatable project's card, over its effects once completed
projects.each_completion: Each completion:
# a card's time left
projects.not_funded: Not funded
projects.done_in: Done in {time}
# Energy's breakdown, above the programs and buildings that use it, which are listed in this order
resources.breakdown_pay_order: Programs are paid first, then buildings from the top of this list down.
# A resource's breakdown, under its sources, while a faction's rank moves what you make of it
resources.breakdown_rank: {rank}: output {change}, counted above
# A resource's breakdown, under its sources, after a day an Overclock command raised what your buildings make of it
resources.breakdown_overclock_made: {command}: output {change}, counted above
# A resource's breakdown, under its sources, after a day an Overclock command raised what your buildings use of it
resources.breakdown_overclock_used: {command}: material use {change}, counted above
# A resource's breakdown and chip hovers
resources.cap_power: At its cap: {amount} a day of spare energy goes unused
# Resource hover, a use
resources.to_projects_tag: (to projects)
# A stall or a failed line: what was short
resources.needed: needed {need} {resource}, had {had}
# A resource's breakdown, beside a line that ran short; {resource}: its icon
resources.short_note: needs {resource}{need}, had {had}
# A stall or a failed line: what was short
resources.ran_at: ran at {share}
# Resource hover, a column's head
resources.last_day: Last day
# Left column, processors
resources.running: {count} running
resources.free: {count} free
# header
buildings.intro: Build, sell, and switch off your buildings.
# the land line
buildings.land_counts: {free} free · {owned} owned
# a button
buildings.buy_land: Buy Land
# a card's Build button (hover)
buildings.not_affordable: Not affordable.
buildings.short_of: Short of {resources}.
# a card's count (hover)
buildings.running_owned: running / owned
# a card short of an input
buildings.running_at: running at {share}
buildings.not_running: not running
buildings.working: · {working} of {active} working
# a card's button
buildings.sell_all: Sell All
# the sell question's one building
buildings.sell_what_one: your one {name}
# Bottom bar, before the timeline's number
status.timeline: Timeline
# Bottom bar, at the boredom cap
status.retires_tomorrow: retires tomorrow
# a line's hover: what it did this pass
line.this_pass: {said} this pass
# a line's hover: what it did on an earlier pass
line.earlier_pass: {said} on an earlier pass
# a line's hover: what it did this pass, and why
line.because: {said}: {why}
# a line's hover: what it did this pass
line.said_done: Done
line.said_partial: Done in part
line.said_skipped: Skipped
line.said_failed: Failed
line.said_waiting: Waiting
line.said_again: Going round again
line.said_left: Left
line.said_started: Started
# the note beside an if or while and its hover: what it read the last time it was checked, in the words of the line (free land, energy per day)
line.read_one: {reading} was {value}
# the note beside an if or while and its hover: the same, for a reading named by a plural (credits, free processors)
line.read_many: {reading} were {value}
# the note beside an if or while and its hover: a reading that had nothing to read
line.read_none: {reading} had no value
# the hover of an if or while with two conditions: what each read
line.read_both: {first} and {second}
# the hover of an if or while
line.read_at_check: At its last check, {read}
# a line's hover: a line that doesn't read
line.said_invalid: Not valid here
# a line's hover: a line not unlocked yet this run
line.valid: Valid, but {why}
# a line's hover: after a reload, what the last day's run was short of
line.last_day: On the last day: {why}
# Programs in Text, the note beside a line
line.note_failed: failed: {why}
line.note_partial: partial: {why}
line.note_skipped: skipped: {why}
# a row's slot: its reason, short
line.slot_needs: needs {resource}{need}
line.slot_cap: cap {cap}
line.slot_locked: locked
# why a line didn't do what it asks for: the line's hover, its note in Text, its row and its tab's light (what it did, then why no more)
line.and: {did}, {why}
# why a line didn't do what it asks for: the line's hover, its note in Text, its row and its tab's light (its pass still going)
line.so_far: {did} so far
# why a line didn't do what it asks for: the line's hover, its note in Text, its row and its tab's light
line.built: built {ran} of {count}
line.bought: bought {ran} of {count}
line.sold: sold {ran} of {count}
line.ran: ran {ran} of {count}
line.locked: locked ({why})
# why a line didn't do what it asks for: the line's hover, its note in Text, its row and its tab's light: the action's own refusal, in its words
line.refused: {why}
# why a line didn't do what it asks for: the line's hover, its note in Text, its row and its tab's light
line.over_storage: needs more storage for {need} {resource} (it holds at most {cap})
# why a line didn't do what it asks for: the line's hover, its note in Text, its row and its tab's light, a run skipped at a cap
line.no_room: would add {made} {resource}, but storage has room for {room}
# why a line didn't do what it asks for: the line's hover, its note in Text, its row and its tab's light
line.at_cap: at cap
line.full: already full
line.no_pad: no pad ready
# why a line didn't do what it asks for: the line's hover, its note in Text, its row and its tab's light: load pads above N with every good at or under N
line.at_reserve: nothing over the reserve to load
# why a line didn't do what it asks for: the line's hover, its note in Text and its row, a line passed over
line.jump_false: the {word} on line {n} was false
# why a line didn't do what it asks for: the line's hover, its note in Text and its row, a line passed over: the else or else if it is under
line.jump_taken: a branch above the {word} on line {n} ran
# why a line didn't do what it asks for: the line's hover, its note in Text and its row, a line passed over
line.jump_loop: the {word} on line {n} passed over it
line.jump_locked: the {word} on line {n} is {why}
# why a line didn't do what it asks for: the line's hover, its note in Text, its row and its tab's light, set pads
line.pads_none: you have no pads, and this line asks for {n}
line.pads_one: you have 1 pad, and this line asks for {n}
line.pads_short: you have {have} pads, and this line asks for {n}
line.pads_not_allowed: the active quest doesn't allow {resource} on a pad
# why a line didn't do what it asks for: the line's hover, its note in Text, its row and its tab's light, assign processors
line.processors_short: no other processor is free, so {program} keeps {have}
# why a line didn't do what it asks for: the line's hover, its note in Text, its row and its tab's light, assign processors with several tabs
line.processors_shared: the free processors and those on its tabs are fewer than its numbers, so the first tabs it names come first
# why a line didn't do what it asks for: the line's hover, its note in Text, its row and its tab's light, the funding of a fund line
line.funding: funding
line.funding_of: {resource} funding
# why a line didn't do what it asks for: the line's hover, its note in Text, its row and its tab's light, fund
line.fund_stopped: it stopped the {funding} for {project}
line.fund_complete: the {nth} {project} is complete, so it stopped the {funding}
line.fund_ended: {funding} stopped after the {nth} {project}, so this line sets nothing
line.fund_ended_zero: {funding} for {project} was stopped by an up to 0 line, so this line sets nothing
# why a line didn't do what it asks for: the line's hover, its note in Text, its row and its tab's light, load
line.load_held: {program} has unsaved edits
line.load_no_program: no saved program named "{name}"
line.load_no_talents: no saved talent setup named "{name}"
line.load_unread: its lines don't read ({why})
line.load_no_tab: it names no program tab
# why a line didn't do what it asks for: the line's hover, its note in Text, its row and its tab's light
line.no_value: {reading} has no value yet
# why a line didn't do what it asks for: the line's hover, its note in Text, its row and its tab's light, a variable divided by one that holds 0
line.divide_zero: {name} is 0, and nothing can be divided by 0
# why a line didn't do what it asks for: the line's hover, its note in Text, its row and its tab's light, a list lookup
line.no_list: this program has no list {list}
line.list_ends: {list} has {n}, and none is number {at}
line.list_ends_key: {list} has {n}, and {key} is {at}
line.list_ends_round: {list} has {n}, and {key} rounds down to {at}
# that warning in full, on the row's hover and in Text's note
line.fund_once: This project can be built more than once. Without 'up to N', this line is done after the first one.
# a row: a condition comparing a text variable with a text it could never hold
line.never_true: ⚠ never true
# a row: a load line that names nothing saved
line.not_saved: ⚠ not saved
# that warning in full, on the row's hover and in Text's note
line.no_saved_program: No saved program is named "{name}".
# that warning in full, on the row's hover and in Text's note, load talents
line.no_saved_talents: No saved talent setup is named "{name}".
# that warning in full, on the row's hover and in Text's note, a load by a text variable
line.no_text_program: None of the texts {name} could hold names a saved program.
# that warning in full, on the row's hover and in Text's note, a load talents by a text variable
line.no_text_talents: None of the texts {name} could hold names a saved talent setup.
# that warning in full, on the row's hover and in Text's note
line.nothing_sets: Nothing sets {name} to "{text}".
# the hover of a load line that paused the game
line.load_failed: Load failed: {reason}
line.load_skipped: Load skipped: {reason}
# Launch Pads, a price (hover)
demand.level: Demand level {level}%
demand.swing: × {factor} (market swing)
demand.is: demand is
# An ideology's chip beside a number (hover)
cards.scaled_by: Scaled by {axis}{share}
