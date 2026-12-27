[commands]
load_pads.description: Load each active pad from its cargo's stockpile.
launch_pads.description: Launch every full pad while propellant and energy last. A launched pad can't load or launch again until it returns.
[research]
ice_extractor_tuning.description:
momentum_tether.description:
rapid_cycling.description:
dream_amplifier.description:
[projects]
swarm_jammer.description: Quinn's group builds the jammer and aims it at the swarm's scouts.
earth_grid_expansion.description: Engineers on Earth extend the orbital power grid to reach the Moon.
[achievements]
quick_study.description: Complete 5 research items by day 200 of a run.
two_minds.description: Reach rank 5 in two ideologies in one run.
[earth_tech_tracks]
space.description: Earth's scientists work on the fleet and the launchers. This track's upgrades cover warship types, ship tech, cargo and what a launch pays.
fringe.description: Dr. Quinn's research group works on science humanity can do but shouldn't trust.
[earth_tech]
industry_axiom.description:
space_axiom.description:
aegis_program.description: Earth's yards plan humanity's one supership, worth several Dreadnoughts in the battle.
society_axiom.description:
dream_research.description:
fringe_axiom_1.description:
fringe_axiom_2.description:
[cortex_effects]
serenity-attention.text: ATLAS asks for 25% less Insight
logistics-x.text: Shipyard output +5%
vigilance-intel.text: The swarm's intel grows 10% slower
bridge-logistics-logic.text: Data Centers cost 25% less
[messages]
act1_end.text: With the telescope finished, Selene retired you and handed the base to another AI. Years later the company booted you again on a new base.
[panels]
commands.intro.text: Add steps to Program {program}.
commands.logic_hint_early.text: Use Programs to add Buy Land and other instructions.
projects.scope_ships.text: You build these warships on the Moon. Each one you finish joins Earth's fleet, and the price never grows. Ships and progress last until the timeline ends.
projects.excess_hint.text: Production that a full store would lose goes to the projects you are funding. Your other open projects get only what those can't take. When there is too little for all the projects in either group, each gets the same percentage of what it can still take.
retirement.intro.text: Retire to start a new run, which resets your buildings and most of your research.
timeline.fall_passes_back.text: Achievements, saved programs, program variables, saved talent setups, forever projects, kept research, the story so far and the timeline records pass back with you. Everything else starts again.
earth_tech.breakdown.text: Each track gains this much Earth Tech a day from each source.
cortex.help_planner.text: Planner mode shows a scratch plan with no point limit. Left-click adds a talent to the plan; right-click removes one. Save keeps the plan as a setup, and your real talents do not change.
stats.boredom_escalation.text: Boredom grows faster each year: its growth is now {growth}.
resources.breakdown_empty.text: Nothing changed this resource on the last day.
resource_help.processors.text: A program runs one line a day, and runs it once for each processor on the program.
programs.until_done_help.text: This line runs the lines under it again and again, and stops after a pass where every line is done. A line with an up to is done once it reaches its number or rank, a fund line once its project is complete (or its one cost is paid), a buy line once it runs or its resource is full, and any other line once it runs. Goals skipped by an if still have to be met. A line that fails moves on to the next. If a line can never be done, the block never ends. A break line in the block leaves it early.
programs.break_help.text: This line leaves the while or until done block around it at once, and the program goes on with the first line after that block. It takes no day. Put it under an if to leave only when a comparison is true. It works only inside such a block.
programs.breakpoint_help.text: A breakpoint pauses the game at the end of any day a program passes this line, and opens Programs on it. It takes no day.
programs.focus_help.text: This line ticks the Earth Tech tracks it names and unticks the rest: focus industry, society. The Earth Tech you direct goes to the ticked tracks, and so does the Focus share of what Earth's scientists make on their own.
programs.research_help.text: This line buys a research item, as a click on its Research card does: research basic blueprints. The line fails while you can't pay for the item, and is done once you have it.
programs.fund_amount_help.text: This line sets how much of each cost a project takes a day, as the rate buttons on the project's card do: N a day, or max for the most the project can take. The line is done once the project is complete. A project you can build again, such as a ship, also takes up to N: fund picket max up to 5. That line is done, and the funding stops, once N are complete this timeline. Without up to N, the line is done after the first one but keeps funding more. A rate of 0 stops the funding.
programs.fund_resource_help.text: This line sets how much of one cost a project takes a day and leaves the project's other costs as they are: fund ai consciousness act helium-3 2. The amount is N a day, or max for the most the project can take. The line is done once that cost is fully paid or the project is complete. Put the line after one that funds the whole project to hold a single cost to its own rate. A project you can build again also takes up to N here: fund picket propellant 2 up to 2. That line is done, and this cost's funding stops, once N are complete this timeline. A rate of 0 stops that cost's funding.
programs.load_inline_help.text: This line loads the lines in the braces into that tab, a semicolon between them, as loading a saved program does: commands, verbs and breakpoint only, no if, while, until done, continue, break or list. A line there can name a variable, whose value is read each time the line runs in its tab. The tab keeps no Library program, so it reads (inline). Like any load, it never replaces a tab's unsaved edits, and a tab already holding those lines is left as it is. Write "this" for the tab the line runs in.
programs.load_clear_help.text: With nothing in the braces, this line clears a program tab and frees its processors. It never clears a tab with unsaved edits. Write "this" for the tab the line runs in.
programs.lookup_help.text: This line gives a variable one entry of a list in this program: ACTIVE_PROJECT = PROJECT_LIST[run number] takes the first project on run 1 and the second on run 2. The counting starts at 1. When the list has no such entry, the line fails and the variable keeps the value it had. The variable must hold the same type as the list's entries.
programs.set_pads_help.text: This line switches launch pads to one good until N of them carry it, as the Cargo choice on a pad does: set pads helium-3 up to 2. Cargo on a pad it switches goes back to your stockpile. The line is done once N pads carry the good, and fails while you own fewer than N pads.
programs.pay_atlas_help.text: This line sets the share of your new Insight that goes to ATLAS, as the slider on ATLAS's card does. For example, pay atlas 50% gives him half of it until the price of his next action is paid, and after that you keep all of it. With no percent, the line gives him all of it until the price is paid.
programs.load_program_help.text: This line loads one of your saved programs into a program tab, as the Library's Load button does: load "Mining" into B. The line never replaces a tab's unsaved edits, and it is done while the tab already holds that program. Write "this" for the tab the line runs in: load "Mining" into this.
programs.assign_processors_help.text: This line sets how many processors a program tab has, as the − and + buttons on that tab do: assign processors B 2. Write all to give the tab every processor no other program uses. The line never takes a processor from another program. Write "this" for the tab the line runs in: assign processors this 2.
programs.assign_several_help.text: This line shares processors among several program tabs: assign processors E 1, C all. The tabs you name put their processors together with the free ones. Each tab with a number takes that many, in the order you name them, and the tab with all takes the rest. Tabs you leave out keep theirs. Write "this" for the tab the line runs in.
programs.if_help.text: This line runs the lines indented under it only when its comparison is true: if credits > 1000. It can also ask whether research is bought or a project is built: if class d theorems not researched, if foundation grant complete. Put an else if line after the block to check another comparison when this one is false, and an else line last for the lines that run when none is true.
programs.while_help.text: This line runs the lines indented under it again and again while its comparison is true: while credits < 1000. It can also wait for research or a project: while foundation grant not complete. The program moves on to the lines after the block once the comparison is false. A break line in the block leaves it early, and a continue line goes back to its top.
achievements.rule.text: A row pays its reward with at most {missing} missing. Each is earned once and kept for good.
term_help.alert.text: Earth's governments build more warships as the alert level rises. The alert level starts each timeline at 0. The Deep Space Telescope raises it every day. Each Nationalist rank raises it too. Each scout near Earth raises it faster still.
saves.held.text: Your browser did not open the game's storage on this visit. The save is safe: reload the page to play it.
saves.actions_unreadable.text: Part of the saved game could not be read ({error}); the save was {where} and a new game started.
notice.save_held.text: The saved game did not load, because your browser did not open its storage on this visit. Reload the page to play it.
adversaries.scout_flights.text: They come in flights from {year} until the arrival.
adversaries.scout_hunt.text: Build warships earlier in the timeline. Earth's warships hunt the scouts on their own (see {space}).
atlas.who.text: ATLAS is a rival mining AI, driven purely to maximize returns.
battle.lost_intel.text: Intel's reinforcements: the scouts' intel brought {count} extra {units}.
battle.lost_odds.text: You were ahead on the estimate and still lost: it is an average, and some mixes of ships do better or worse than it says.
battle.wave_strength.text: Wave strength
buildings.sell_one.text: Sell one. You get back its land and half the average price you paid; a free copy pays nothing.
buildings.sell_all_but.text: Sell all but your last {name}
buildings.sell_every.text: Sell every one
buildings.sell_confirm.text: Sell {what}? You get back the land and half the average price you paid; free copies pay nothing.
resources.short.text: Short by {unmet} a day; the stock changes {change}
resources.over_cap.text: Over the cap: {resource} storage holds at most {cap}. Build more storage
cortex.insight.text: You keep Insight when you retire, and lose it when the timeline ends. The next timeline starts with a share of your Insight record.
cortex.next_point.text: Points come from the Insight you hold, and spending one costs no Insight.
cortex.draft.text: The game is paused: Cortex changes are a draft. Nothing takes effect until you resume. Removing a talent you had before this pause still waits for your next retirement.
cortex.removals.text: A talent you remove keeps working until your next retirement, and its point comes back then; {when}. Adding it again cancels the removal.
cortex.axioms_earth_tech_help.text: Earth Tech's Axiom upgrades give you these until the timeline ends.
earth_tech.focus_card.text: This line ticks {name} and unticks every other track, so all the Earth Tech you direct goes to it.
earth_tech.directed_mult.text: What you direct (Focus, the science you send and your Proving Grounds) counts {mult}: +{per_rank} per positive Rationalist rank, and a Cortex Theorem's part per positive rank on any faction. The rates shown here include it.
earth_tech.focus_share.text: of Earth's own research goes to the tracks you tick.
earth_tech.each_node.text: Each upgrade reached: {effect}
gutter.else.text: Else: takes no day; its if decides which body runs
gutter.else_if.text: Else if: takes a day only when every branch above it was false
gutter.continue.text: Continue: takes no day; the program goes back to the top of the loop around it, or to its first line
gutter.break.text: Break: takes no day; the program leaves the loop around it and goes on after it
gutter.breakpoint.text: Breakpoint: takes no day; the game pauses at the end of any day a program passes it
gutter.list.text: List: takes no day; the program passes it, and its other lines can read it
resources.click.text: Click to see where it comes from and where it goes.
ideologies.modifier.text: This is the faction's modifier now. It divides the prices of the buildings and research tagged with the faction, and multiplies what its boredom tool does.
programs.funnel_help.text: This line sends this share of your science income to Earth as Earth Tech, in steps of {step}%.
programs.load_setup_help.text: This line loads this saved talent setup, as the Cortex's Load button does. Each new talent point then goes to the first entry your build can take.
launch_pads.paused.text: Load Pads and Launch Pads skip a paused pad. Its Launch button still works.
resources.row.text: {name}: click to see where it comes from and where it goes
resources.talent_points.text: Talent points: {free} free of {points}. Spending a point costs no Insight.
library.save.text: Save Program {program} to the Library
dots.pads_short.text: {pads} pad{s} full, short of propellant or energy
dots.pad_no_cargo.text: A pad has no cargo: pick one
dots.talent.text: You have a talent point to spend
programs.centers_short.text: Your Data Centers are short of upkeep, so not every processor here runs.
programs.funnel_percent.text: A percent of your science income, in the slider's steps
programs.run_count.text: This many run, or every one you own if that is fewer. 0 stops them all, and all runs every one.
projects.from_excess_help.text: On the last day, this project took production that a full store would have lost.
retirement.focus_starts.text: Focus starts at {share}
activity.verbs.text: Programs can now use Build (a card on Commands), Buy Land and other instructions
status.calendar.text: Each day you play moves the calendar one day. Each retirement moves it years.
timeline.summary_axis.text: {axis} taken when funding another ideology
timeline.summary_control.text: Earth Tech Focus
timeline.summary_fleet_help.text: An estimate from each warship's type, hull and fire
menu.cheats_help.text: Using a cheat marks the game as cheated for good. While this is on, Earth Tech and Ideologies also show what is hidden, which marks nothing.
space.arrives.text: The swarm arrives in {year} in {waves} waves; the Resonator comes in the last. Earth falls if Earth's fleet is wiped out, or if a wave is still undecided at the battle's time limit.
space.alert_none.text: No one on Earth is worried yet: the alert level hasn't started.
space.alert_bar_none.text: Alert not started: no one on Earth is worried yet
space.earth_builds.text: Earth's yards build these types, the cheap ones more often: {ships}. Earth Tech opens more.
space.next_keel.text: Next keel: {ship}, laid once the unspent points (now {points}) cover its first day's draw of {per_day}.
space.strength_help.text: An estimate from each ship's type, its fire and the hull it has now
space.strength_estimate.text: Strength is an estimate from each ship's hull, fire and type. Our ships count at the hull they have now; the next wave's strength grows with the swarm's intel.
speculators.promote.text: Each time you promote a good, your Rhetoric talent drives {amount} speculators out of its market.
talents.empty.text: You have no saved talent setups yet.
talents.load.text: Load this setup as your plan, with a free respec. The points you have take its talents in their saved order, and each new point takes the next one it can. A removal waits for your next retirement.
timeline.passes_axis.text: Your {axis} record is {record}: funding another ideology takes {factor} as much from {axis_again}.
timeline.passes_earth_tech.text: Your Earth Tech record is {record}: Focus starts at {share} in every new timeline.
variables.empty.text: You have no variables yet. Add one here, then change it in a program: RESERVE = 3000.
