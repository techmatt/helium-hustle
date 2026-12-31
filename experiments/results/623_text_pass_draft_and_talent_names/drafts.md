# Text drafts

47 changes to accept or refuse by number; nothing here is in the game. Only the sentences that change
are shown. Rule numbers are those of docs/text-rules.md.

## Story and quests

| # | Where | Old | New | Why |
| ---: | --- | --- | --- | --- |
| 1 | Big Launch, its popup | Earth's buyers pay top price when they want your cargo badly enough. | You notice that Earth's buyers pay far more on some days than on others. You decide to hold a full pad until one of the better days comes. | Rules 1 and 2: it was a general truth with nobody in it |
| 2 | Experiments as a Service, its reward | Removes 400 boredom, once. | Your boredom drops by 400, once. | Rule 15: no subject |
| 3 | Under a quest that needs a startup program, before Metaprogramming | This run can't count: it takes a startup program, and Metaprogramming, on the Research page, opens that. The next run after you set one can count. | This run can't count: you can't set a startup program until you research Metaprogramming. Your next run after you set one can. | Rule 9: "it takes" and "opens that" had no clear owner |
| 4 | The same, on a run's first day; what to do follows it | This run doesn't count yet, but it can until its first day ends. | This run doesn't count yet, but you can change that before its first day ends. | Rule 11: "it can until" was hard to follow |
| 5 | The same, when the startup program didn't load | This run can't count: your startup program didn't load when it began. | This run can't count: it began without your startup program loaded. | Rule 9: "it" could be the program |
| 6 | Space, the battle ahead, a wave as strong as your fleet | Your fleet meets it at {fleet}, with nothing expected to be left. | Even if you win, almost none of your {fleet} strength would be left. | Rule 9: "it" had no owner; now it matches the line for the other waves |

## Buildings, projects, and launches

| # | Where | Old | New | Why |
| ---: | --- | --- | --- | --- |
| 7 | A building's Build button, hover | Not affordable. | You can't afford this. | Rule 15 (523's table) |
| 8 | The same, naming what is short | Short of {resources}. | You are short of {resources}. | Rule 15 (523's table) |
| 9 | An ideology's icon beside a number, hover; "(+15%)" can follow | Scaled by {axis}{share} | Your {axis} rank changes this number{share}. | Rule 15 (523's table) |
| 10 | Send excess production to projects, hover | Production that a full store would lose goes to the projects you are funding. Your other open projects get only what those can't take. When there is too little for all the projects in either group, each gets the same percentage of the most it can take in a day, up to what it still needs. | Production that your full storage has no room for goes to the projects you are funding, and then to your other open projects. When there isn't enough for all of them, each gets the same share of what it can take in a day. | Rule 18: less of the formula |
| 11 | A Forever project's ∞ mark, hover | Once finished, it is kept across timelines. | Once you finish this project, it stays finished in every later timeline. | Rule 9: "it" had no owner |
| 12 | A pad's cargo bar, hover | It goes to the first good in the loading priority, on its fullest pad first, then the next. | It starts with the first good in the loading priority and fills that good's fullest pad first. | Rule 9: "the next" could be a pad or a good |
| 13 | Commands, under the header, once If is open | Use Programs to add If, While, and other control flow. | Programs can also use If, While, and other lines that decide what runs next. | Rule 18: "control flow" is our word |
| 14 | Launch Pads, a price's hover, one line of the sum | × {factor} (market swing) | × {factor} (the market's own rise and fall) | Rule 18: "swing" is our word, explained nowhere (523's table) |

## Programs

| # | Where | Old | New | Why |
| ---: | --- | --- | --- | --- |
| 15 | All instructions, until done | A line with an up to is done once it reaches its number or rank, a fund line once its project is complete (or its one cost is paid), a buy line once it runs or its resource is full, a research cheapest line once nothing is left on sale for it to buy, a load pads or launch pads line every time, and any other line once it runs. | A line with an up to is done once it reaches its number or rank. A fund line is done once its project is complete, or its one cost is paid. A buy line is done once it runs or its resource is full, and a research cheapest line once nothing is left on sale for it to buy. A load pads or launch pads line always counts as done, and any other line is done once it runs. | Rule 11: one sentence held six cases |
| 16 | All instructions, load { … } into a tab | They can be commands, verbs, and breakpoint, but not if, while, until done, continue, break, or a list. | They can be commands, breakpoint, and other instructions such as build, but not if, while, until done, continue, break, or a list. | Rule 18: "verbs" is our word |
| 17 | All instructions, overclock | This line boosts one kind of building for several days, as the Overclock command of that name does: overclock mining raises your extractors' output, overclock factories raises your processing buildings' output and the materials they use. | This line boosts one kind of building for several days, as the Overclock command of that name does: overclock mining raises your extractors' output, and overclock factories raises your processing buildings' output and the materials they use. | Two sentences ran together |
| 18 | A condition's % box, hover | Its remainder by this number or variable (empty: none): run day % 4 = 1 is every fourth day | The condition uses what is left after dividing by this number or variable: run day % 4 = 1 is true every fourth day. Leave it empty to use the value itself. | Rule 15: a fragment |
| 19 | The above box of load pads, hover | Keep this much in reserve: a number, or a percent of storage such as 25% (empty: keep none) | Keep this much in reserve: a number, or a percent of storage such as 25%. Leave it empty to keep none. | Rule 15 |
| 20 | The number on set pads all N, hover | At most this many pads for each good. | Each good gets at most this many pads. | Rule 15: no verb |
| 21 | The percent on send science, hover | A percent of each day's unused new science, in the slider's steps | This percent of each day's unused new science goes to Earth as Earth Tech, in the slider's steps. | Rule 15: no verb |
| 22 | The above box of load pads, hover, what it means now (3 lines alike: `panels:now.reserve.text`, `panels:now.reserve_each.text`, `panels:now.reserve_each_percent.text`) | Keeps {amount} {good} in reserve now | This line keeps {amount} {good} in reserve now | Rule 15: no subject |
| 23 | load pads with no good named, hover | Loads any good, in the order of the loading priority. | This line loads any good, in the order of the loading priority. | Rule 15: no subject |
| 24 | The number on set pads all N, hover, what it does now | Splits your pads as: {split} | This line splits your pads as: {split} | Rule 15: no subject |
| 25 | Why an assign processors line fell short | the free processors and those on its tabs are fewer than its numbers, so the first tabs it names come first | too few processors are free for every tab it names, so the tabs it names first get theirs first | Rule 18: it read as a formula |
| 26 | Library, Open folder, hover | The game keeps a file there for each one you save, and moves older versions to its old folder. | The game keeps a file there for each one you save, and moves older versions into a folder there named old. | Rule 9: "its old folder" read as a folder that is old |
| 27 | Text, after Apply | Not applied: {why} | The program was not applied: {why} | Rule 15 (523's table) |
| 28 | The same, when the game gave no reason; it follows the line above | not applied | the game refused it | It would read "not applied: not applied" (523's table) |
| 29 | Under the text editor | {count} {lines} unparsed | {count} {lines} can't be read | Rule 18: "unparsed" is our word |

## Programs, Variables

| # | Where | Old | New | Why |
| ---: | --- | --- | --- | --- |
| 30 | A variable's type, hover | What {name} holds. It can change only while no other line uses or declares {name_again}, and the start value is then reset. | This is the kind of value {name} holds. You can change it only while no other line uses or declares {name_again}, and changing it resets the start value. | Rule 15: a fragment opening "What…" |
| 31 | A variable's Remove button, hover | Remove {name}'s var line; if no other program declares it, its value goes too (only while no other line uses it) | Remove {name}'s var line. You can do this only while no other line uses it, and the value goes too if no other program declares it. | Rule 15: a condition hung at the end in brackets |
| 32 | The add row's button, hover | Add the variable as a var line at the top of this program (capital letters, digits, and underscores, starting with a letter, at least two characters) | Add the variable as a var line at the top of this program. Its name takes capital letters, digits, and underscores, starts with a letter, and has at least two characters. | Rule 15 |

## Earth Tech and Space

| # | Where | Old | New | Why |
| ---: | --- | --- | --- | --- |
| 33 | Earth Tech, the breakdown card, with a Grand Theorem learned | What you direct (Focus, the science you send, and your Proving Grounds) counts {mult}: a Cortex Theorem's part per positive rank on any faction. | The Earth Tech you direct (Focus, the science you send, and your Proving Grounds) counts {mult}, because a Grand Theorem adds to it for each ideology rank above 0. | Rule 11: "a Cortex Theorem's part per positive rank on any faction" was hard to follow |
| 34 | The Fringe track's card | Grows only from Focus, its own project, and the Earth Tech you direct. | This track grows only from Focus, its own project, and the Earth Tech you direct. | Rule 15: no subject |
| 35 | Where a track's points come from, the first source | Earth's own | Earth's scientists | Rule 11: "Earth's own" didn't say what (523's table) |
| 36 | The fleet's strength, hover | An estimate from each ship's fire and the hull it has now, combined over the three colors | This is an estimate from each ship's fire and current hull, combined over the three colors. | Rule 15: a fragment |
| 37 | Timeline summary, fleet strength, hover | An estimate from each warship's hull and fire, combined over the fleet's three colors | This is an estimate from each warship's hull and fire, combined over the fleet's three colors. | Rule 15: a fragment |
| 38 | ATLAS's chart, an action's hover: "in 3 months", then its size | {action}, {when}: {size}{full}, gone in {time} | {action} starts {when}: {size}{full}, and ends in {time} | Rule 15 (523's table) |
| 39 | Battle summary, What would help | Shipyard output: up to +{points} more, with the Earth Tech upgrades you hadn't reached held all timeline | Shipyard output: up to +{points} more from the Earth Tech upgrades you missed, if you had held them all timeline | Rule 11: hard to follow |
| 40 | The same, the alert level | Alert level: up to +{points} more, kept full all timeline | Alert level: up to +{points} more if you had kept it full all timeline | Rule 15: it left out who |

## Cortex

| # | Where | Old | New | Why |
| ---: | --- | --- | --- | --- |
| 41 | Saved talents, a load refused | Can’t load: {why} | You can't load this talent setup: {why} | Rule 15 (523's table) |
| 42 | A drafted talent's hover, while paused | A draft until you resume, when it starts. | Draft: it starts when you resume. | Rule 15: a fragment; now it opens as the other draft lines do |

## Career

| # | Where | Old | New | Why |
| ---: | --- | --- | --- | --- |
| 43 | Set in Stone, Long Haul, Endless Run (3 lines alike: `achievements:set_in_stone.description`, `achievements:long_haul.description`, `achievements:endless_run.description`) | Have a hands-free run last 5 years. | Keep a hands-free run going for 5 years. | Rule 10: one plain verb |
| 44 | Arbitrageur | In one year of a run, have launches pay 12,000 credits while the speculators take under 6% of what those launches would pay. | In one year of a run, earn 12,000 credits from launches while the speculators take under 6% of what those launches would pay. | Rule 10: one plain verb |
| 45 | Sweet Dreams | Relieve 10,000 boredom by Dreaming in one run. | Relieve 10,000 boredom with Dream in one run. | Named as the command is |
| 46 | The dot on a page's button, hover | Something new | This page has something new. | Rule 15 (523's table) |

## The engine's own sentences

| # | Where | Old | New | Why |
| ---: | --- | --- | --- | --- |
| 47 | An ideology record's hover: how its bonus grows | Before the bonus for waves won, a rank 5 record gives {}% less, a rank 10 one {}% less, and each further rank helps less. | Before the bonus for waves won, a rank 5 record cuts the loss by {}%, a rank 10 one by {}%, and each further rank adds less. | Rule 11: "gives 9% less" didn't say less of what |

## Your call

Kept as they are, though a rule may apply.

- **Overclock commands, the end of each description:** "up to +30% (+50% with Overclock Boost)" Rule 19 says no caps, but nothing else on the card shows this one, and "no hidden mechanics" wants it shown. Keep it?
- **Overclock Boost:** "Overclock commands can push output up to +50%." Rule 13: the card also prints "Overclock commands: 50% Bonus at most". Keep the sentence, or cut it? I would keep it: it is the clearer of the two.
- **All instructions, var:** "To count your runs, put COUNT = COUNT + 1 under if run day = 0, as your startup program's first instruction." Rule 22: Act 1's version of this card has the same words without this sentence, never both on screen. You accepted that for the list lookup's card (580). The same here?
- **The battle and Space say "Our ships" and "Our fleet"; the battle summary and the battle ahead say "Your fleet":** "Our ships" One word for both? I would use "Your" everywhere, as the rest of the game does, but "Our" is in lines you have already accepted.
