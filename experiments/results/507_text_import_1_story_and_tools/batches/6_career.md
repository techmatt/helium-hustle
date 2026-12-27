[achievements .description]
r1_fixed: Fixed programs: have a run last 4 years.
first_profit: Complete a circuit-board shipment worth 4,000 credits.
powerhouse: Have your programs spend 25 energy in one day (building purchases don't count).
boomtown: Own 15 buildings by day 100 of a run.
squeeze_play: Run Promote 650 times in one run.
quick_study: Complete 5 research by day 200 of a run.
r2_fixed: Fixed programs: earn 25,000 credits in a run.
helium_flood: Ship 300 Helium-3 in a single day.
long_haul: Have a single run last 8 years.
freight_line: Complete 200 shipments in one run.
conscience_vote: Complete all three rank-5 ideology projects (Power Export Treaty, AI Consciousness Act, Universal Research Archive) in one timeline.
full_mind: Spend 11 talent points in one timeline.
r3_fixed: Fixed programs: earn 12,000 Earth Tech in a run.
deep_thought: Earn 1,850 Insight in one run.
railgun: Move 3,500 cargo by Mass Driver in one run.
arbitrageur: In one year of a run, have launches pay 20,000 credits while the speculators take under 6% of what those launches would pay.
broad_front: Reach 4 upgrades on every Earth Tech track by 2150.
iron_wall: Win the second arrival wave without losing a ship.
r4_fixed: Fixed programs: earn 3,000 credits by day 365 of a run.
two_minds: Reach rank 5 on two ideology axes in one run.
sweet_dreams: Relieve 2,400 boredom by Dreaming in one run.
millionaire: Earn 120,000 credits in one run.
overwhelming_force: Win an arrival wave with 2.35 times the swarm's strength.
full_roster: Build ships of 3 different classes (AEGIS aside) in one timeline.
r5_fixed: Fixed programs: earn 7,000 science in a run.
billionaire: Earn 650,000 credits in a timeline.
twin_capstones: Reach the last upgrade of any two Earth Tech tracks in one timeline.
generous_neighbor: Give ATLAS 1,000 Insight in one timeline.
endless_run: Have a single run last 13 years.
lean_fleet: Win wave 3 with a fleet that cost at most 320,000 ship points as it met wave 1.
[wave_achievements .description]
wave_1: Beat the arrival's first wave, in any timeline.
wave_2: Beat the arrival's second wave, in any timeline.
wave_3: Beat the arrival's third wave and destroy the Resonator, in any timeline.
[achievement_rows .reward_description]
# beside the row: its reward, for the career
row1: Ideology gains +10%
row2: Retirement gaps −10%
row3: +1 talent point in every timeline
row4: Boredom cap +200
row5: Shipyard output +10%
[messages .text]
# run summary: why the run ended
forced_retirement: The boredom finally overwhelms you, and you shut down. Selene hands your base to another AI and moves you to a new facility to start over.
retired: You retire. Years later, Selene boots you again on a new base.
act1_end: With the telescope finished, Selene retired you and shelved the base. Years later the company booted you again on a new base.
# Buildings, the Sell button's hover
last_unsellable: Your last {building} can't be sold.
[panels .text]
# header
retirement.intro: Retire to start a new run, which resets most of your research and buildings.
stats.intro: See each resource's income and spending, and how this run compares with your career.
# Test modes box (Cheats on), under the Sandbox run toggle
retirement.sandbox: Boredom and the date stand still and the run can't retire; nothing counts toward bests or timeline records (achievements still count). Switch it off to play on from here.
# What carries over: one bullet per item, split at '; ' ({variables}, {research}, {cortex}, {earth_tech}, {ideology}, {atlas} and {swarm}: their own lines below, once the player has a program variable, once a research kept for good is owned, once the Cortex and Earth Tech are open and once ATLAS and the swarm's scouts are met; else no bullet)
retirement.carries_over: Quests; Achievements; Global projects; Career bests; Saved programs (Load, in the Programs view's Library); {variables}; {research}; {cortex}; {earth_tech}; {ideology}; {atlas}; {swarm}; Everything you have seen
# What carries over: the program variables' bullet, once the player has one
retirement.carries_variables: Program variables, back at their start values
# What carries over: the bullet for the research kept for the whole career (Programming, Conditional Logic, Metaprogramming, Accelerated Scheduling, and what 2.e Known on Earth and 2.f Early Warning keep), once one is owned
retirement.carries_research: Research kept for good
# What carries over: the Cortex's bullet, once the Cortex is open
retirement.carries_cortex: Cortex points and talents
# What carries over: Earth Tech's bullet, once Earth Tech is open
retirement.carries_earth_tech: Earth Tech progress
# What carries over: ideology's bullet, before the arrival
retirement.carries_ideology: Ideology, faded by the years away
# What carries over: ideology's bullet from the arrival on, when no years pass between runs
retirement.carries_ideology_whole: Ideology
# What carries over: ATLAS's bullet, once he is met
retirement.carries_atlas: ATLAS, with his countdown and effects
# What carries over: the swarm's bullet, once its first scout has come
retirement.carries_swarm: The alert level and the swarm's intel
# under What carries over, with an Earth Tech track ticked and some Focus held ({tracks}: every ticked open track)
retirement.gap_focused: While you are gone, some of Earth's scientists keep working on the tracks you chose: {tracks}.
# under What carries over, with no Earth Tech track ticked or no Focus held ({tracks}: the open tracks with passive growth)
retirement.gap_even: While you are gone, Earth's scientists divide their work evenly between {tracks}.
# header, after the title ({years}: the years a retirement costs; {year}: the swarm's arrival year)
timeline.intro: Each retirement puts you back online {years} later, but the swarm still arrives in {year}.
# The timeline's end summary, when no record improved
timeline.summary_same: No record improved this timeline: what passes down is as it was.
# the What passes down card, under its list
timeline.fall_passes_back: Achievements, saved programs and loadouts, program variables, saved talent setups, forever projects, the story so far and the timeline records pass back with you. So does kept research. Everything else, the calendar, the rest of research and Earth Tech, ideology, adversaries and global projects included, starts again.
# Boredom section, under its heading once past the last phase
stats.boredom_escalation: Past the last phase, boredom growth escalates each year: it is now {growth}.
# Boredom section, before any boredom
stats.boredom_empty: You have no boredom yet this run.
# Active modifiers section, with none
stats.modifiers_empty: You have no modifiers yet: achievements, projects and career bests add them.
# Active modifiers section, Project rewards, with none
stats.rewards_empty: None yet
# Events log (right column), with none this run
events.empty: No events have happened this run yet.
# header
achievements.intro: Take on challenges for permanent rewards.
# the rule paragraph under the header ({missing}: "one entry" or "N entries")
achievements.rule: A row pays its reward with at most {missing} missing; one achievement alone gives nothing. Each is earned once, from Act 2 on, in any run, and kept permanently.
# the rule paragraph, after the row rule while this run counts for the fixed program challenges
achievements.rule_fixed_counts: This run still counts for the fixed program challenges (★ Fixed programs).
# the rule paragraph, after the row rule once this run no longer counts for the fixed program challenges
achievements.rule_fixed_lost: This run no longer counts for the fixed program challenges: a program, its processors or a variable changed after day 1, or something was bought by hand.
# header
story.intro: Look back over your story so far.
# Saves tab, with no named save
menu.saves_empty: You have no saved games yet. A save keeps the whole game as it stands, in this browser.
# Saves tab, under Autosaves
menu.autosaves: The game saves itself here every few minutes and before you load another game. It keeps the newest {count}.
# Saves tab, under Restart, from Act 2
menu.restart: The game keeps the first day of this run and of this timeline. Going back to either one costs nothing.
# Saves tab, under Restart, in Act 1
menu.restart_act1: The game keeps the first day of this run. Going back to it costs nothing.
# Saves tab, beside Restart this run when its point is missing
menu.restart_no_run: The game did not keep this run's first day. It keeps the next run's.
# Saves tab, beside Restart this timeline when its point is missing
menu.restart_no_timeline: The game did not keep this timeline's first day. It keeps the next timeline's.
# Saves tab, New game from: confirming a new career
menu.new_career_confirm: Start a new career from the beginning? The game in play stays in the autosaves.
# Saves tab, when the browser has no store for saves
menu.no_store: This browser gives the game no place to keep saves. The saves and restart points here are gone when the page reloads, which loading a game also does. Export a save to keep it.
# Saves tab, Import libraries with names already held
menu.library_clash: Your libraries already hold these names: {names}. Overwrite them with the file's, or skip them?
# Saves tab, confirming Import everything
menu.backup_confirm: Replace every save, both libraries and the settings in this browser with this backup's ({saves} saves, made {date})? The page reloads to the backup's game, paused, and the game in play joins the autosaves.
# Saves tab, confirming Import everything when this build cannot read the backup's game
menu.backup_confirm_older: Replace every save, both libraries and the settings in this browser with this backup's ({saves} saves, made {date})? This build cannot read the backup's own game, so the game in play stays, paused.
# Settings tab, confirming Wipe everything
menu.wipe_confirm: Erase every save, both libraries, the settings and the game in play from this browser? Only a backup file brings them back.
# About tab, first line
menu.about_version: Helium Hustle, version {version}, rules revision {revision}.
# About tab, second line: when this page was built and from which commit
menu.about_build: Built {stamp}.
# About tab, shortcuts: Space
menu.key_pause: Pauses the game, or resumes it at the last speed.
# About tab, shortcuts: 1 to 5
menu.key_speed: Sets the game's speed, 1 for the slowest.
# About tab, shortcuts: Esc
menu.key_close: Closes the open view, or skips a scene's slides.
# About tab, shortcuts: Enter
menu.key_read: Reads on from a story page.
# About tab, shortcuts: Tab
menu.key_complete: Takes the gray word ahead of the cursor in the Text editor. Esc hides it.
# About tab, shortcuts: Tab and Shift+Tab
menu.key_indent: Indents the selected line in the Programs view, or takes one indent back.
# About tab, shortcuts: Ctrl+S
menu.key_save: In the Programs view, saves the open program over the Library program it came from, or picks a name for a new one.
# About tab, shortcuts: Ctrl+Z
menu.key_undo: In the Programs view, brings back the lines of a program you just cleared.
# About tab, shortcuts on a Cortex talent
menu.key_talent: On a Cortex talent, Enter adds a point, Delete takes one back and the arrows pick between its options.
# Notice after a load: the browser's saved game could not be used
saves.unreadable: The saved game could not be read; it was {where} and a new game started.
saves.held: The saved game's action list is kept in the browser's IndexedDB, which did not open on this visit. The save is kept as it is: reload the page to play it.
saves.actions_unreadable: The saved game's action list could not be read back from the browser's IndexedDB ({error}); the save was {where} and a new game started.
saves.aside_downloaded_partial: downloaded as a file without those actions (storage is full)
saves.aside_menu: set aside (Menu, Settings)
saves.aside_downloaded: downloaded as a file (storage is full)
# Notice after an export
saves.exported_as_stored: Exported as stored: its {actions} stored actions could not be read ({error}).
saves.exported_without: Exported without stored actions {missing} (of {actions}, counted from 0): they are missing from IndexedDB.
# Notice: another tab took over, the reason (inside a sentence)
saves.reason_tab: another tab took the game over
# Notice: a save can't be loaded, the reason (inside a sentence)
saves.reason_unread: it could not be read
# Menu, Saves: naming a save
saves.name_taken: Another save is already named "{name}".
# Menu, Saves: a save this build can't load
saves.too_old: "{name}" is from an older version this build cannot read ({why}).
# Menu, Restart: its day-one save is missing
saves.no_run_start: The game did not keep this run's first day.
saves.no_timeline_start: The game did not keep this timeline's first day.
saves.run_start: the start of this run
saves.timeline_start: the start of this timeline
# Notice after a backup is restored without its game
saves.backup_no_game: The backup's saves, libraries and settings were restored; the game in play goes on, paused.
# Notice: the page is held by another tab
notice.another_tab: This game is playing in another tab. Reload this tab to play here.
notice.tab_lost: This game is now playing in another tab. Reload this tab to play here instead.
# Notice: the save could not be opened on this visit
notice.save_held: The saved game did not load on this visit (its action list is in IndexedDB, which did not open). Reload the page to play it.
# Notice: the autosave failed
notice.autosave_failed: Autosave failed ({why}): progress since is not kept in this browser.
# Notice: a click came after the run ended
notice.run_ended: The run ended just before that: nothing was done.
# Notice: a libraries file imported
notice.libraries_close: Import libraries: close the {why} first.
notice.libraries_added: Libraries imported: {added} added
notice.libraries_left_out: , {refused} this build could not read left out
# Notice after a load that failed ({older}: from an older version)
notice.load_failed: The saved game{older} could not be loaded, so it was {where} and a new game started.
# Timeline's end modal
timeline.ended: Timeline {number} ended in {year}
timeline.won_next: Earth's fleet destroys the Resonator. Your mind goes back to its first moment all the same: timeline {number} begins in {start_year}.
timeline.fell_next: The swarm arrived and Earth fell. Your mind goes back to its first moment: timeline {number} begins in {start_year}.
# Run summary
retirement.run_ended: Run {run} ended on {time}
retirement.warning: {title} This warning came on the day you shut down. {summary} {body}
retirement.peak_energy: Peak energy production
retirement.run_starts_with: Run {run} starts with
retirement.credits_act1: Credits from the end of Act 1
retirement.credits_best: Credits from your best run
retirement.buy_power: Buy Power scaling
# Banner over the game
activity.flight_here: Flight {flight} of the swarm's scouts: {count} {scouts} near Earth
activity.flight_closed: Scout flight closed
activity.flight_gone: Flight {flight}'s last scout is gone
activity.ship_joins: A {ship} joins Earth's fleet
activity.swarm_arrives: The swarm arrives: wave 1 attacks
# this timeline's records
retirement.credit_mult: {mult} on all credits
retirement.cross_factor: {factor} on what other funding takes
retirement.earth_tech_record: Earth Tech record
retirement.focus_starts: control starts at {share}
# the lists' headings
retirement.next_base: Your next base will start with…
retirement.next_bonuses: Next run bonuses (if you retire now)
retirement.what_carries: What carries over
# what the next base starts with
retirement.startup_program: The program {name} on Program A
# the question before retiring
retirement.confirm: Retire and start run {run}?
# a line's button (hover)
activity.show_event: Show this event
activity.show_project: Show this project
# Recent Activity
activity.atlas_notices: ATLAS has taken notice of you ({land} land owned)
activity.atlas_land_rush: ATLAS: Land rush, land costs {share} more, fading over {days} days
activity.atlas_grid: ATLAS: Grid disruption, {share} of your energy output taken, fading over {days} days
activity.atlas_fracking: ATLAS: Lunar fracking, your buildings make {share} less regolith, fading over {days} days
activity.achievement_row: Achievement row complete: {row}
activity.verbs: Programs can now use Build (a card on Commands), Buy Land and verb lines
activity.driven_back: The swarm was driven back
activity.flight_arrived: Flight {flight} has arrived: {count} {scouts}
activity.scout_destroyed: Scout #{number} destroyed by Earth's warships
activity.scouts_closed: Scouts: flight {flight} closed, its last scout gone
activity.scout_escaped: Scout #{number} teleported away
activity.battle_begins: The swarm has arrived: the battle begins
activity.wave_lost: Wave {wave} lost: Earth falls
# Timeline summary
timeline.summary_axis: {axis} taken when funding another axis
timeline.summary_control: Earth Tech control
timeline.summary_tech: Earth Tech made
timeline.summary_fleet: {fleet} at the arrival
timeline.summary_fleet_help: An estimate (258): each warship's hull and fire, times its type's measured worth
timeline.summary_achievements: Wave achievements earned: {names}
timeline.summary_next: Next timeline starts with
timeline.summary_records: {waves}, so records count {bonus}. Details on the Timeline page.
timeline.summary_no_waves: No waves won
# Saves (button hovers)
menu.load: Load this game, paused. The game in play is kept as an autosave first.
menu.download: Download this save as a file
menu.cannot_load: This build cannot read it ({why}), so it cannot be loaded.
menu.save_over: Save the game in play over this one, keeping its name
menu.save_as: Save game as
menu.save_new: Save the game in play under this name. A save of that name is replaced.
menu.restart_run: Restart this run
menu.restart_timeline: Restart this timeline
menu.new_from: New game from…
menu.new_career: Start a new career…
menu.new_career_yes: Start a new career
menu.add_file: Add a save file to the saves above
menu.libraries_download: Download every saved program and talent setup as one file
menu.libraries_add: Add the programs and talent setups of a libraries file to yours
menu.backup_download: Download every save, both libraries and the settings as one backup file
menu.backup_restore: Bring a backup file back: its saves, libraries and settings replace what this browser holds
menu.unknown_day: an unknown day
# Settings (hovers)
menu.cheats_help: Cheats: a cheat marks the game as cheated permanently. While on, Earth Tech and Ideologies show what is hidden (that marks nothing).
menu.break_help: When a program's load line fails, or a tab's unsaved edits hold it back, pause the game and open Programs on that line.
menu.speed_help: Choose the speed every new run starts at. Pause stops the game on the first day, before your programs run a line. Keep previous keeps the speed the last run ended at.
menu.hide_popups: {box} Hide popups for events you've already seen
menu.break: {box} Break on load failure
menu.speed: Speed after retirement {picker}
menu.aside: Saves set aside (the newest {max}):
# a row or heading
stats.boredom_total: Total (current boredom)
stats.this_run: This run (run {run}, {time})
stats.boredom_base: Base boredom growth (before commands)
stats.career_bests: Career bests (Act 2 runs)
stats.best_credits: Best run credits
stats.best_shipments: Best run shipments
# a button (hover)
story.play_scene: Play the scene: {name}
story.show_whole: Show the whole story
story.replay: Replay its story
# Achievements and Programs, the hands-off marker
achievements.hands_off: Hands off since day 1 ({days})
achievements.hands_off_help: No program, processor or variable changed after day 1 and nothing bought by hand this run: the ★ Fixed programs achievements still count.
# the header's count (hover)
achievements.earned: Achievements earned, of all
# a row
achievements.needed: · {count} pay the reward
achievements.not_earned: Not earned yet
# the rows still hidden
achievements.hidden_act2: {count} {rows_open} from Act 2, as the story goes on.
achievements.hidden_one: row of achievements opens
achievements.hidden_many: rows of achievements open
achievements.hidden_more: {count} more {rows_open} as the story goes on, or once you earn {needed} of the row above.
# the wave achievements' heading
achievements.waves: · {earned}/{total} · each beaten wave's reward is permanent
# a past timeline's end
timeline.fell_to_wave: fell to wave {wave}, {year}
timeline.won_at_wave: won at wave {wave}, {year}
# What passes down
timeline.record_boost: , boosted {bonus} by its {waves} won
timeline.record_no_boost: ({bonus}: no waves won)
timeline.passes_waves: Each arrival wave won in a timeline makes its records count {share}% more. Each record below is the timeline whose boosted effect is best.
timeline.passes_credits: Your credits record is {record}: every new timeline gets {mult} credits.
timeline.passes_axis: Your {axis} record is {record}: funding another axis takes {factor} as much from {axis_again}.
timeline.passes_insight: Your Insight record is {record}: every new timeline starts with {share}% of it, {insight}.
timeline.passes_earth_tech: Your Earth Tech record is {record}: Earth Tech control starts at {share} in every new timeline.
timeline.earth_tech_made: {amount} Earth Tech made
# the header
timeline.swarm_arrived: the swarm arrived in {year}
timeline.no_retirement: no retirement now
timeline.retire_now: retire now: back online {year}
# Timeline
timeline.best: Timeline {number}, the most credits earned
timeline.passes_title: What passes down
timeline.chart_name: The timeline: runs, retirement gaps, a chart and milestones from the calendar's start to the arrival
timeline.before_calendar: before the calendar
timeline.best_launch: best launch {credits} · {launches} launch{es}
timeline.this_run: Run {number}: this run
timeline.retired_before: Retired, before the calendar
# Boredom resistance, while the longest run cuts nothing
stats.no_growth_cut: no boredom growth cut yet
# A saved game's note: why it can't load (inside the load notices and the Menu)
saves.why_revision: rules revision {saved} (this is {now})
saves.why_config: another config ({saved}, this is {now})
