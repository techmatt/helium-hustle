[panels .text]
# Programs view's Library panel, with no saved program
programs.library_empty: You have no saved programs yet. Your saved programs stay with you across retirements, new games, and loaded saves.
# header
programs.intro: Write, save, and reuse longer programs.
# All instructions: an instruction's hover card
programs.until_done_help: This line runs the lines under it again and again, and stops after a pass where every line is done. A line with an up to is done once it reaches its number or rank, a fund line once its project is complete (or its one cost is paid), a buy line once it runs or its resource is full, a research cheapest line once nothing is left on sale for it to buy, a load pads or launch pads line every time, and any other line once it runs. Goals skipped by an if still have to be met. A line that fails moves on to the next. If a line can never be done, the block never ends. A break line in the block leaves it early.
# All instructions, in Act 1: the card beside var <NAME> = <value> and its forever form, when hovered
programs.var_act1_help: This line creates a variable and gives the value it starts with: var RESERVE = 3000. The value can also be an ideology, a resource, or a project, var GOOD = titanium, or a text in quotes: var GOAL = "build ships". Every program can use the variable. Loading a program never starts a value over. Put var lines at the top of a program, above its other instructions. They take no time to run.
# All instructions: an instruction's hover card
programs.var_help: This line creates a variable and gives the value it starts with: var RESERVE = 3000. The value can also be an ideology, a resource, or a project, var GOOD = titanium, or a text in quotes: var GOAL = "build ships". Every program can use the variable. Loading a program never starts a value over. To count your runs, put COUNT = COUNT + 1 under if run day = 0, as your startup program's first instruction. Put var lines at the top of a program, above its other instructions. They take no time to run.
programs.assign_help: This line gives a variable a new value: RESERVE = 3000, or RESERVE = credits for the credits you hold now. A number can also change by a step: COUNT = COUNT + 1, and -, *, and / work the same way. A variable that holds an ideology, a resource, or a project takes a name: GOOD = titanium. One that holds a text takes a text in quotes: GOAL = "build ships". Create the variable first, with a var line at the top of a program.
programs.buy_help: This line buys a resource with your credits, as the Buy command for that resource does. Put a count first to buy several times: 10x buy ice. When your storage is full, the line buys nothing and counts as done.
programs.overclock_help: This line boosts one kind of building for several days, as the Overclock command of that name does: overclock mining raises your extractors' output, overclock factories raises your processing buildings' output and the materials they use. Each time a program runs the line the boost grows, up to the command's limit.
programs.load_talents_help: This line loads one of your saved talent setups by name, as the Cortex's Load button does: a free respec into that setup. A variable that holds a text can stand for the name: load talents SETUP. The setup's list becomes your plan, and each new talent point goes to the first entry your build can take. The line is done while that setup is already your plan.
programs.load_inline_help: This line loads the lines in the braces into that tab, separated by semicolons. They can be commands, verbs, and breakpoint, but not if, while, until done, continue, break, or a list. The line never replaces a tab's unsaved edits. Write "this" for the tab the line runs in.
programs.list_help: This line writes a list that the program's other lines can read: PROJECT_LIST = [foundation grant, lunar cartography]. The entries are all numbers, all names of projects, resources, or ideologies, or all texts in quotes: GOALS = ["build ships", "max ideology"]. The line takes no day, and it works from anywhere in the program. Only this program can read the list.
# All instructions, in Act 1: the card beside <variable> = <list>[<number>] when hovered
programs.lookup_act1_help: This line gives a variable one entry of a list in this program: ACTIVE_PROJECT = PROJECT_LIST[2] takes the second project. The counting starts at 1. When the list has no such entry, the line fails and the variable keeps the value it had. The variable must hold the same type as the list's entries.
# All instructions: an instruction's hover card
programs.load_pads_help: This line loads any good onto your pads, in the order of the loading priority. Name a good to load only that one: load pads titanium. Add above to keep some of each good in reserve: load pads above 25% keeps 25% of storage in reserve, and load pads above 100 keeps 100. With nothing over the reserve, the line loads nothing.
programs.prioritize_help: This line puts one good first in the loading priority, so a Load fills its pads before the others: prioritize titanium. The other goods keep their current order behind it, and the order resets each run.
programs.prioritize_several_help: This line puts several goods first in the loading priority, in the order you write them: prioritize propellant, titanium. The other goods keep their current order behind them, and the order resets each run.
programs.set_pads_help: This line puts exactly N launch pads on one good: set pads helium-3 2. With too few, other pads switch to it, emptiest first. With too many, the extra pads go to No cargo, so 0 clears them all. With all, it splits your pads over every good, one each in the order of the loading priority, then a second each, until every good has N or the pads run out. Cargo on a pad it switches goes back to your stockpile.
programs.load_program_help: This line loads one of your saved programs into a program tab, as the Library's Load button does: load "Mining" into B. The line never replaces a tab's unsaved edits, and it is done while the tab already holds that program. Write "this" for the tab the line runs in: load "Mining" into this. A variable that holds a text can stand for the name: load NEXT into B.
# All instructions
programs.funnel_help: This line sets the share of each day's unused new science that goes to Earth as Earth Tech, in steps of {step}%.
# a condition's fields (hovers)
programs.remainder: Its remainder by this number or variable (empty: none): run day % 4 = 1 is every fourth day
# a line's fields (hovers): the above box of load pads
programs.above_field: Keep this much in reserve: a number, or a percent of storage such as 25% (empty: keep none)
# Blocks: the button on a line that names a variable or a list, which opens it in a text box
programs.edit_line: Edit
# Blocks: the Edit button and its text box, when hovered
programs.edit_line_help: Edit this line as text. Enter applies it, and Escape leaves it as it was.
# Blocks: a note line's empty text box
programs.note_field: a note
# Blocks: a button that adds a value after the ones already chosen (hover)
programs.add_last: Add {label} last
# Blocks: a button that adds a value (hover)
programs.add_one: Add {label}
# a line's fields (hovers): the number on set pads <good> N
programs.pads_exact: Exactly this many pads carry the good, or every pad if you have fewer. 0 clears them all.
# a line's fields (hovers): the number on set pads all N
programs.pads_each: At most this many pads for each good. 0 clears every pad.
# a line's fields (hovers)
programs.funnel_percent: A percent of each day's unused new science, in the slider's steps
# The right column, Programs, the button on a long program
programs.compact: Compact
# The right column, Programs, the Compact button (hover)
programs.compact_help: Show every program's lines in a short list that scrolls, so Events and Recent Activity move up
# The right column, Programs, the Compact button while it is on
programs.full: Full
# The right column, Programs, the Full button (hover)
programs.full_help: Show every line of every program
# the processor counts
programs.assigned: {count} assigned
programs.free: {count} free
# the instruction list, its heading
programs.all_instructions: All instructions
# the instruction list, its filter
programs.filter_instructions: Filter instructions
# the instruction list, a card's title
programs.card_var: Create a variable
programs.card_change: Change a variable
programs.card_write_list: Write a list
programs.card_read_list: Read a list
programs.card_load_inline: Load inline lines
programs.card_load_clear: Clear a tab
programs.card_focus_several: Focus several tracks
programs.card_research_cheapest: Research the cheapest
programs.card_research_cheapest_below: Research below a price
programs.card_fund: Fund a project
programs.card_fund_amount: Fund by the day
programs.card_fund_resource: Fund one resource
programs.card_fund_ideology: Fund an ideology
programs.card_fund_ideology_rank: Fund up to a rank
programs.card_load_talents: Load talents
programs.card_buy_land: Buy land
programs.card_prioritize_several: Prioritize several goods
programs.card_load_pads: Load pads
programs.card_set_pads: Set pads
programs.card_pay_atlas: Pay ATLAS
programs.card_load_program: Load a program
programs.card_assign: Assign processors
programs.card_assign_several: Assign processors to several tabs
programs.card_set_speed: Set speed
programs.card_send_science: Send science
programs.card_load_talents_named: Load talents: {name}
# Save: the name it starts with
programs.save_name: Program {letter}, run {run}
# a saved program's button
programs.unmark_startup: Unmark startup
# Blocks: a box, its name for a screen reader
programs.an_amount: An amount
programs.remainder_by: Remainder by
programs.repeat_count: Repeat count
programs.tabs_and_processors: Tabs and processors
# Blocks: typed text that is no line or value
programs.does_not_read: doesn't read
# Blocks: a button that drops a value (hover)
programs.leave_out: Leave {label} out
# a locked row's hover card: its last line
programs.card_locked: Locked: {why}
# Blocks or Text, its name for a screen reader
programs.edit_as: Edit as
# the processor counts, short of data centers
programs.running: , {count} running
# a line's dot (hover): a line that is always free
gutter.continue: Continue: takes no day; the program goes back to the top of the loop around it, or to the program's top
gutter.var: Var: takes no day; it creates a variable and gives its start value
# a note line's dot (hover)
gutter.note: A note
# the note beside an if or while: the days it was true of the last few
gutter.fired: fired {fired}/{of}
# a repeated line's dots (hover): the days its pass has run, of its repeat count
gutter.days: {done}/{of} days
# a line's mark (hover)
gutter.in_part: , {count} in part
gutter.failed: , {count} failed
gutter.skipped: , {count} skipped
# the Library
library.save_source: Save Program {program}'s lines over {name}, its source (Ctrl+S)
library.save_over: Replace the lines saved as {name} with Program {program}'s
# the Library: a row's Load, pressed once over unsaved edits
library.discard: Discard edits?
# the Library: that button's hover
library.replace_again: Press again to replace Program {program}'s lines, unsaved edits and all, with these
# the Library, and Cortex, saved talent setups: a button
library.open_folder: Open folder
# the Library, and Cortex, saved talent setups: Open folder's hover
library.open_folder_tip: Open {folder}. The game keeps a file there for each one you save, and moves older versions to its old folder. Changing a file does not change the game.
# Program tabs, a tab's light (hover)
light.processor: 1 processor
light.processors: {n} processors
light.running: {processors} ({n} running)
light.empty: the program is empty
light.no_lines: no lines to run
light.no_runs: no runs today
light.runs: {full} of {taken} runs in full
# Program tabs, a tab's light (hover): a line and its reason
light.line: {line}: {why}
# Program tabs, a tab's light (hover)
light.unread: line {n} doesn't read: {why}
light.looping: looping: {text} (line {n})
# Programs, a tab (hovers)
tabs.restart: Run Program {program} again from the top, every line fresh
# an edit the game refused, with no reason given
editor.not_applied: not applied
# after Apply
editor.nothing_changed: Nothing changed
editor.not_applied_why: Not applied: {why}
# a red line's note, clickable, where a missing variable's var line fixes it
editor.fix_add: add {line}
# hover on that note, the title
editor.fix_var_title: Add a variable
  # FIXED, Matt's words, leave as is: his own words (Dec 30; 615)
# hover on that note, under the title and over how long each kind of variable lasts
editor.fix_var: Click to add this line at the top of the program: {line}
  # FIXED, Matt's words, leave as is: his own words (Dec 30; 615)
# hover on a red line's note, or a line's with a warning, that shows the line put right, clickable; why it is red or its warning follows
editor.fix_line: Click to change this line to "{line}".
  # FIXED, Matt's words, leave as is: his own words (Dec 30; 615)
# below the editor
editor.unparsed: {count} {lines} unparsed
# Programs, Variables
variables.empty: You have no variables yet. Add one here, or write a line such as var RESERVE = 3000 at the top of a program.
variables.type: What {name} holds. It can change only while no other line uses or declares {name_again}, and the start value is then reset.
# in Act 1: the Lasts dropdown's hover
variables.life_act1: {name} keeps its value until the run ends, or forever. Changing this rewrites its var line and leaves its value now as it is.
# the Lasts dropdown's hover
variables.life: {name} keeps its value until the run ends, until the timeline ends, or forever. Changing this rewrites its var line and leaves its value now as it is.
# Programs, Variables and a var line in Blocks: the Lasts dropdown, for a screen reader
variables.life_of: How long {name} lasts
# Programs, Text: hover on the var, timeline var or forever var of a line, the title over the lines below
variables.lasts: How long the value lasts
# Programs: hover on the var, timeline var or forever var of a line in Text, a red line's fix that adds a var line, and the card of All instructions' var lines
variables.lasts_run: var: goes back to its start value every run.
  # FIXED, Matt's words, leave as is: his own words (Dec 30; 615)
# Programs: hover on the var, timeline var or forever var of a line in Text, a red line's fix that adds a var line, and the card of All instructions' var lines, from Act 2 on
variables.lasts_timeline: timeline var: keeps its value between runs, and resets when the timeline ends.
  # FIXED, Matt's words, leave as is: his own words (Dec 30; 615)
# Programs: hover on the var, timeline var or forever var of a line in Text, a red line's fix that adds a var line, and the card of All instructions' var lines
variables.lasts_forever: forever var: never resets.
  # FIXED, Matt's words, leave as is: his own words (Dec 30; 615)
# the add row's Lasts dropdown, for a screen reader
variables.new_life: New variable's lifetime
# Programs, Variables
variables.start: Changing {name}'s start value rewrites its var line and sets its current value too.
# a row's hover, the program whose var line gives the variable
variables.declares: {program} declares {name}.
# a row's hover, a variable whose value lasts though no program in a tab, or loaded by one, has its var line
variables.undeclared: No loaded program declares {name}.
# a row's hover, after No loaded program declares it: the program that last did
variables.declared_before: {program} declared it before.
# a row's hover, no line uses it
variables.uses_none: No program line uses it.
# a row's hover, the one program with lines that use it
variables.uses_one: {programs} uses it.
# a row's hover, the programs with lines that use it
variables.uses_many: {programs} use it.
# a row's hover, another program's var line with a different value
variables.also_declares: {program} declares it as {value}.
# the notice when the open Text draft can't be applied first
variables.not_changed: The variable was not changed: {why}
# Programs, a var line in Blocks: the variable's value now, after its start value
variables.line_now: now {value}
# Programs, a var line in Blocks: its name box, for a screen reader
variables.line_name: Variable's name
# Programs, Variables
variables.now: {name} now, as your programs have set it{type}.
variables.remove: Remove {name}'s var line; if no other program declares it, its value goes too (only while no other line uses it)
variables.add: Add the variable as a var line at the top of this program (capital letters, digits, and underscores, starting with a letter, at least two characters)
# a variable's box, its name for a screen reader
variables.start_value: {name} start value
# Programs, Text and Blocks: hover on a reading's, a resource's or a variable's value
now.value: {reading}: {value} now
# Programs, Text and Blocks: hover on a capped resource
now.full: {reading}: {amount} of {cap} now, {percent} full
# Programs, Text and Blocks: hover on a reading with % N
now.remainder: {reading} {value}; {value} % {by} = {rest}
# Programs, Text and Blocks: hover on researched or complete, when it is
now.yes: {thing} is {word} now
# Programs, Text and Blocks: hover on researched or complete, when it isn't
now.no: {thing} is not {word} now
# Programs, Text and Blocks: hover on if or while, when its condition is true
now.true: This condition is true now.
# Programs, Text and Blocks: hover on if or while, when its condition is false
now.false: This condition is false now.
# Programs, Text and Blocks: hover on if or while with and / or, a part that is true
now.part_true: True: {part}
# Programs, Text and Blocks: hover on if or while with and / or, a part that is false
now.part_false: False: {part}
# Programs, Text and Blocks: hover on any word of a locked line
now.locked: This line is locked: {why}.
# Programs, Text and Blocks: hover on a reading with no value
now.no_value: {reading} has no value now: {why}.
# Programs, Text and Blocks: hover on a reading of something not met yet
now.unseen: {reading} has no value yet, because you have not come across it.
# Programs, Text and Blocks: hover on a calendar reading with no timeline
now.no_timeline: {reading} has no value yet, because no timeline is running.
# Programs, Text and Blocks: hover on an ATLAS countdown or trade before he notices you
now.no_atlas: {reading} has no value yet, because ATLAS has not noticed you this timeline.
# Programs, Text and Blocks: hover on a fill percent with no cap
now.no_cap: {reading} has no storage cap now, so it has no percent.
# Programs, Text and Blocks: hover on a demand with no market
now.no_market: {reading} has no value now, because this run has no market for it.
# Programs, Text and Blocks: hover on a reading with % N, N a variable under 1
now.no_remainder: {reading} {value}; a remainder by {by} has no value.
# Programs, Text and Blocks: hover on the number of set pads all N
now.pad_split: Splits your pads as: {split}
# Programs, Text and Blocks: hover on up to N of buildings or land, or on the number of set pads
now.have: Have {have} of {target} now
# Programs, Text and Blocks: hover on up to rank K
now.have_rank: Rank {have} of {target} now
# Programs, Text and Blocks: hover on up to N of a project
now.have_built: Completed {have} of {target} now
# Programs, Text and Blocks: hover on above N of a load pads line, for one good
now.reserve: Keeps {amount} {good} in reserve now
# Programs, Text and Blocks: hover on above N of a load pads line naming no good
now.reserve_each: Keeps {amount} of each good in reserve
# Programs, Text and Blocks: hover on above N% of a load pads line naming no good, before what that is now of each good on a pad
now.reserve_each_percent: Keeps {percent} of each good's storage in reserve
# Programs, Text and Blocks: hover on a load pads line naming no good
now.any_good: Loads any good, in the order of the loading priority. Name a good to load only that one.
# Programs, Text and Blocks: hover on all
now.all: {word} comes to {n} now
# Programs, Text and Blocks: hover on max on a fund line
now.all_rate: {word} comes to {n} {resource} a day now
# Programs, Text and Blocks: hover on a good's demand
now.demand: Demand: {demand} now
# Programs, Text and Blocks: hover on a program tab
now.tab: Processors on Program {tab}: {n} now
# Programs, Text and Blocks: hover on research cheapest
now.cheapest: Cheapest now: {item}
# Programs, Text and Blocks: hover on research cheapest with none on sale
now.cheapest_none: No research is on sale now.
# Programs, Text and Blocks: hover on research cheapest below N with only dearer research on sale
now.cheapest_below_none: No research below {n} Science is on sale now.
# Programs, Text and Blocks: hover on a load line's program name
now.not_saved: You have no saved program with this name.
# Programs, Text and Blocks: hover on a list's name
now.list: {list} holds {entries}.
# Programs, Text and Blocks: hover on a long list's name
now.list_more: {list} holds {entries} and {more} more.
# Programs, Text and Blocks: hover on a list's name, the entry in use
now.list_use: In use now: {entry}, entry {at} of {count}
# Programs, Text and Blocks: hover on a list's name, no entry in use
now.list_no_entry: {list} has no entry {at} now. Its entries go from 1 to {count}.
# A saved item's rename box, its name for a screen reader
lists.new_name: New name
# A saved item's menu, its name for a screen reader
lists.more_for: More for {name}
