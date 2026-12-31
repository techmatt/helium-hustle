# 626: 623's text changes, the talent names and "Earth's fleet"

`check.mjs` is the browser check (`node check.mjs cortex` or `fleet`, with `HH_URL` set to a `vite preview`).
The talent names old and new are in [623's list](../623_text_pass_draft_and_talent_names/talent_names.md).

## The whole fleet is "Earth's fleet": every line changed

| String | Old | New |
|---|---|---|
| `panels:arrival.strength.text` | Our fleet's combined strength against the wave's, as it began: an estimate. | The combined strength of Earth's fleet against the wave's, as it began: an estimate. |
| `panels:arrival.strength_group.text` | Our fleet's combined strength as the battle began against this group's: an estimate. | The combined strength of Earth's fleet against this group's, as the battle began: an estimate. |
| `panels:arrival.fleet_gone.text` | The {wave} wave destroyed your fleet | The {wave} wave destroyed Earth's fleet |
| `panels:arrival.our_ships.text` | Our ships | Earth's fleet |
| `panels:fleet.split.text` | {color}: Earth's {earth}, yours {yours} | {color}: {earth} from Earth's shipyards, {yours} from your ships |
| `panels:space.strength_estimate.text` | Strength is an estimate from each ship's hull and fire, combined over the fleet's three colors. Our ships count at the hull they have now; the next wave's strength grows with the swarm's intel. | Strength is an estimate from each ship's hull and fire, combined over the fleet's three colors. Earth's ships count at the hull they have now; the next wave's strength grows with the swarm's intel. |
| `panels:space.our_strength.text` | Our ships: combat strength {strength}, Earth's base times ship tech (Aerospace track) {tech} | Earth's fleet: combat strength {strength}, its base times ship tech (Aerospace track) {tech} |
| `panels:space.intel_more.text` | {intel} Each intel rank makes every ship of the arrival {each} as strong against ours. It adds no ships. | {intel} Each intel rank makes every ship of the arrival {each} as strong against Earth's. It adds no ships. |
| `panels:space.our_fleet.text` | Our fleet {strength} | Earth's fleet {strength} |
| `panels:space.our_fleet_building.text` | Our fleet {strength}, {total} with ships being built | Earth's fleet {strength}, {total} with ships being built |
| `panels:ahead.fleet.text` | Your fleet, if the swarm came today | Earth's fleet, if the swarm came today |
| `panels:ahead.fleet_now.text` | Your fleet as it stands | Earth's fleet as it stands |
| `panels:ahead.left.text` | If you win, about {left} of your {fleet} strength would be left. | If Earth's fleet wins, about {left} of its {fleet} strength would be left. |
| `panels:ahead.none_left.text` | Your fleet meets it at {fleet}, with nothing expected to be left. | Even if Earth's fleet wins, almost none of its {fleet} strength would be left. |
| `panels:ahead.mended.text` | This counts the repairs your ships make before the wave comes. | This counts the repairs Earth's ships make before the wave comes. |
| `panels:ahead.not_reached.text` | Your fleet isn't expected to get this far. | Earth's fleet isn't expected to get this far. |
| `panels:battle.your_fleet.text` | Your fleet | Earth's fleet |
| `panels:battle.row_hull_help.text` | Your ships began this wave at {hull} of their full strength, after the last one. | Earth's ships began this wave at {hull} of their full strength, after the last one. |
| `panels:battle.looked_close.text` | This looked too close to call, with about {left} strength left if you won. | This looked too close to call, with about {left} strength left if Earth's fleet won. |
| `panels:battle.why_intel_even.text` | Without its intel, the swarm would have been an even match for your fleet. | Without its intel, the swarm would have been an even match for Earth's fleet. |
| `panels:battle.why_intel_weaker.text` | Without its intel, the swarm would have been weaker than your fleet. | Without its intel, the swarm would have been weaker than Earth's fleet. |
| `panels:battle.why_hull.text` | Your ships came in damaged. At full hull they would have matched the swarm. | Earth's ships came in damaged. At full hull they would have matched the swarm. |
| `panels:battle.row_mix_help.text` | Your fleet was short of {colors}, so its colors combined to {percent} of what an even fleet's would. | Earth's fleet was short of {colors}, so its colors combined to {percent} of what an even fleet's would. |
| `panels:battle.row_mix_help_none.text` | Too few of your ships had a color, so your fleet was worth {percent} of an even one. | Too few of Earth's ships had a color, so the fleet was worth {percent} of an even one. |
| `panels:battle.why_mix.text` | Your fleet was short of {colors}. The same strength in even colors would have matched the swarm. | Earth's fleet was short of {colors}. The same strength in even colors would have matched the swarm. |
| `panels:battle.why_mix_none.text` | Too few of your ships had a color. The same strength in even colors would have matched the swarm. | Too few of Earth's ships had a color. The same strength in even colors would have matched the swarm. |
| `panels:battle.why_few.text` | You had too few ships for this wave. | Earth had too few ships for this wave. |
| `panels:battle.why_few_intel.text` | You had too few ships: the swarm would have been stronger even without its intel. | Earth had too few ships: the swarm would have been stronger even without its intel. |
| `panels:battle.why_none.text` | You had no ships to meet this wave. | Earth had no ships to meet this wave. |
| `panels:battle.why_chance.text` | Your fleet was stronger and still lost, because strength is only an estimate. | Earth's fleet was stronger and still lost, because strength is only an estimate. |
| `panels:battle.short.text` | You were {points} {word} short of an even fight. | Earth's fleet was {points} {word} short of an even fight. |
| `panels:battle.help_ships.text` | More ships: about {count} more like yours | More ships: about {count} more of the fleet's average strength |
| `panels:battle.help_ships_each.text` | More ships: each one like yours adds about {points} | More ships: each one of the fleet's average strength adds about {points} |
| `panels:battle.help_ships_none.text` | More ships: you had none | More ships: Earth had none |
| `panels:battle.built_by.text` | What built your fleet | What built Earth's fleet |

Kept, in Matt's own words, though it says "your fleet": `panels:battle.why_reinforcements.text`,
"More of the swarm arrived than your fleet could stop."

## The other lines changed in `content/`

| String | Old | New |
|---|---|---|
| `panels:commands.logic_hint.text` | Use Programs to add If, While, and other control flow. | Programs can also use If, While, and other lines that decide what runs next. |
| `panels:programs.until_done_help.text` | This line runs the lines under it again and again, and stops after a pass where every line is done. A line with an up to is done once it reaches its number or rank, a fund line once its project is complete (or its one cost is paid), a buy line once it runs or its resource is full, a research cheapest line once nothing is left on sale for it to buy, a load pads or launch pads line every time, and any other line once it runs. Goals skipped by an if still have to be met. A line that fails moves on to the next. If a line can never be done, the block never ends. A break line in the block leaves it early. | This line runs the lines under it again and again, and stops after a pass where every line is done. A line with an up to is done once it reaches its number or rank. A fund line is done once its project is complete, or its one cost is paid. A buy line is done once it runs or its resource is full, and a research cheapest line once nothing is left on sale for it to buy. A load pads or launch pads line always counts as done, and any other line is done once it runs. Goals skipped by an if still have to be met. A line that fails moves on to the next. If a line can never be done, the block never ends. A break line in the block leaves it early. |
| `panels:programs.overclock_help.text` | This line boosts one kind of building for several days, as the Overclock command of that name does: overclock mining raises your extractors' output, overclock factories raises your processing buildings' output and the materials they use. Each time a program runs the line the boost grows, up to the command's limit. | This line boosts one kind of building for several days, as the Overclock command of that name does: overclock mining raises your extractors' output, and overclock factories raises your processing buildings' output and the materials they use. Each time a program runs the line the boost grows, up to the command's limit. |
| `panels:programs.load_inline_help.text` | This line loads the lines in the braces into that tab, separated by semicolons. They can be commands, verbs, and breakpoint, but not if, while, until done, continue, break, or a list. The line never replaces a tab's unsaved edits. Write "this" for the tab the line runs in. | This line loads the lines in the braces into that tab, separated by semicolons. They can be commands, breakpoint, and other instructions such as build, but not if, while, until done, continue, break, or a list. The line never replaces a tab's unsaved edits. Write "this" for the tab the line runs in. |
| `panels:programs.remainder.text` | Its remainder by this number or variable (empty: none): run day % 4 = 1 is every fourth day | The condition uses what is left after dividing by this number or variable: run day % 4 = 1 is true every fourth day. Leave it empty to use the value itself. |
| `panels:programs.above_field.text` | Keep this much in reserve: a number, or a percent of storage such as 25% (empty: keep none) | Keep this much in reserve: a number, or a percent of storage such as 25%. Leave it empty to keep none. |
| `panels:programs.pads_each.text` | At most this many pads for each good. 0 clears every pad. | Each good gets at most this many pads. 0 clears every pad. |
| `panels:programs.funnel_percent.text` | A percent of each day's unused new science, in the slider's steps | This percent of each day's unused new science goes to Earth as Earth Tech, in the slider's steps. |
| `panels:launch_pads.load_run.text` | One Load puts up to {load} cargo on your pads. It goes to the first good in the loading priority, on its fullest pad first, then the next. | One Load puts up to {load} cargo on your pads. It starts with the first good in the loading priority and fills that good's fullest pad first. |
| `panels:projects.excess_hint.text` | Production that a full store would lose goes to the projects you are funding. Your other open projects get only what those can't take. When there is too little for all the projects in either group, each gets the same percentage of the most it can take in a day, up to what it still needs. | Production that your full storage has no room for goes to the projects you are funding, and then to your other open projects. When there isn't enough for all of them, each gets the same share of what it can take in a day. |
| `panels:projects.kept.text` | Once finished, it is kept across timelines. | Once you finish this project, it stays finished in every later timeline. |
| `panels:timeline.summary_fleet_help.text` | An estimate from each warship's hull and fire, combined over the fleet's three colors | This is an estimate from each warship's hull and fire, combined over the fleet's three colors. |
| `panels:earth_tech.directed_mult.text` | What you direct (Focus, the science you send, and your Proving Grounds) counts {mult}: a Cortex Theorem's part per positive rank on any faction. The rates shown here include it. | The Earth Tech you direct (Focus, the science you send, and your Proving Grounds) counts {mult}, because a Grand Theorem adds to it for each ideology rank above 0. The rates shown here include it. |
| `panels:earth_tech.fringe_grows.text` | Grows only from Focus, its own project, and the Earth Tech you direct. | This track grows only from Focus, its own project, and the Earth Tech you direct. |
| `panels:earth_tech.from_earth.text` | Earth's own | Earth's scientists |
| `panels:space.strength_help.text` | An estimate from each ship's fire and the hull it has now, combined over the three colors | This is an estimate from each ship's fire and current hull, combined over the three colors. |
| `panels:buildings.not_affordable.text` | Not affordable. | You can't afford this. |
| `panels:buildings.short_of.text` | Short of {resources}. | You are short of {resources}. |
| `panels:atlas.spike.text` | {action}, {when}: {size}{full}, gone in {time} | {action} starts {when}: {size}{full}, and ends in {time} |
| `panels:atlas.spike_now.text` | (new) | {action} is happening now: {size}{full}, and ends in {time} |
| `panels:battle.help_shipyards.text` | Shipyard output: up to +{points} more, with the Earth Tech upgrades you hadn't reached held all timeline | Shipyard output: up to +{points} more from the Earth Tech upgrades you missed, if you had held them all timeline |
| `panels:battle.help_alert.text` | Alert level: up to +{points} more, kept full all timeline | Alert level: up to +{points} more if you had kept it full all timeline |
| `panels:cortex_tip.draft_new_now.text` | A draft until you resume, when it starts. | Draft: it starts when you resume. |
| `panels:talents.cannot_load.text` | Can’t load: {why} | You can't load this talent setup: {why} |
| `panels:library.open_folder_tip.text` | Open {folder}. The game keeps a file there for each one you save, and moves older versions to its old folder. Changing a file does not change the game. | Open {folder}. The game keeps a file there for each one you save, and moves older versions into a folder there named old. Changing a file does not change the game. |
| `panels:line.processors_shared.text` | the free processors and those on its tabs are fewer than its numbers, so the first tabs it names come first | too few processors are free for every tab it names, so the tabs it names first get theirs first |
| `panels:demand.swing.text` | × {factor} (market swing) | × {factor} (the market's own rise and fall) |
| `panels:editor.not_applied.text` | not applied | the game refused it |
| `panels:editor.not_applied_why.text` | Not applied: {why} | The program was not applied: {why} |
| `panels:editor.unparsed.text` | {count} {lines} unparsed | {count} {lines} can't be read |
| `panels:variables.type.text` | What {name} holds. It can change only while no other line uses or declares {name_again}, and the start value is then reset. | This is the kind of value {name} holds. You can change it only while no other line uses or declares {name_again}, and changing it resets the start value. |
| `panels:variables.remove.text` | Remove {name}'s var line; if no other program declares it, its value goes too (only while no other line uses it) | Remove {name}'s var line. You can do this only while no other line uses it, and the value goes too if no other program declares it. |
| `panels:variables.add.text` | Add the variable as a var line at the top of this program (capital letters, digits, and underscores, starting with a letter, at least two characters) | Add the variable as a var line at the top of this program. Its name takes capital letters, digits, and underscores, starts with a letter, and has at least two characters. |
| `panels:now.pad_split.text` | Splits your pads as: {split} | This line splits your pads as: {split} |
| `panels:now.reserve.text` | Keeps {amount} {good} in reserve now | This line keeps {amount} {good} in reserve now |
| `panels:now.reserve_each.text` | Keeps {amount} of each good in reserve | This line keeps {amount} of each good in reserve |
| `panels:now.reserve_each_percent.text` | Keeps {percent} of each good's storage in reserve | This line keeps {percent} of each good's storage in reserve |
| `panels:now.any_good.text` | Loads any good, in the order of the loading priority. Name a good to load only that one. | This line loads any good, in the order of the loading priority. Name a good to load only that one. |
| `panels:nav.something_new.text` | Something new | This page has something new. |
| `panels:quests.run_locked.text` | This run can't count: it takes a startup program, and Metaprogramming, on the Research page, opens that. The next run after you set one can count. | This run can't count: you can't set a startup program until you research Metaprogramming. Your next run after you set one can. |
| `panels:quests.run_not_yet.text` | This run doesn't count yet, but it can until its first day ends. | This run doesn't count yet, but you can change that before its first day ends. |
| `panels:quests.run_not_loaded.text` | This run can't count: your startup program didn't load when it began. Your next run can. | This run can't count: it began without your startup program loaded. Your next run can. |
| `panels:cards.scaled_by.text` | Scaled by {axis}{share} | Your {axis} rank changes this number{share}. |
| `events:qbig_launch.story` | Earth's buyers pay top price when they want your cargo badly enough. | The Earth markets for your goods are extremely volatile. You decide to hold a full pad until one of the better days comes along. |
| `events:qexperiments_service.reward` | Removes 400 boredom, once. | Your boredom drops by 400, once. |
| `achievements:set_in_stone.description` | Have a hands-free run last 5 years. | Keep a hands-free run going for 5 years. |
| `achievements:sweet_dreams.description` | Relieve 10,000 boredom by Dreaming in one run. | Relieve 10,000 boredom with Dream in one run. |
| `achievements:long_haul.description` | Have a single run last 15 years. | Keep a single run going for 15 years. |
| `achievements:arbitrageur.description` | In one year of a run, have launches pay 12,000 credits while the speculators take under 6% of what those launches would pay. | In one year of a run, earn 12,000 credits from launches while the speculators take under 6% of what those launches would pay. |
| `achievements:endless_run.description` | Have a single run last 20 years. | Keep a single run going for 20 years. |

