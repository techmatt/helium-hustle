# Text drafts

123 changes to accept or refuse by number; nothing here is in the game. Only the sentences that change
are shown. Rule numbers are those of docs/text-rules.md.

## Commands

| # | Where | Old | New | Why |
| ---: | --- | --- | --- | --- |
| 1 | Load Pads, card | A pad returning from a launch takes nothing until it is back. | (cut) | Rule 22: Launch Pads' card says it |
| 2 | Launch Pads, card | A launched pad is returning for a while: it neither loads nor launches until it is back. | A launched pad can't load or launch again until it returns. | Wordy |
| 3 | Commands, header | A program runs one step a day, once for each processor on it. | (cut) | Rule 18: one short sentence; an empty program and the Processors card both say it |
| 4 | Commands, the line under the header | Use Programs to add Buy Land, verb lines and other instructions. | Use Programs to add Buy Land and other instructions. | Rule 18: "verb lines" is jargon |

## Research

| # | Where | Old | New | Why |
| ---: | --- | --- | --- | --- |
| 5 | Ice Extractors +25%, card | Earth's scientists share this research once you pick its Earth Tech upgrade. | (cut) | Rules 13 and 20: the card shows only once you have the upgrade, and prints the effect |
| 6 | Momentum Tether, card | Earth's scientists share this research once they reach its Earth Tech upgrade. | (cut) | The same |
| 7 | Rapid Cycling, card | Earth's scientists share this research once they reach its Earth Tech upgrade. | (cut) | The same |

## Projects

| # | Where | Old | New | Why |
| ---: | --- | --- | --- | --- |
| 8 | Earth Grid Expansion, card | Engineers on Earth extend the orbital power grid to reach the Moon, at a significant cost. | Engineers on Earth extend the orbital power grid to reach the Moon. | Rule 13: the card prints the cost |
| 9 | The note under the Ships heading | Ships and progress last until the timeline ends; funding rates reset each run. | Ships and progress last until the timeline ends. | Rule 22: the header says funding rates reset |
| 10 | Send excess production, hover | A project still takes no more a day than its limit, and no stock drops below its cap. Credits and science have no cap, so they come only from the rates you set. | (cut) | Rules 18 and 19: limits and exceptions |
| 11 | A card's "+N/day from excess", hover | Excess production that would have been lost at the cap, added on the last day | On the last day, this project took production that a full store would have lost. | Rule 15: a fragment |

## Buildings and resources

| # | Where | Old | New | Why |
| ---: | --- | --- | --- | --- |
| 12 | Processors, help card | More processors repeat a line; they never make a program read faster. | (cut) | Rule 18: repeats the sentence before it |
| 13 | Insight bar, hover | The next comes at {more} more Insight than the last; spending a point costs no Insight. | Spending a point costs no Insight. | Rule 18: a formula; the bar shows the Insight still to go |
| 14 | A resource's row, two hovers (2 lines alike: `panels:resources.click.text`, `panels:resources.row.text`) | Click for where it comes from and goes. | Click to see where it comes from and where it goes. | Awkward |
| 15 | A resource's breakdown, empty | Nothing changed this resource the last day. | Nothing changed this resource on the last day. | Grammar |
| 16 | A resource's breakdown, short | Short: {unmet} a day of demand goes unmet; the stock changes {change} | Short by {unmet} a day; the stock changes {change} | "Demand" is the markets' word |
| 17 | A price above your storage cap, hover | Over the cap: {resource} storage holds at most {cap}, so it needs more storage, not waiting | Over the cap: {resource} storage holds at most {cap}. Build more storage | Plainer |
| 18 | Sell 1, hover | Sell one (refunds its land and half its average price paid; a free copy, nothing) | Sell one. You get back its land and half the average price you paid; a free copy pays nothing. | Rule 15; "half its average price paid" is awkward |
| 19 | Sell All, hover while the last one must stay | Sell all but your last {name} (refunds their land and half their average price paid; free copies, nothing) | Sell all but your last {name} | Rule 22: the question that follows says it |
| 20 | Sell All, hover | Sell every one (refunds their land and half their average price paid; free copies, nothing) | Sell every one | The same |
| 21 | Sell All, the question | Bought copies refund their land and half their average price paid; free copies (starting or granted), nothing. | You get back the land and half the average price you paid; free copies pay nothing. | Awkward |
| 22 | The date in the bottom bar, hover | The calendar: a day is a day; a retirement costs years | Each day you play moves the calendar one day. Each retirement moves it years. | Unclear |

## Launch Pads

| # | Where | Old | New | Why |
| ---: | --- | --- | --- | --- |
| 23 | Pause loading, hover | A paused pad neither loads nor launches through Launch Pads; Launch still works | Load Pads and Launch Pads skip a paused pad. Its Launch button still works. | Unclear |
| 24 | A dot: full pads short of fuel | {pads} pad{s} full, need propellant or energy to launch | {pads} pad{s} full, short of propellant or energy | Grammar with one pad |
| 25 | A dot: a pad with no cargo | A pad has No cargo: pick one | A pad has no cargo: pick one | Capital |
| 26 | A dot: a talent point | A talent point to spend: an open talent could take it | You have a talent point to spend | Rule 15: wordy |

## Programs: instruction hovers

| # | Where | Old | New | Why |
| ---: | --- | --- | --- | --- |
| 27 | If and While (2 lines alike: `panels:programs.if_help.text`, `panels:programs.while_help.text`) | The line ends in a colon, which the game adds for you. | (cut) | Rule 18: the player sees the game do it |
| 28 | The two load lines (2 lines alike: `panels:programs.load_program_help.text`, `panels:programs.load_inline_help.text`) | In place of a letter you can write "this", which means the tab the line runs in: load "Mining" into this. | Write "this" for the tab the line runs in: load "Mining" into this. | Wordy |
| 29 | Assign Processors | A tab runs its line of the day once for each processor it has. In place of a letter you can write "this", which means the tab the line runs in: assign processors this 2. | Write "this" for the tab the line runs in: assign processors this 2. | Rule 18: the Processors help card says the first part |
| 30 | Until done | This line runs the lines under it again and again, and stops after a pass where every line is done: an up to N line once you own N (for pads, once N carry the good), an up to rank K line once that rank is held, a fund line once its project is complete (for one you can build again, such as a ship, once the first is complete, or once N are with up to N; for a fund line that names one resource, once that cost is fully paid, or once N are complete with up to N), a buy line once it runs or its resource is full, any other line once it runs. … If a line can never be done, the block never ends: that is yours to fix. A break line in the block leaves it early, and a continue line starts a new pass. | This line runs the lines under it again and again, and stops after a pass where every line is done. A line with an up to is done once it reaches its number or rank, a fund line once its project is complete (or its one cost is paid), a buy line once it runs or its resource is full, and any other line once it runs. … If a line can never be done, the block never ends. | Rules 6 and 18: one sentence of 80 words; Break and Continue have their own hovers |
| 31 | Continue | A while checks its comparison again first, and the program moves on if it is no longer true. An until done starts a new pass, even if every line so far was done. | (cut) | Rule 18 |
| 32 | Break | To pause the game instead, use breakpoint. | (cut) | Rule 18 |
| 33 | Breakpoint | It takes no day, so the program runs as it would without it; resume and it carries on past. A breakpoint can also go in the braces of a load line. | It takes no day. | Rule 18; the load line's hover says a breakpoint can go in its braces |
| 34 | Focus | Choose which Earth Tech tracks the Earth Tech you direct goes to; every other track is unticked. The ticked tracks also take the Focus share of the Earth Tech that Earth's scientists make on their own. Name several with commas: focus industry, society. | This line ticks the Earth Tech tracks it names and unticks the rest: focus industry, society. The Earth Tech you direct goes to the ticked tracks, and so does the Focus share of what Earth's scientists make on their own. | Rule 15: "This line…", as the others; the comma note is in the example |
| 35 | Research | This line buys a research item, as your click on the item's card on the Research panel does: research basic blueprints. The line fails while you can't pay for the item, and the line is done once you have researched the item. | This line buys a research item, as a click on its Research card does: research basic blueprints. The line fails while you can't pay for the item, and is done once you have it. | Wordy |
| 36 | Fund | That line is done once N are complete this timeline, and the project's funding stops with the last one, even funding you set before the line ran. … A rate of 0 stops the funding, and that line is done as soon as it runs. | That line is done, and the funding stops, once N are complete this timeline. … A rate of 0 stops the funding. | Rule 18 |
| 37 | Fund, one cost | If that other line has an up to N, this cost's funding still stops with the last one, and this line does not start it again. … That line is done once N are complete this timeline, and this cost's funding stops with the last one. A rate of 0 stops that cost's funding, and that line is done as soon as it runs. | That line is done, and this cost's funding stops, once N are complete this timeline. A rate of 0 stops that cost's funding. | Rule 18 |
| 38 | Pay ATLAS | A variable above 100 counts as 100. | (cut) | Rule 18 |
| 39 | Look up a list's entry | The counting starts at 1, and a number with a fraction is rounded down. | The counting starts at 1. | Rule 18 |
| 40 | Set Pads | The line takes empty pads first, then returning pads, then loaded ones, whose cargo goes back to your stockpile. It is done once N pads carry the good, and fails while you own fewer than N pads or a quest keeps the good off them. | Cargo on a pad it switches goes back to your stockpile. The line is done once N pads carry the good, and fails while you own fewer than N pads. | Rules 18 and 19: the order, and an exception |
| 41 | Send Science | The Earth Tech funnel: this share of science income goes to Earth, 1:1, in steps of {step}%. | This line sends this share of your science income to Earth as Earth Tech, in steps of {step}%. | Rule 15: a fragment; "1:1" is jargon |
| 42 | Send Science, its number's hover | A percent of science income, in the funnel slider's steps | A percent of your science income, in the slider's steps | Rule 18: "funnel" is jargon |
| 43 | Load Talents, one setup | Loads this saved talent setup, as the Cortex's Load button does: a free respec into it. Its list becomes the plan, and each new point goes to its first entry the build can take. | This line loads this saved talent setup, as the Cortex's Load button does. Each new talent point then goes to the first entry your build can take. | Rule 15, and its second half was unclear |

## Programs: the editor, Library and Variables

| # | Where | Old | New | Why |
| ---: | --- | --- | --- | --- |
| 44 | A free line's dot, hovers (5 lines alike: `panels:gutter.else.text`, `panels:gutter.continue.text`, `panels:gutter.break.text`, `panels:gutter.breakpoint.text`, `panels:gutter.list.text`) | Else: free; its if decides which body runs | Else: takes no day; its if decides which body runs | "Free" is jargon; the instruction hovers say "takes no day" |
| 45 | Else if's dot, hover | Else if: checked, for the day, only when every branch above it was false; otherwise free | Else if: takes a day only when every branch above it was false | Unclear |
| 46 | Save to Library, hover | Save Program {program} to the library (kept across retirements) | Save Program {program} to the Library | Rule 22: the empty Library says it stays |
| 47 | A program's "N running", hover | Data Centers short of upkeep: the rest wait until it is paid | Your Data Centers are short of upkeep, so not every processor here runs. | Unclear |
| 48 | A run line's number, hover | How many run: exactly this many, or all owned when more (0 stops them), or all | This many run, or every one you own if that is fewer. 0 stops them all, and all runs every one. | Rule 15: a fragment, and unclear |
| 49 | Variables, none yet | None yet. | You have no variables yet. | Rule 15 |

## Research and project cards that repeat an Earth Tech card

| # | Where | Old | New | Why |
| ---: | --- | --- | --- | --- |
| 50 | Dream relief +50%, research card | Dream relieves 50% more boredom and costs twice the Helium-3. | (cut) | Rule 13: the card prints both effects |
| 51 | Swarm Jammer, project card | Quinn's group builds a device that feeds the swarm's scouts noise. | Quinn's group builds the jammer and turns it on the swarm's scouts. | Rule 22: its Earth Tech card says what the device does |

## Earth Tech

| # | Where | Old | New | Why |
| ---: | --- | --- | --- | --- |
| 52 | Dream relief +50%, upgrade card | Dream relieves 50% more boredom and costs twice the Helium-3. | (cut) | **Fact.** The upgrade only opens the research; the effect is the research's |
| 53 | The Axiom upgrades, cards (5 lines alike: `earth_tech:industry_axiom.description`, `earth_tech:space_axiom.description`, `earth_tech:society_axiom.description`, `earth_tech:fringe_axiom_1.description`, `earth_tech:fringe_axiom_2.description`) | The Axiom lasts until the timeline ends. | (cut) | Rule 18: every upgrade lasts until the timeline ends |
| 54 | AEGIS, upgrade card | As this track's capstone, Earth's yards plan humanity's one supership, worth several Dreadnoughts in the battle. | Earth's yards plan humanity's one supership, worth several Dreadnoughts in the battle. | Rule 18 |
| 55 | Aerospace, track card | This track's upgrades cover warship types and ship tech (the combat track), cargo and what a launch pays. | This track's upgrades cover warship types, ship tech, cargo and what a launch pays. | Rule 18: a design note |
| 56 | Fringe, track card | The Fringe track grows only from Focus, the Earth Tech you direct to it and the Fringe Institute project. | (cut) | Rule 22: the same card's next line says it |
| 57 | By track, the line above the table | Each track gains this much Earth Tech a day from each source, as things stand for the next day. | Each track gains this much Earth Tech a day from each source. | Wordy |
| 58 | A track's card, its effect | Each node reached: {effect} | Each upgrade reached: {effect} | Rule 18: "node" is jargon |
| 59 | Directed by you, the multiplier's hover | What you direct (Focus, the funnel and your Proving Grounds) counts {mult}: +{per_rank} per positive Rationalist rank, and a Cortex Theorem's part per positive rank on any faction. The rates shown here include it; the rest of Earth's own research and a track's own project are not multiplied. | What you direct (Focus, the science you send and your Proving Grounds) counts {mult}: +{per_rank} per positive Rationalist rank, and a Cortex Theorem's part per positive rank on any faction. The rates shown here include it. | Rules 18 and 19: "the funnel" is jargon, and exceptions |
| 60 | A Focus line with one track, hover | Ticks {name} and unticks every other track: all the Earth Tech you direct goes to it. | This line ticks {name} and unticks every other track, so all the Earth Tech you direct goes to it. | Rule 15 |
| 61 | Directed by you, the Focus line | of Earth’s own research goes to the tracks you tick. | of Earth's own research goes to the tracks you tick. | The one curly apostrophe in the panels |

## Ideologies

| # | Where | Old | New | Why |
| ---: | --- | --- | --- | --- |
| 62 | A faction's ×m, hover | This is the faction's modifier now: its tagged buildings cost ÷ this, and its boredom tool works × this. | This is the faction's modifier now. It divides the prices of the buildings and research tagged with the faction, and multiplies what its boredom tool does. | **Fact.** It divides research prices too; and "÷ this" was hard to read |

## Adversaries

| # | Where | Old | New | Why |
| ---: | --- | --- | --- | --- |
| 63 | The swarm's card, when its scouts come | In flights on the calendar, from {year} until the arrival. | They come in flights from {year} until the arrival. | Rule 15: a fragment |
| 64 | The swarm's card, what you can do | Earth's warships hunt them on their own (see {space}). | Earth's warships hunt the scouts on their own (see {space}). | Rule 9: "them" could be the warships |
| 65 | Alert level, help card | Each Nationalist rank raises it too, but only while you are playing a run. | Each Nationalist rank raises it too. | Rule 19: an exception; the alert bar's own hover says it |
| 66 | ATLAS's card, first line | A rival mining AI driven purely to maximize returns. | ATLAS is a rival mining AI, driven purely to maximize returns. | Rule 15: a fragment |

## Space and the battle

| # | Where | Old | New | Why |
| ---: | --- | --- | --- | --- |
| 67 | The alert level's card, at 0 | Earth isn't worried yet: its alert level hasn't started. | No one on Earth is worried yet: the alert level hasn't started. | Rules 8 and 9 |
| 68 | The alert bar, at 0 | Alert not started: Earth isn't worried yet | Alert not started: no one on Earth is worried yet | Rule 8 |
| 69 | The arrival's card | Earth falls if its fleet is wiped out, or if a wave is still undecided at the battle's time limit. | Earth falls if Earth's fleet is wiped out, or if a wave is still undecided at the battle's time limit. | Rule 9 |
| 70 | The shipyards' card, what they build | Earth builds: {ships} (Earth Tech opens more types); each new ship is drawn from them, cheap ones more often. | Earth's yards build these types, the cheap ones more often: {ships}. Earth Tech opens more. | Rule 8; plainer |
| 71 | The shipyards' card, the next keel | Next keel: {ship}, laid once the unspent points (now {points}) cover its first day's draw of {per_day}, after the ships already building take theirs. | Next keel: {ship}, laid once the unspent points (now {points}) cover its first day's draw of {per_day}. | Rule 18 |
| 72 | Strength, hover | Strength is an estimate: each ship's √(hull × fire) times its type's measured worth (which folds in counters, reach and pairs), summed at its side's multiplier; a wave's is times its threat. Our ships count at the hull they have now (damage carries between waves); the next wave's grows with intel. | Strength is an estimate from each ship's hull, fire and type. Our ships count at the hull they have now; the next wave's strength grows with the swarm's intel. | Rule 18: a formula |
| 73 | The fleet's strength, hover | An estimate: each ship's hull and fire, at the hull it has now, times its type's measured worth | An estimate from each ship's type, its fire and the hull it has now | Rule 18: a formula |
| 74 | A lost battle's table, a row's label | Wave strength (threat) | Wave strength | Rule 18: jargon |
| 75 | Why a wave was lost: intel | Intel's reinforcements: {count} extra {units} the scouts' intel brought. | Intel's reinforcements: the scouts' intel brought {count} extra {units}. | Awkward |
| 76 | Why a wave was lost: against the estimate | Ahead on the estimate, yet lost: the odds left that chance, and a mix's counters and reach can swing a fight past the average worth the estimate gives each type. | You were ahead on the estimate and still lost: it is an average, and some mixes of ships do better or worse than it says. | Unclear |

## Cortex: what a talent does

| # | Where | Old | New | Why |
| ---: | --- | --- | --- | --- |
| 77 | A Serenity talent | ATLAS is appeased by 25% less Insight | ATLAS asks for 25% less Insight | Plainer verb |
| 78 | A Vigilance talent | Enemy intel grows 10% slower | The swarm's intel grows 10% slower | Rule 11: its name everywhere else |
| 79 | A Logistics talent | Shipyard output +5% (warships) | Shipyard output +5% | Rule 18: no other shipyard line says it |
| 80 | The Logistics-Logic bridge | Data Centers cost 25% less (the building price only, never land) | Data Centers cost 25% less | Rule 19 |

## Cortex: the panel

| # | Where | Old | New | Why |
| ---: | --- | --- | --- | --- |
| 81 | Below the tree, planner mode | Each number is the order in which the talent was placed. … A setup larger than your talent points loads in its saved order and stops when the points run out. Each point you earn later takes the next talent. | (cut) | Rules 18 and 22: the Save button's hover says the rest |
| 82 | The Insight figure, hover | Insight is kept across retirements and resets when a timeline ends; the next timeline starts with a share of the Insight record (boosted by its timeline's waves won) | You keep Insight when you retire, and lose it when the timeline ends. The next timeline starts with a share of your Insight record. | Wordy, and rule 19 |
| 83 | The next talent point, hover | The next talent point comes at {more} more Insight than the last: points come from Insight held, so spending one costs no Insight | Points come from the Insight you hold, and spending one costs no Insight. | Rule 18: a formula |
| 84 | The line over the tree while paused | Try and undo them freely; nothing takes effect and nothing is granted until you resume. | Nothing takes effect until you resume. | Wordy |
| 85 | The line over the tree, with a removal waiting | Removals keep working until your next retirement and their points return only then; {when}. Re-adding a talent being removed cancels its removal. | A talent you remove keeps working until your next retirement, and its point comes back then; {when}. Adding it again cancels the removal. | Unclear |
| 86 | Axioms from Earth Tech, hover | Earth Tech's Axiom nodes give these while held; they go with the timeline. | Earth Tech's Axiom upgrades give you these until the timeline ends. | Awkward |
| 87 | A saved setup's Load button, hover | A free respec into this setup: its talents are taken in their saved order with the points you have, then each new point goes to the next it can take; a removal waits for your next retirement | Load this setup as your plan, with a free respec. The points you have take its talents in their saved order, and each new point takes the next one it can. A removal waits for your next retirement. | Rule 15: a button's text starts with a verb |
| 88 | No saved setups | No talent setups saved yet. | You have no saved talent setups yet. | Rule 15 |

## Achievements

| # | Where | Old | New | Why |
| ---: | --- | --- | --- | --- |
| 89 | Two Minds | Reach rank 5 on two ideology axes in one run. | Reach rank 5 in two ideologies in one run. | Rule 18: jargon, as in 1.6's goal |
| 90 | Quick Study | Complete 5 research by day 200 of a run. | Complete 5 research items by day 200 of a run. | Grammar |
| 91 | Lean Fleet | Win wave 3 with a fleet that cost at most 320,000 ship points as it met wave 1. | Win wave 3 with a fleet worth at most 320,000 ship points when it met wave 1. | Awkward |
| 92 | Achievements, the rule under the header | A row pays its reward with at most {missing} missing; one achievement alone gives nothing. Each is earned once, from Act 2 on, in any run, and kept permanently. | A row pays its reward with at most {missing} missing. Each is earned once and kept for good. | Rule 18 |

## Timeline and retirement

| # | Where | Old | New | Why |
| ---: | --- | --- | --- | --- |
| 93 | Run summary, the end of Act 1 | With the telescope finished, Selene retired you and shelved the base. | With the telescope finished, Selene retired you and handed the base to another AI. | **Fact.** The end-of-act scene gives the base to a more conventional AI |
| 94 | Retirement, header | Retire to start a new run, which resets most of your research and buildings. | Retire to start a new run, which resets your buildings and most of your research. | **Fact.** All the buildings go; some research stays |
| 95 | Timeline summary, a row's label | Earth Tech control | Earth Tech Focus | **Fact.** The game calls this Focus everywhere else |
| 96 | What passes down, the Earth Tech record | Your Earth Tech record is {record}: Earth Tech control starts at {share} in every new timeline. | Your Earth Tech record is {record}: Focus starts at {share} in every new timeline. | **Fact.** The same |
| 97 | Retirement, the Earth Tech record | control starts at {share} | Focus starts at {share} | **Fact.** The same |
| 98 | What passes down, an ideology's record | Your {axis} record is {record}: funding another axis takes {factor} as much from {axis_again}. | Your {axis} record is {record}: funding another ideology takes {factor} as much from {axis_again}. | Rule 18: jargon |
| 99 | Timeline summary, an ideology's row | {axis} taken when funding another axis | {axis} taken when funding another ideology | The same |
| 100 | Timeline summary, the fleet's hover | An estimate (258): each warship's hull and fire, times its type's measured worth | An estimate from each warship's type, hull and fire | It shows an item number, "(258)"; and rule 18, a formula |
| 101 | What passes down, under the list | Achievements, saved programs and loadouts, program variables, saved talent setups, forever projects, the story so far and the timeline records pass back with you. So does kept research. Everything else, the calendar, the rest of research and Earth Tech, ideology, adversaries and global projects included, starts again. | Achievements, saved programs, program variables, saved talent setups, forever projects, kept research, the story so far and the timeline records pass back with you. Everything else starts again. | Rules 18 and 19: "loadouts" are the saved programs, and the second list is everything else |
| 102 | Stats, Boredom | Past the last phase, boredom growth escalates each year: it is now {growth}. | Boredom grows faster each year: its growth is now {growth}. | Rule 20: it shows only then |

## Menu, saves and notices

| # | Where | Old | New | Why |
| ---: | --- | --- | --- | --- |
| 103 | Recent Activity: more instructions | Programs can now use Build (a card on Commands), Buy Land and verb lines | Programs can now use Build (a card on Commands), Buy Land and other instructions | Rule 18: jargon |
| 104 | Settings, Cheats, hover | Cheats: a cheat marks the game as cheated permanently. While on, Earth Tech and Ideologies show what is hidden (that marks nothing). | Using a cheat marks the game as cheated for good. While this is on, Earth Tech and Ideologies also show what is hidden, which marks nothing. | Unclear |
| 105 | A save that could not be opened, notice | The saved game's action list is kept in the browser's IndexedDB, which did not open on this visit. The save is kept as it is: reload the page to play it. | Your browser did not open the game's storage on this visit. The save is safe: reload the page to play it. | Rule 18: IndexedDB and action lists |
| 106 | The same, as a short notice | The saved game did not load on this visit (its action list is in IndexedDB, which did not open). | The saved game did not load, because your browser did not open its storage on this visit. | The same |
| 107 | A save with a missing part, notice | The saved game's action list could not be read back from the browser's IndexedDB ({error}); the save was {where} and a new game started. | Part of the saved game could not be read ({error}); the save was {where} and a new game started. | The same |

## The engine's sentences

| # | Where | Old | New | Why |
| ---: | --- | --- | --- | --- |
| 108 | An effect's condition, "once 100 starting science is built" | once {} is built | once {} is complete | Wrong word: a project is completed |
| 109 | Unity's effect, the label | Cut to the other axes | Cut to the other ideologies | Rule 18: jargon |
| 110 | A faction talent's effect, the label | Gain to its own axis | Gain to its own ideology | The same |
| 111 | Vigilance's funding talent, the label | maximum project funding | Maximum funding | The card prints "Projects:" before it; a capital, as the other labels |
| 112 | How a project opens: any ideology | Reach rank {rank} on any ideology axis | Reach rank {rank} in any ideology | Jargon |
| 113 | How an ideology's project opens | Reach rank {rank} on the {} axis this timeline; then fund it at rank {fund} or more | Reach rank {rank} in the {} ideology this timeline, then keep rank {fund} or more to fund it | Jargon, and "fund it at rank 2" was unclear |
| 114 | How a project opens: every ideology | Reach rank {rank} on every axis | Reach rank {rank} in every ideology | Jargon |
| 115 | How a project opens: every ideology at once | Be at rank {rank} on every axis at once | Be at rank {rank} in every ideology at once | Jargon |
| 116 | Power Export Treaty, reward line | {} made past its cap sells at the day's end for {} credits each | {} past its cap sells for {} credits each | Rule 22: the project's card already says it this way |
| 117 | A project's starting goods, reward line ("100 Science more") | Every run starts with {} more | Every run starts with {} | Grammar |
| 118 | A "requires" note: one ideology | rank {rank} on the {} axis | rank {rank} in the {} ideology | Jargon |
| 119 | A "requires" note: any ideology | rank {rank} on any axis | rank {rank} in any ideology | Jargon |
| 120 | A "requires" note: every ideology | rank {rank} on every axis | rank {rank} in every ideology | Jargon |
| 121 | What passes down: a record's hover (3 lines alike: `engine:saga.rs:85`, `engine:saga.rs:91`, `engine:saga.rs:96`) | Before waves won, {} credits earned in a timeline give ×{}, and no amount gives more than ×{}. | Before the bonus for waves won, {} credits earned in a timeline give ×{}, and no amount gives more than ×{}. | Unclear |
| 122 | A building's price, the copies line | ×{} per copy, {counted} counted; {bonus} bonus not counted | ×{} per copy, {counted} counted; {bonus} free, not counted | The Sell hovers call them free copies |
| 123 | A locked building, "Needs Earth Tech: Pick one (Cryo Data Center)" | Needs Earth Tech: {} ({}) | Needs Earth Tech: {} | Name the pick alone: "Needs Earth Tech: Cryo Data Center" |

## Your call

Kept as they are, though a rule may apply.

- **Overclock Mining and Overclock Factories, cards:** ", up to +50% (+100% with Overclock Boost)" Rule 19: a cap. Kept because no other line shows it before Overclock Boost.
- **Science, help card:** "A bonus to your science gain applies to all the science you make, but never to science you buy." Rule 19: an exception. Kept because it changes what Buy Science is worth.
- **Speculators, how they leave:** "Each time you promote a good, {amount} speculators leave its market." Correct: it shows only while you hold the Rhetoric talent. Should it name the talent, as the line about Speculator Analysis does?
- **ATLAS's strength:** "Land past {to} makes him no stronger." Rule 19: a cap. Kept because it tells you when more land stops costing you.
