# Programs

[panels .text]
@ programs.until_done_help | All instructions, until done
- A line with an up to is done once it reaches its number or rank, a fund line once its project is complete (or its one cost is paid), a buy line once it runs or its resource is full, a research cheapest line once nothing is left on sale for it to buy, a load pads or launch pads line every time, and any other line once it runs.
+ A line with an up to is done once it reaches its number or rank. A fund line is done once its project is complete, or its one cost is paid. A buy line is done once it runs or its resource is full, and a research cheapest line once nothing is left on sale for it to buy. A load pads or launch pads line always counts as done, and any other line is done once it runs.
= Rule 11: one sentence held six cases
@ programs.load_inline_help | All instructions, load { … } into a tab
- They can be commands, verbs, and breakpoint,
+ They can be commands, breakpoint, and other instructions such as build,
= Rule 18: "verbs" is our word
@ programs.overclock_help | All instructions, overclock
- output, overclock factories raises
+ output, and overclock factories raises
= Two sentences ran together
@ programs.remainder | A condition's % box, hover
+ The condition uses what is left after dividing by this number or variable: run day % 4 = 1 is true every fourth day. Leave it empty to use the value itself.
= Rule 15: a fragment
@ programs.above_field | The above box of load pads, hover
- such as 25% (empty: keep none)
+ such as 25%. Leave it empty to keep none.
= Rule 15
@ programs.pads_each | The number on set pads all N, hover
- At most this many pads for each good.
+ Each good gets at most this many pads.
= Rule 15: no verb
@ programs.funnel_percent | The percent on send science, hover
+ This percent of each day's unused new science goes to Earth as Earth Tech, in the slider's steps.
= Rule 15: no verb
@ now.reserve now.reserve_each now.reserve_each_percent | The above box of load pads, hover, what it means now
- Keeps
+ This line keeps
= Rule 15: no subject
@ now.any_good | load pads with no good named, hover
- Loads any good
+ This line loads any good
= Rule 15: no subject
@ now.pad_split | The number on set pads all N, hover, what it does now
- Splits your pads as:
+ This line splits your pads as:
= Rule 15: no subject
@ line.processors_shared | Why an assign processors line fell short
+ too few processors are free for every tab it names, so the tabs it names first get theirs first
= Rule 18: it read as a formula
@ library.open_folder_tip | Library, Open folder, hover
- moves older versions to its old folder.
+ moves older versions into a folder there named old.
= Rule 9: "its old folder" read as a folder that is old
@ editor.not_applied_why | Text, after Apply
+ The program was not applied: {why}
= Rule 15 (523's table)
@ editor.not_applied | The same, when the game gave no reason; it follows the line above
+ the game refused it
= It would read "not applied: not applied" (523's table)
@ editor.unparsed | Under the text editor
+ {count} {lines} can't be read
= Rule 18: "unparsed" is our word

# Programs, Variables

@ variables.type | A variable's type, hover
+ This is the kind of value {name} holds. You can change it only while no other line uses or declares {name_again}, and changing it resets the start value.
= Rule 15: a fragment opening "What…"
@ variables.remove | A variable's Remove button, hover
+ Remove {name}'s var line. You can do this only while no other line uses it, and the value goes too if no other program declares it.
= Rule 15: a condition hung at the end in brackets
@ variables.add | The add row's button, hover
- at the top of this program (capital letters, digits, and underscores, starting with a letter, at least two characters)
+ at the top of this program. Its name takes capital letters, digits, and underscores, starts with a letter, and has at least two characters.
= Rule 15
@ programs.var_help | All instructions, var
- To count your runs, put COUNT = COUNT + 1 under if run day = 0, as your startup program's first instruction.
? Rule 22: Act 1's version of this card has the same words without this sentence, never both on screen. You accepted that for the list lookup's card (580). The same here?
