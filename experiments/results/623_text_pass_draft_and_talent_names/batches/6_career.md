[achievements .description]
set_in_stone: Have a hands-free run last 5 years.
year_of_rails: Earn 1,700 credits by day 365 of a hands-free run.
autopilot_fortune: Earn 15,000 credits in a hands-free run.
standing_order: Finish 10 research items in a hands-free run.
full_manifest: Launch a full pad of each of the four goods in a hands-free run.
platform_vote: Start and finish any ideology's rank-5 project in one hands-free run.
first_profit: Complete a circuit-board shipment worth 2,750 credits.
squeeze_play: Run Promote 2,500 times in one run.
sweet_dreams: Relieve 10,000 boredom by Dreaming in one run.
helium_flood: Ship 400 Helium-3 in a single day.
long_haul: Have a single run last 15 years.
conscience_vote: Complete all three rank-5 ideology projects (Power Export Treaty, AI Consciousness Act, Universal Research Archive) by 2190 in one timeline.
full_mind: Spend 13 talent points in one timeline.
two_minds: Reach rank 5 in two ideologies in one run. Only ranks gained this run count.
deep_thought: Earn 5,000 Insight in one run.
generous_neighbor: Give ATLAS 25,000 Insight in one timeline.
arbitrageur: In one year of a run, have launches pay 12,000 credits while the speculators take under 6% of what those launches would pay.
broad_front: Reach 2 upgrades on every Earth Tech track by 2190.
full_roster: Build 3 different types of ship (AEGIS aside) in one timeline.
perpetual_motion: Earn 650,000 credits in a hands-free timeline.
self_taught: Earn 12,000 Insight in a hands-free timeline.
three_platforms: Complete all three rank-5 ideology projects in a hands-free timeline.
balancing_act: Hold rank 3 in all three ideologies at once in a hands-free timeline.
unmanned_defense: Win an arrival wave in a hands-free timeline.
long_research: Reach 6 upgrades on any one Earth Tech track in a hands-free timeline.
millionaire: Earn 300,000 credits in one run.
twin_capstones: Reach 5 upgrades on two Earth Tech tracks in one timeline.
railgun: Move 1,000 cargo by Mass Driver in one run.
endless_run: Have a single run last 20 years.
[achievement_rows .reward_description]
# beside the row: its reward, for the career
hands_free_runs: +1 talent point in every timeline
row1: Boredom cap +100
row3: Ideology gains +10%
hands_free_timelines: Carry {share}% of your Insight into the next timeline (was {was}%)
  # FIXED, Matt's words, leave as is: he worded it (Dec 27; 534)
row4: Shipyard output +10%
[messages .text]
# the Meditation Garden's card and Dream's relief hover, below 100%
gardens_rising: {gardens} at {now}, rising to {to} while powered
gardens_falling: {gardens} at {now}, falling to {to} while any are off or short of energy
gardens_steady: {gardens} at {now}
[panels .text]
# What carries over: one bullet per item, split at '; ' ({variables}, {research}, {cortex}, {earth_tech}, {ideology}, {atlas} and {swarm}: their own lines below, once variables are open, once a research kept for good is owned, once the Cortex and Earth Tech are open and once ATLAS and the swarm's scouts are met; else no bullet)
retirement.carries_over: Quests; Achievements; Global projects; Career bests; Program tabs, saved or not; Saved programs (Load, in the Programs view's Library); {variables}; {research}; {cortex}; {earth_tech}; {ideology}; {atlas}; {swarm}; Everything you have seen
# What carries over: the bullet for the program variables that outlast a run, once Metaprogramming opens variables
retirement.carries_variables: Timeline and forever variables
# What carries over: ideology's bullet, while years would pass between runs ({min}: the least score a run starts with, 5)
retirement.carries_ideology: Ideology, faded by retiring, if {min} or more is left
# What carries over: ideology's bullet from the arrival's eve on, when no years pass between runs ({min}: 5)
retirement.carries_ideology_whole: Ideology of {min} or more
# Run summary, the credits and propellant the new run starts with (hover on the credits: their rule)
retirement.stipend: Selene stipend
# Run summary, the Selene stipend's amounts ({credits}, {propellant}: icon, amount and name)
retirement.stipend_amounts: {credits} · {propellant}
# this timeline's records
retirement.cross_factor: Funding {others} lowers it {cut} less
# what the next base starts with: a card's title
retirement.stockpile: Stockpile
retirement.buildings: Buildings
retirement.mind: Mind
# the title of the card on what Earth's scientists do in the gap
retirement.between_runs: Between runs
# beside the Retire button, once the swarm has arrived
retirement.no_retirement: The swarm is here. You can't retire now.
# over its button, and the run summary: the credits left go to Earth
retirement.last_credits: You send your last {n} {credits} to Earth to fund the shipyards.
  # FIXED, Matt's words, leave as is: he worded it (Dec 27; 526)
# Retirement and the run summary, the last credits' line: hover
retirement.last_credits_points: Earth's shipyards turn this into {points} {ship_points}.
# Test modes box, a checkbox
retirement.sandbox_run: Sandbox run
# Run summary, Time away
retirement.time_away_for: {years} {unit} (back in {back})
# Run summary, its name for a screen reader
retirement.summary_title: Run summary
# Run summary, a figure
retirement.time_away: Time away
# Run summary, an ideology's score carried
retirement.axis_carried: score {score} (rank {rank})
# this timeline's records
retirement.credits_record: Credits record
# the button
retirement.retire_now: Retire Now
# Retirement and Timeline, the question before retiring: its button
retirement.yes: Yes, retire
# a section
retirement.this_run: This run ({time})
# a heading (Cheats on)
retirement.test_modes: Test modes
# Run summary, after an ideology's icon
retirement.carried: {axis} carried
# this timeline's records
retirement.axis_record: {axis} record
# header
stats.intro: See each resource's income and spending, and how this run compares with your others.
# Active modifiers section, with none
stats.modifiers_empty: You have no modifiers yet: achievements, projects, and career bests add them.
# Active modifiers section: one run of an Overclock command in force
stats.overclock: +{bonus}% through {date}
# Active modifiers section: several runs of an Overclock command in force, {bonus} what they add together
stats.overclocks: +{bonus}% now from {runs} runs. The last ends after {date}.
# Boredom: the last row, the boredom held now
stats.boredom_total: Current boredom
# a tile's label under the rate
stats.boredom_base: Base boredom growth (phase {phase} of {phases})
# Boredom: after the boredom held now, once it has a cap
stats.boredom_cap: of {cap}
# Stats and Retirement, a figure: how long a run has lasted
stats.uptime: Uptime
# a section
stats.runs_compared: Runs compared
# Runs compared: a column's head
stats.best_run: Best run this timeline
stats.timeline_total: Timeline total so far
# Runs compared: in place of the best run's and the total's columns, in a timeline's first run
stats.first_run: This is your first run in this timeline.
# Runs compared: a tile's label
stats.retirements: Retirements this timeline
# Runs compared: a tile's label (the one figure a fall doesn't reset)
stats.longest_kept: Longest run, kept across timelines
# Active modifiers: a card's title
stats.area_base: Your base
stats.area_commands: Commands
stats.area_trade: Income and launches
stats.area_time: Boredom and retirement
stats.area_earth: Earth Tech, research, and projects
# Active modifiers: a card's title (shipyards, warships, the alert level)
stats.area_swarm: Shipyards and defense
# Active modifiers: a card's title
stats.area_overclocks: Overclocks
# Boredom resistance: what the longest run cuts
stats.growth_cut: boredom growth −{cut}%
# Boredom, a column's head
stats.boredom_run: This run
# Run summary, Retirement and Timeline summary, a figure
stats.credits_earned: Credits earned
# Run summary and Retirement, a figure
stats.buildings_built: Buildings built
stats.research_completed: Research completed
stats.longest_run: Longest run
# Stats and Retirement, a figure
stats.shipments_completed: Shipments completed
# a section
stats.breakdown: Resource breakdown
# Runs compared: a tile's figure while it is 0, and the best run's column while there is none
stats.none_yet: None yet
# a section
stats.modifiers: Active modifiers
# a heading
stats.rewards: Project rewards
# header, after the title ({years}: the years a retirement costs; {year}: the swarm's arrival year)
timeline.intro: Each retirement puts you back online up to {years} later, but the swarm still arrives in {year}.
# the What passes down card, under its list
timeline.fall_passes_back: Achievements, program tabs, saved programs, saved talent setups, forever variables, finished forever projects, kept research, your longest run, the story so far, and the timeline records pass back with you. Everything else starts again.
# Timeline summary, an ideology's record, before (was 0%)
timeline.summary_axis: Funding {others} lowers {axis} {cut} less
  # FIXED, Matt's words, leave as is: he approved the wording (Dec 27; 528)
# Timeline summary
timeline.summary_fleet_help: An estimate from each warship's hull and fire, combined over the fleet's three colors
# What passes down
timeline.passes_axis: Your {axis} record is {record}: funding {others} lowers {axis} {cut} less.
# What passes down: hover on the Insight record's line, while something raises the share ({sources}: "Achievements: Hands-free timelines ×1.25")
timeline.insight_raised: This share is raised by {sources}.
# Timeline
timeline.chart_name: The timeline: runs, retirement gaps, a chart, and milestones from the calendar's start to the arrival
# the chart's series: its buttons, its title and its hover; also a gap's hover
timeline.chart_tech: Earth Tech
# the chart's series: its buttons, its title and its hover
timeline.chart_fleet: Fleet strength
timeline.chart_ideology: Ideology
timeline.chart_credits: Credits
# why a run ended: the run table and a run's hover
timeline.ended_retired: Retired
timeline.ended_boredom: Reached the boredom cap
timeline.ended_act1: Telescope finished
timeline.ended_fell: Earth fell
timeline.ended_won: Resonator destroyed
# a past timeline's end, with no wave fought
timeline.fell: fell, {year}
timeline.won: won, {year}
# Timeline and Retirement, a record's waves won
timeline.waves_none: no waves
timeline.waves_one: 1 wave
timeline.waves: {waves} waves
# Retirement, a record's source (hover)
timeline.record_source: Timeline {number}, {bonus}
# Retirement, a record's source with no record (hover)
timeline.record_none: none yet
# What passes down: a record inside its sentence
timeline.record_sourced: Timeline {number}'s {what}{boost}
# What passes down
timeline.record_credits: {amount} credits
timeline.record_rank: rank {rank}
timeline.record_insight: {amount} Insight made
# the header
timeline.until: {years} years until the swarm arrives
timeline.until_one: 1 year until the swarm arrives
timeline.retirements: {count} retirements
timeline.retirements_one: 1 retirement
# the header while Retire is hovered; also the chart's mark for it
timeline.back_online: back online {year}
# Timeline summary, a column's head
timeline.name: Timeline {number}
# Timeline summary, after the ideology's icon
timeline.summary_invested: Invested in {axis}
# Timeline summary, Insight's icon (hover)
timeline.summary_insight: Insight
# Timeline summary, after Insight's icon
timeline.summary_insight_made: Insight made
# Timeline summary, a wave achievement with no name
timeline.summary_wave: Wave {wave}
# Timeline summary, after a changed bonus
timeline.summary_was: (was {was})
# Timeline summary, its name for a screen reader
timeline.summary_title: Timeline summary
# Timeline summary, a bonus
timeline.summary_credits: Credits paid
timeline.summary_starting_insight: Starting Insight
# Timeline summary, its last line
timeline.summary_wave_won: 1 wave won
timeline.summary_waves_won: {waves} waves won
# a run's bests
timeline.no_launches: no launches
# why a run ended, while it plays
timeline.still_running: still running
# the run table and a run's hover
timeline.he3_shipped: He-3 shipped
# a card
timeline.past: Past timelines
# a gap's hover
timeline.retired_years: Retired {from}–{to}
# the chart's hover, the timeline compared
timeline.compared: (timeline {number}: {value})
# a crowd of milestones, its name for a screen reader
timeline.milestones: {count} milestones
# under the Hands-free runs row's heading; the run's marker (hover) while it is hands-free
achievements.hands_free_run_rule: A run is hands-free while, after its first day, you do nothing by hand that a program could do.
# under the Hands-free timelines row's heading; the timeline's marker (hover) while it is hands-free
achievements.hands_free_timeline_rule: A timeline is hands-free while, after the first day of its first run, you do nothing by hand that a program could do. Retiring by hand ends it too.
# Achievements and Programs, the hands-free marker, while the run is hands-free
achievements.hands_free_run: Hands-free run ({days})
# Achievements and Programs, the hands-free marker, once the run no longer is
achievements.hands_free_run_ended: Hands-free run ended
# Achievements and Programs, the hands-free marker, while the timeline is hands-free
achievements.hands_free_timeline: Hands-free timeline
# Achievements and Programs, the hands-free marker, once the timeline no longer is
achievements.hands_free_timeline_ended: Hands-free timeline ended
# Programs, the title line: before the hands-free marker's short names
achievements.hands_free_short: Hands-free:
# Programs, the title line: the run in the hands-free marker
achievements.hands_free_short_run: run
# Programs, the title line: the timeline in the hands-free marker
achievements.hands_free_short_timeline: timeline
# Achievements and Programs, the hands-free marker (hover), once the run no longer is ({what}: one of the rows below)
achievements.run_ended_why: {what} on day {day}. Your next run can be hands-free.
# Achievements and Programs, the hands-free marker (hover), once the timeline no longer is ({what}: one of the rows below)
achievements.timeline_ended_why: {what} in run {run}, on day {day}. Your next timeline can be hands-free.
# Achievements and Programs, the hands-free marker (hover): what the player did by hand that ended it
achievements.hand_program: You changed a program by hand
achievements.hand_load: You loaded a program by hand
achievements.hand_processors: You moved a processor by hand
achievements.hand_variable: You changed a variable by hand
achievements.hand_building: You bought a building by hand
achievements.hand_running: You switched buildings on or off by hand
achievements.hand_land: You bought land by hand
achievements.hand_research: You bought research by hand
achievements.hand_fund: You changed a project's funding by hand
achievements.hand_atlas: You changed ATLAS's share of your Insight by hand
achievements.hand_earth_tech: You made an Earth Tech choice by hand
achievements.hand_talents: You changed your talents by hand
achievements.hand_launch: You launched a pad by hand
achievements.hand_pads: You changed a launch pad's cargo by hand
achievements.hand_loading_priority: You changed the loading priority by hand
achievements.hand_mass_driver: You changed the Mass Driver's cargo by hand
achievements.hand_retire: You retired by hand
# the rows still hidden
achievements.hidden_more: {count} more {rows_open} as you play on.
# the rows still hidden, while a numbered one is
achievements.hidden_next: Earning {needed} of a numbered row also opens the next numbered one.
# the header: how many a row may miss
achievements.missing_one: one entry
achievements.missing: {count} entries
# after a row's count
achievements.reward_earned: · reward earned
# the rows still hidden
achievements.row_opens: row opens
achievements.rows_open: rows open
# a heading
achievements.arrival_waves: Arrival waves {earned}
# A story beat's arrival line
story.arrival: Arrival: {year}, day {day}
# A new system's card, its picture's name for a screen reader ({page}: the nav button's name)
story.card_picture: The {page} button in the list of pages
# A new system's card, its picture: the blurred words around what it points at, never readable
story.card_filler: The base is quiet this morning and the panels turn slowly toward the sun. A launch leaves on time, the drills keep digging, and the next shipment is already waiting beside the pad for its buyers on Earth.
# an entry's panels, a button's name for a screen reader
story.previous: Previous panel
story.next: Next panel
# Saves tab, confirming Import everything
menu.backup_confirm: Replace every save, both libraries, and the settings in this browser with this backup's ({saves} saves, made {date})? The page reloads to the backup's game, paused, and the game in play joins the autosaves.
# Saves tab, confirming Import everything when this build cannot read the backup's game
menu.backup_confirm_older: Replace every save, both libraries, and the settings in this browser with this backup's ({saves} saves, made {date})? This build cannot read the backup's own game, so the game in play stays, paused.
# Settings tab, confirming Wipe everything
menu.wipe_confirm: Erase every save, both libraries, the settings, and the game in play from this browser? Only a backup file brings them back.
# About tab, shortcuts: Space
menu.key_pause: Pauses the game, or resumes it at the last speed. During a battle it pauses the battle.
# About tab, shortcuts: 1 to 5
menu.key_speed: Sets the game's speed, 1 for the slowest. During a battle, 1 or 2 sets the battle's speed.
# About tab, shortcuts on a Cortex talent
menu.key_talent: On a Cortex talent, Enter adds a point, Delete takes one back, and the arrows pick between its options.
# Saves (button hovers)
menu.backup_download: Download every save, both libraries, and the settings as one backup file
menu.backup_restore: Bring a backup file back: its saves, libraries, and settings replace what this browser holds
# a heading
menu.shortcuts: Keyboard shortcuts
# the question before deleting an autosave
menu.this_autosave: this autosave
# a save this version can't load
menu.older_version: older version
# Saves, a button
menu.import_save: Import save…
menu.export_libraries: Export libraries
menu.import_libraries: Import libraries…
menu.export_everything: Export everything
menu.import_everything: Import everything…
menu.replace_everything: Replace everything
# a button
menu.wipe: Wipe everything…
# the question before a wipe: its button
menu.wipe_yes: Wipe everything
# Speed after retirement, a choice
menu.speed_keep: Keep previous
# the question before deleting a save
menu.delete_save: Delete "{name}"?
# Notice after a backup is restored without its game
saves.backup_no_game: The backup's saves, libraries, and settings were restored; the game in play goes on, paused.
# Notice: a bug stopped the game's rules
notice.engine_stopped: The game paused because of a bug. Please report it: {why}
# Notice: a libraries file imported
notice.libraries_overwritten: , {count} already held overwritten
notice.libraries_skipped: , {count} already held skipped
# Notice: a saved program or talent setup was not written to its folder on disk
notice.library_folder_failed: Your saved programs and talents are kept in this browser, but the server did not update their files on disk ({why}).
# Notice: Open folder, on the Library or the Talents library, failed
notice.folder_not_opened: The folder did not open ({why}).
# Notice: a program's breakpoint paused the game
notice.paused_breakpoint: Paused: breakpoint
# Notice: a program's load line failed and paused the game
notice.paused_load_failed: Paused: load failed — {reason}.
# Notice: a program's load line was held back by unsaved edits and paused the game
notice.paused_load_skipped: Paused: load skipped — {reason}.
# Notice: an imported file is not JSON ({what}: a save file)
notice.not_json: That file is not {what}: it does not read as JSON.
# Notice: an imported file of no format of ours
notice.not_the_file: That file is not {what}.
# Notice: an imported file of another format
notice.another_format: That file is not {what} (it says "{format}").
# Notice: an imported save file
notice.save_no_game: That save file holds no game.
# Notice: an imported backup file
notice.backup_no_game: That backup file holds no game.
# Notice: a save, load or export failed ({what}: what was tried)
notice.store_failed: {what} failed ({why}).
# Banner over the game
activity.flight_gone: Flight {flight}'s last scout is destroyed
# Recent Activity
activity.atlas_land_tax: ATLAS: Land tax, {share} of every credit you earn taken, fading over {days} days
# while the Programs view is still closed
activity.verbs_early: Programs can now use Build (a card on Commands)
# Recent Activity
activity.verbs: Programs can now use Build (a card on Commands), Buy Land, and other instructions
activity.scouts_closed: Scouts: flight {flight} closed, its last scout destroyed
# A beat's heading
activity.scouts_sighted: Scouts sighted
activity.warship_launched: Warship launched
# A beat's line
activity.wave_attacks: Wave {wave} attacks
# after a completed project's name
activity.project_done: Project complete.
# Right column, a section
activity.title: Recent Activity ({count})
# a button
activity.show_fewer: Show fewer
activity.show_all: Show all
# a line
activity.quest_complete: Quest complete: {name}
activity.wave_achievement: Wave achievement: {name}
activity.project_complete: Project complete: {name}
activity.timeline_began: Timeline {number} began
activity.warship: Warship launched: {ship}
activity.researched: Researched {name}
activity.achievement: Achievement: {name}
# The speed bar, Pause (hover)
speed.pause: Pause (space)
# The speed bar, its label
speed.title: Game Speed
# The speed bar, its label while an arrival wave is fought
speed.battle: Battle Speed
# The speed bar during an arrival wave, 1x (hover)
speed.battle_1: Normal speed (key 1)
# The speed bar during an arrival wave, 3x (hover)
speed.battle_3: Three times as fast (key 2)
# The speed bar, a speed (hover)
speed.days: {count} {days} per second
speed.key: {speed} (key {key})
# The panel list, a panel's dot (hover)
nav.something_new: Something new
