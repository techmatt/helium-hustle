[panels .text]
# Program tab (right column), a program with no lines
programs.empty: This program is empty. Add commands from the Commands panel. A program runs one step a day, once for each processor on it.
# Program tab (right column), below the lines at high speed
programs.lines_span: The lines redraw every {days} days, and each one shows what ran over those days.
# Programs view's Library panel, with no saved program
programs.library_empty: You have no saved programs yet. Your saved programs stay with you across retirements, new games and loaded saves.
# header
programs.intro: Write, save and reuse longer programs.
# All instructions: an instruction's hover card
programs.until_done_help: This line runs the lines under it again and again, and stops after a pass where every line is done: an up to N line once you own N (for pads, once N carry the good), an up to rank K line once that rank is held, a fund line once its project is complete (for one you can build again, such as a ship, once the first is complete, or once N are with up to N; for a fund line that names one resource, once that cost is fully paid, or once N are complete with up to N), a buy line once it runs or its resource is full, any other line once it runs. Goals skipped by an if still have to be met. A line that fails moves on to the next. If a line can never be done, the block never ends: that is yours to fix. A break line in the block leaves it early, and a continue line starts a new pass.
programs.continue_help: This line skips the rest of the while or until done block around it and goes back to the top of that block. A while checks its comparison again first, and the program moves on if it is no longer true. An until done starts a new pass, even if every line so far was done. If there is no such block around it, the program goes back to its first line. It takes no day. Put it under an if to go back only when a comparison is true.
programs.break_help: This line leaves the while or until done block around it at once, and the program goes on with the first line after that block. It takes no day. Put it under an if to leave only when a comparison is true. It works only inside such a block. To pause the game instead, use breakpoint.
programs.breakpoint_help: A breakpoint pauses the game at the end of any day a program passes this line, and opens Programs on it. It takes no day, so the program runs as it would without it; resume and it carries on past. A breakpoint can also go in the braces of a load line.
programs.focus_help: Choose which Earth Tech tracks the Earth Tech you direct goes to; every other track is unticked. The ticked tracks also take the Focus share of the Earth Tech that Earth's scientists make on their own. Name several with commas: focus industry, society.
programs.pick_help: This line picks one part of a "Pick one" row on the Earth Tech view, as clicking that part does: pick fuel cell array. The line waits until Earth Tech reaches that row, and the pick lasts until the timeline ends.
programs.assign_help: This line gives a variable a new value: RESERVE = 3000, or RESERVE = credits for the credits you hold now. A number can also go up or down by a step: COUNT = COUNT + 1. A variable that holds an ideology, a resource or a project takes a name: GOOD = titanium. Add the variable in the Variables panel first.
programs.build_help: This line buys one more of a building each time a program runs it. Add up to N and the line buys only while you own fewer than N, then is done: build solar panel up to 6.
programs.run_help: This line sets how many of a building are switched on: run smelter 2 leaves two running, run smelter 0 stops them all, run smelter all runs every one you own. You can switch off only a building with upkeep.
programs.research_help: This line buys a research item, as your click on the item's card on the Research panel does: research basic blueprints. The line fails while you can't pay for the item, and the line is done once you have researched the item.
programs.fund_help: This line sets how much of each cost a project takes a day, as the rate buttons on the project's card do: N a day, or max for the most the project can take. With no number the line funds at max, and the line is done once the project is complete. A project you can build again, such as a ship, also takes up to N: fund picket max up to 5. That line is done once N are complete this timeline, and the project's funding stops with the last one, even funding you set before the line ran. Without up to N, the line is done after the first one but keeps funding more. A rate of 0 stops the funding, and that line is done as soon as it runs.
programs.fund_resource_help: This line sets how much of one cost a project takes a day and leaves the project's other costs as they are: fund ai consciousness act helium-3 2. The amount is N a day, or max for the most the project can take. The line is done once that cost is fully paid or the project is complete. Put the line after one that funds the whole project to hold a single cost to its own rate. If that other line has an up to N, this cost's funding still stops with the last one, and this line does not start it again. A project you can build again also takes up to N here: fund picket propellant 2 up to 2. That line is done once N are complete this timeline, and this cost's funding stops with the last one. A rate of 0 stops that cost's funding, and that line is done as soon as it runs.
programs.fund_ideology_help: This line funds one ideology, as the Fund command for that ideology does: the ideology you name gains, and the other two lose a little. Put a count first to fund several times: 5x fund humanists. Add a rank to stop there: fund humanists up to rank 2.
programs.buy_help: This line buys a resource with your credits, as the Buy command for that resource does. Put a count first to buy several times: 10x buy ice. When your storage has no room for one more purchase, the line buys nothing and counts as done.
programs.promote_help: This line raises the demand level of one of the goods you launch, as the Promote command for that good does: promote helium-3. Put a count first to promote several times.
programs.overclock_help: This line boosts one kind of building for a few days, as the Overclock command of that name does: overclock mining raises your extractors' output, overclock factories raises your processing buildings' output. Each time a program runs the line the boost grows, up to the command's limit.
programs.load_talents_help: This line loads one of your saved talent setups by name, as the Cortex's Load button does: a free respec into that setup. The setup's list becomes your plan, and each new talent point goes to the first entry your build can take. The line is done while that setup is already your plan.
programs.load_inline_help: This line loads the lines in the braces into that tab, a semicolon between them, as loading a saved program does: commands, verbs and breakpoint only, no if, while, until done, continue, break or list. A line there can name a variable, whose value is read each time the line runs in its tab. The tab keeps no Library program, so it reads (inline). Like any load, it never replaces a tab's unsaved edits, and a tab already holding those lines is left as it is. Empty braces clear the tab and free its processors. In place of a letter you can write "this", which means the tab the line runs in.
programs.buy_land_help: This line buys land with your credits, as the Buy Land button on the Buildings panel does. Add up to N and the line buys only while you own less than N land in all, then is done: buy land up to 40.
programs.list_help: This line writes a list that the program's other lines can read: PROJECT_LIST = [foundation grant, lunar cartography]. The entries are all numbers, or all names of projects, resources or ideologies. The line takes no day, and it works from anywhere in the program. Only this program can read the list.
programs.lookup_help: This line gives a variable one entry of a list in this program: ACTIVE_PROJECT = PROJECT_LIST[run number] takes the first project on run 1 and the second on run 2. The counting starts at 1, and a number with a fraction is rounded down. When the list has no such entry, the line fails and the variable keeps the value it had. The variable must hold the same type as the list's entries.
programs.set_pads_help: This line switches launch pads to one good until N of them carry it, as the Cargo choice on a pad does: set pads helium-3 up to 2. The line takes empty pads first, then returning pads, then loaded ones, whose cargo goes back to your stockpile. It is done once N pads carry the good, and fails while you own fewer than N pads or a quest keeps the good off them.
programs.pay_atlas_help: This line sets the share of your new Insight that goes to ATLAS, as the slider on ATLAS's card does. For example, pay atlas 50% gives him half of it until the price of his next action is paid, and after that you keep all of it. With no percent, the line gives him all of it until the price is paid. A variable above 100 counts as 100.
programs.load_program_help: This line loads one of your saved programs into a program tab, as the Library's Load button does: load "Mining" into B. The line never replaces a tab's unsaved edits, and it is done while the tab already holds that program. In place of a letter you can write "this", which means the tab the line runs in: load "Mining" into this.
programs.assign_processors_help: This line sets how many processors a program tab has, as the − and + buttons on that tab do: assign processors B 2. Write all to give the tab every processor no other program uses. The line never takes a processor from another program. A tab runs its line of the day once for each processor it has. In place of a letter you can write "this", which means the tab the line runs in: assign processors this 2.
programs.set_speed_help: This line changes the game's speed, as the speed buttons do: set speed 3x. A set speed pause line pauses the game until you resume it, and the program carries on from its next line.
programs.if_help: This line runs the lines indented under it only when its comparison is true: if credits > 1000. The line ends in a colon, which the game adds for you. It can also ask whether research is bought or a project is built: if class d theorems not researched, if foundation grant complete. Put an else if line after the block to check another comparison when this one is false, and an else line last for the lines that run when none is true.
programs.while_help: This line runs the lines indented under it again and again while its comparison is true: while credits < 1000. The line ends in a colon, which the game adds for you. It can also wait for research or a project: while foundation grant not complete. The program moves on to the lines after the block once the comparison is false. A break line in the block leaves it early, and a continue line goes back to its top.
# Programs: hover on `this` in a program line
programs.this_tab: "this" means the tab the line runs in: here, Program {program}.
programs.this_tab_inline: In the braces, "this" means the tab those lines run in: here, Program {program}.
# a line's dot (hover): a line that is always free
gutter.else: Else: free; its if decides which body runs
gutter.else_if: Else if: checked, for the day, only when every branch above it was false; otherwise free
gutter.continue: Continue: free; the program goes back to the top of the loop around it, or to its first line
gutter.break: Break: free; the program leaves the loop around it and goes on after it
gutter.breakpoint: Breakpoint: free; the game pauses at the end of any day a program passes it
gutter.list: List: free; the program passes it, and its other lines can read it
# a line's dot (hover): a line that does not run
gutter.invalid: Not valid here
gutter.locked: Valid, but not unlocked yet this run
gutter.invalid_note: not valid here
# a repeated line's dots (hover), the end of a phrase
gutter.no_pad: , no pad ready
gutter.at_cap: at the cap
gutter.earlier: (an earlier pass)
# All instructions
programs.insert_below: Insert below the cursor: {code}
programs.researched_for_good: Researched for good
programs.funnel_help: The Earth Tech funnel: this share of science income goes to Earth, 1:1, in steps of {step}%.
programs.load_setup_help: Loads this saved talent setup, as the Cortex's Load button does: a free respec into it. Its list becomes the plan, and each new point goes to its first entry the build can take.
# the Library
library.not_saved: Program {letter} not saved to the Library ({why}).
library.no_lines: Program {program} has no lines to save
library.save_as: Save Program {letter} as
library.save: Save Program {program} to the library (kept across retirements)
library.startup_unmark: The startup program: click to unmark it
library.startup_mark: Make it the startup program: it loads into Program A at the start of every run
library.startup_later: The startup program: it loads into Program A at the start of every run once you research Metaprogramming
library.startup: The startup program: it loads into Program A at the start of every run
library.replace: Replace Program {program}'s lines with these
library.save_source: Save Program {program}'s lines over this one, its source (Ctrl+S)
library.save_again: Press again to save Program {program}'s lines over this one
library.save_over: Save Program {program}'s lines over this one, keeping its name (asks first)
# The processor dots and buttons (hovers)
programs.centers_short: Data Centers short of upkeep: the rest wait until it is paid
programs.processor_less: Take a processor off this program
programs.processor_more: Put a free processor on this program
# a row's hover and buttons
programs.move_out: Move out of the block
programs.move_in: Move into the block before it
# a condition's fields (hovers)
programs.years_to_arrival: Years to the arrival
programs.remainder: Its remainder by this number or variable (empty: none): timeline % 4 = 1 is every fourth timeline
programs.yes_or_no: Yes or no
programs.percent_of_cap: A percent of its cap
programs.per_day: A day (negative: a loss)
programs.percent_of_alert: A percent of the alert bar
programs.percent_demand: A percent, with the speculators on the good counted
programs.or_variable: , or a variable's name
programs.unit_to_amount: A percent of its cap: click for an amount
programs.unit_to_percent: An amount: click for a percent of its cap
programs.locked_run: . Locked this run
# a line's fields (hovers)
programs.up_to_rank: up to rank {rank}
programs.up_to_rank_label: up to rank
programs.up_to_rank_help: Funds while this rank is below the number, and is done at it or above (empty: it funds every time)
programs.up_to_rank_name: Up to rank
programs.repeat: Days this line runs in a row (its repeat count); each day it runs once per processor
programs.not_available: Not available right now
programs.build_up_to: Stop once this many are owned (empty: build one every pass)
programs.land_up_to: Stop once this much land is owned in all, free plus built on (empty: buy one every pass)
programs.edit_in_text: (edit in Text)
programs.clears_tab: clears the tab
programs.inline_lines: Plain lines, a semicolon between them; Enter to apply. Left empty, it clears the tab and frees its processors.
programs.names_one: The line names at least one
programs.nothing_to_name: (nothing to name yet)
programs.fund_one_cost: The line sets how much of this cost the project takes a day and leaves its other costs as they are. It is done once this cost is fully paid, or with a number after "up to" once that many are complete.
programs.fund_every_cost: The line sets how much of every cost the project takes a day. Pick one resource to set that cost alone.
programs.whole_from_1: A whole number from 1
programs.atlas_percent: A percent of your new Insight, 0 to 100, or empty for all of it
programs.funnel_percent: A percent of science income, in the funnel slider's steps
programs.run_count: How many run: exactly this many, or all owned when more (0 stops them), or all
programs.fund_a_day: A whole number a day of this resource (0 stops it), or max
programs.fund_each_a_day: A whole number a day on each cost (0 stops it), or max
programs.whole_or_all: A whole number, or all
programs.fund_until_resource: Stop this resource's funding once this many are complete this timeline (empty: no end of its own)
programs.fund_until: Stop once this many are complete this timeline (empty: fund one after another)
# Programs, a tab (hovers)
tabs.from_library: From the Library's {program}{unsaved}
tabs.unsaved: , with unsaved edits
tabs.from_inline: Loaded by an inline load line{unsaved}
tabs.nothing_to_restart: Nothing to restart
tabs.restart: Run Program {program} again from line 1, every line fresh
tabs.empty: Empty Program {program} (Ctrl+Z brings it back)
tabs.nothing_to_clear_undo: Nothing to clear (Ctrl+Z brings back what was cleared)
tabs.nothing_to_clear: Nothing to clear
# The right column, Programs
programs.no_processors: Program {program}: no processors
programs.clear: Clear this program
programs.edit: Edit Program {program} in the Programs view, with the library
# a notice
editor.unreadable: the text could not be read
editor.run_ended: the run ended
editor.not_saved: Programs: Program {program} not saved ({why}); the text is kept there.
# its buttons and status
editor.switch: Switch program (saves this one first)
editor.paused: Paused: edits apply as you type
editor.save: Save the text as this program (leaving the view or changing the game speed saves too)
editor.locked_run: {locked} locked this run
editor.changed_outside: The program changed outside the editor: Apply replaces it with this text.
editor.applying: Applying when you stop typing.
editor.unsaved: Unsaved: Apply, change the game speed, or leave the view, to save.
editor.name: Program {program} as text
# Programs, Variables
variables.empty: None yet. Add one here, then change it in a program: RESERVE = 3000.
variables.type: What {name} holds. It can change only while no program line uses {name_again}, and the start value is then reset.
variables.start: Changing {name}'s start value sets its current value too.
variables.now: {name} now, as this run's programs have set it{type}.
variables.remove: Remove {name} (only while no program line uses it)
variables.new_name: New variable's name
variables.new_type: New variable's type
variables.new_start: New variable's start value
variables.add: Add the variable (capital letters, digits and underscores, starting with a letter, at least two characters)
# a break on a `load` line whose reason isn't known
programs.could_not_run: it couldn't run
