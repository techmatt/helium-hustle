# Commands
[commands .description]
@ load_pads | Load Pads, card
- A pad returning from a launch takes nothing until it is back.
+
= Rule 22: Launch Pads' card says it
@ launch_pads | Launch Pads, card
- A launched pad is returning for a while: it neither loads nor launches until it is back.
+ A launched pad can't load or launch again until it returns.
= Wordy
@ overclock_mining overclock_factories | Overclock Mining and Overclock Factories, cards
- , up to +50% (+100% with Overclock Boost)
? Rule 19: a cap. Kept because no other line shows it before Overclock Boost.
[panels .text]
@ commands.intro | Commands, header
- A program runs one step a day, once for each processor on it.
+
= Rule 18: one short sentence; an empty program and the Processors card both say it
@ commands.logic_hint_early | Commands, the line under the header
- Buy Land, verb lines and other instructions
+ Buy Land and other instructions
= Rule 18: "verb lines" is jargon
# Research
[research .description]
@ ice_extractor_tuning | Ice Extractors +25%, card
+
= Rules 13 and 20: the card shows only once you have the upgrade, and prints the effect
@ momentum_tether | Momentum Tether, card
+
= The same
@ rapid_cycling | Rapid Cycling, card
+
= The same
# Projects
[projects]
@ earth_grid_expansion.description | Earth Grid Expansion, card
- , at a significant cost
+
= Rule 13: the card prints the cost
[panels .text]
@ projects.scope_ships | The note under the Ships heading
- Ships and progress last until the timeline ends; funding rates reset each run.
+ Ships and progress last until the timeline ends.
= Rule 22: the header says funding rates reset
@ projects.excess_hint | Send excess production, hover
- A project still takes no more a day than its limit, and no stock drops below its cap. Credits and science have no cap, so they come only from the rates you set.
+
= Rules 18 and 19: limits and exceptions
@ projects.from_excess_help | A card's "+N/day from excess", hover
+ On the last day, this project took production that a full store would have lost.
= Rule 15: a fragment
# Buildings and resources
@ resource_help.processors | Processors, help card
- More processors repeat a line; they never make a program read faster.
+
= Rule 18: repeats the sentence before it
@ resource_help.science | Science, help card
- A bonus to your science gain applies to all the science you make, but never to science you buy.
? Rule 19: an exception. Kept because it changes what Buy Science is worth.
@ resources.talent_points | Insight bar, hover
- The next comes at {more} more Insight than the last; spending a point costs no Insight.
+ Spending a point costs no Insight.
= Rule 18: a formula; the bar shows the Insight still to go
@ resources.click resources.row | A resource's row, two hovers
- for where it comes from and goes
+ to see where it comes from and where it goes
= Awkward
@ resources.breakdown_empty | A resource's breakdown, empty
- this resource the last day
+ this resource on the last day
= Grammar
@ resources.short | A resource's breakdown, short
- Short: {unmet} a day of demand goes unmet
+ Short by {unmet} a day
= "Demand" is the markets' word
@ resources.over_cap | A price above your storage cap, hover
- , so it needs more storage, not waiting
+ . Build more storage
= Plainer
@ buildings.sell_one | Sell 1, hover
+ Sell one. You get back its land and half the average price you paid; a free copy pays nothing.
= Rule 15; "half its average price paid" is awkward
@ buildings.sell_all_but | Sell All, hover while the last one must stay
- (refunds their land and half their average price paid; free copies, nothing)
+
= Rule 22: the question that follows says it
@ buildings.sell_every | Sell All, hover
- (refunds their land and half their average price paid; free copies, nothing)
+
= The same
@ buildings.sell_confirm | Sell All, the question
- Bought copies refund their land and half their average price paid; free copies (starting or granted), nothing.
+ You get back the land and half the average price you paid; free copies pay nothing.
= Awkward
@ status.calendar | The date in the bottom bar, hover
+ Each day you play moves the calendar one day. Each retirement moves it years.
= Unclear
# Launch Pads
@ launch_pads.paused | Pause loading, hover
+ Load Pads and Launch Pads skip a paused pad. Its Launch button still works.
= Unclear
@ dots.pads_short | A dot: full pads short of fuel
- full, need propellant or energy to launch
+ full, short of propellant or energy
= Grammar with one pad
@ dots.pad_no_cargo | A dot: a pad with no cargo
- has No cargo: pick one
+ has no cargo: pick one
= Capital
@ dots.talent | A dot: a talent point
+ You have a talent point to spend
= Rule 15: wordy
