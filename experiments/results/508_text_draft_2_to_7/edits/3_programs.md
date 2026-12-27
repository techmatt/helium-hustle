# Programs: instruction hovers
[panels .text]
@ programs.if_help programs.while_help | If and While
- The line ends in a colon, which the game adds for you.
+
= Rule 18: the player sees the game do it
@ programs.load_program_help programs.load_inline_help | The two load lines
- In place of a letter you can write "this", which means the tab the line runs in
+ Write "this" for the tab the line runs in
= Wordy
@ programs.assign_processors_help | Assign Processors
- A tab runs its line of the day once for each processor it has. In place of a letter you can write "this", which means the tab the line runs in: assign processors this 2.
+ Write "this" for the tab the line runs in: assign processors this 2.
= Rule 18: the Processors help card says the first part
@ programs.until_done_help | Until done
- every line is done: *
+ every line is done. A line with an up to is done once it reaches its number or rank, a fund line once its project is complete (or its one cost is paid), a buy line once it runs or its resource is full, and any other line once it runs.
- the block never ends: that is yours to fix. A break line in the block leaves it early, and a continue line starts a new pass.
+ the block never ends.
= Rules 6 and 18: one sentence of 80 words; Break and Continue have their own hovers
@ programs.continue_help | Continue
- A while checks its comparison again first, and the program moves on if it is no longer true. An until done starts a new pass, even if every line so far was done.
+
= Rule 18
@ programs.break_help | Break
- To pause the game instead, use breakpoint.
+
= Rule 18
@ programs.breakpoint_help | Breakpoint
- It takes no day, so the program runs as it would without it; resume and it carries on past. A breakpoint can also go in the braces of a load line.
+ It takes no day.
= Rule 18; the load line's hover says a breakpoint can go in its braces
@ programs.focus_help | Focus
+ This line ticks the Earth Tech tracks it names and unticks the rest: focus industry, society. The Earth Tech you direct goes to the ticked tracks, and so does the Focus share of what Earth's scientists make on their own.
= Rule 15: "This line…", as the others; the comma note is in the example
@ programs.research_help | Research
- as your click on the item's card on the Research panel does
+ as a click on its Research card does
- The line fails while you can't pay for the item, and the line is done once you have researched the item.
+ The line fails while you can't pay for the item, and is done once you have it.
= Wordy
@ programs.fund_help | Fund
- That line is done once N are complete this timeline, and the project's funding stops with the last one, even funding you set before the line ran.
+ That line is done, and the funding stops, once N are complete this timeline.
- A rate of 0 stops the funding, and that line is done as soon as it runs.
+ A rate of 0 stops the funding.
= Rule 18
@ programs.fund_resource_help | Fund, one cost
- If that other line has an up to N, this cost's funding still stops with the last one, and this line does not start it again.
+
- That line is done once N are complete this timeline, and this cost's funding stops with the last one. A rate of 0 stops that cost's funding, and that line is done as soon as it runs.
+ That line is done, and this cost's funding stops, once N are complete this timeline. A rate of 0 stops that cost's funding.
= Rule 18
@ programs.pay_atlas_help | Pay ATLAS
- A variable above 100 counts as 100.
+
= Rule 18
@ programs.lookup_help | Look up a list's entry
- The counting starts at 1, and a number with a fraction is rounded down.
+ The counting starts at 1.
= Rule 18
@ programs.set_pads_help | Set Pads
- The line takes empty pads first, then returning pads, then loaded ones, whose cargo goes back to your stockpile. It is done once N pads carry the good, and fails while you own fewer than N pads or a quest keeps the good off them.
+ Cargo on a pad it switches goes back to your stockpile. The line is done once N pads carry the good, and fails while you own fewer than N pads.
= Rules 18 and 19: the order, and an exception
@ programs.funnel_help | Send Science
- The Earth Tech funnel: this share of science income goes to Earth, 1:1, in steps of {step}%.
+ This line sends this share of your science income to Earth as Earth Tech, in steps of {step}%.
= Rule 15: a fragment; "1:1" is jargon
@ programs.funnel_percent | Send Science, its number's hover
+ A percent of your science income, in the slider's steps
= Rule 18: "funnel" is jargon
@ programs.load_setup_help | Load Talents, one setup
+ This line loads this saved talent setup, as the Cortex's Load button does. Each new talent point then goes to the first entry your build can take.
= Rule 15, and its second half was unclear
# Programs: the editor, Library and Variables
@ gutter.else gutter.continue gutter.break gutter.breakpoint gutter.list | A free line's dot, hovers
- : free;
+ : takes no day;
= "Free" is jargon; the instruction hovers say "takes no day"
@ gutter.else_if | Else if's dot, hover
- checked, for the day, only when every branch above it was false; otherwise free
+ takes a day only when every branch above it was false
= Unclear
@ library.save | Save to Library, hover
- to the library (kept across retirements)
+ to the Library
= Rule 22: the empty Library says it stays
@ programs.centers_short | A program's "N running", hover
+ Your Data Centers are short of upkeep, so not every processor here runs.
= Unclear
@ programs.run_count | A run line's number, hover
+ This many run, or every one you own if that is fewer. 0 stops them all, and all runs every one.
= Rule 15: a fragment, and unclear
@ variables.empty | Variables, none yet
- None yet. Add one here
+ You have no variables yet. Add one here
= Rule 15
