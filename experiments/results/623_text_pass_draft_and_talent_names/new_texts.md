[events]
qbig_launch.story: You notice that Earth's buyers pay far more on some days than on others. You decide to hold a full pad until one of the better days comes.
qexperiments_service.reward: Your boredom drops by 400, once.
[panels]
quests.run_locked.text: This run can't count: you can't set a startup program until you research Metaprogramming. Your next run after you set one can.
quests.run_not_yet.text: This run doesn't count yet, but you can change that before its first day ends.
quests.run_not_loaded.text: This run can't count: it began without your startup program loaded. Your next run can.
ahead.none_left.text: Even if you win, almost none of your {fleet} strength would be left.
buildings.not_affordable.text: You can't afford this.
buildings.short_of.text: You are short of {resources}.
cards.scaled_by.text: Your {axis} rank changes this number{share}.
projects.excess_hint.text: Production that your full storage has no room for goes to the projects you are funding, and then to your other open projects. When there isn't enough for all of them, each gets the same share of what it can take in a day.
projects.kept.text: Once you finish this project, it stays finished in every later timeline.
launch_pads.load_run.text: One Load puts up to {load} cargo on your pads. It starts with the first good in the loading priority and fills that good's fullest pad first.
commands.logic_hint.text: Programs can also use If, While, and other lines that decide what runs next.
demand.swing.text: × {factor} (the market's own rise and fall)
programs.until_done_help.text: This line runs the lines under it again and again, and stops after a pass where every line is done. A line with an up to is done once it reaches its number or rank. A fund line is done once its project is complete, or its one cost is paid. A buy line is done once it runs or its resource is full, and a research cheapest line once nothing is left on sale for it to buy. A load pads or launch pads line always counts as done, and any other line is done once it runs. Goals skipped by an if still have to be met. A line that fails moves on to the next. If a line can never be done, the block never ends. A break line in the block leaves it early.
programs.load_inline_help.text: This line loads the lines in the braces into that tab, separated by semicolons. They can be commands, breakpoint, and other instructions such as build, but not if, while, until done, continue, break, or a list. The line never replaces a tab's unsaved edits. Write "this" for the tab the line runs in.
programs.overclock_help.text: This line boosts one kind of building for several days, as the Overclock command of that name does: overclock mining raises your extractors' output, and overclock factories raises your processing buildings' output and the materials they use. Each time a program runs the line the boost grows, up to the command's limit.
programs.remainder.text: The condition uses what is left after dividing by this number or variable: run day % 4 = 1 is true every fourth day. Leave it empty to use the value itself.
programs.above_field.text: Keep this much in reserve: a number, or a percent of storage such as 25%. Leave it empty to keep none.
programs.pads_each.text: Each good gets at most this many pads. 0 clears every pad.
programs.funnel_percent.text: This percent of each day's unused new science goes to Earth as Earth Tech, in the slider's steps.
now.reserve.text: This line keeps {amount} {good} in reserve now
now.reserve_each.text: This line keeps {amount} of each good in reserve
now.reserve_each_percent.text: This line keeps {percent} of each good's storage in reserve
now.any_good.text: This line loads any good, in the order of the loading priority. Name a good to load only that one.
now.pad_split.text: This line splits your pads as: {split}
line.processors_shared.text: too few processors are free for every tab it names, so the tabs it names first get theirs first
library.open_folder_tip.text: Open {folder}. The game keeps a file there for each one you save, and moves older versions into a folder there named old. Changing a file does not change the game.
editor.not_applied_why.text: The program was not applied: {why}
editor.not_applied.text: the game refused it
editor.unparsed.text: {count} {lines} can't be read
variables.type.text: This is the kind of value {name} holds. You can change it only while no other line uses or declares {name_again}, and changing it resets the start value.
variables.remove.text: Remove {name}'s var line. You can do this only while no other line uses it, and the value goes too if no other program declares it.
variables.add.text: Add the variable as a var line at the top of this program. Its name takes capital letters, digits, and underscores, starts with a letter, and has at least two characters.
earth_tech.directed_mult.text: The Earth Tech you direct (Focus, the science you send, and your Proving Grounds) counts {mult}, because a Grand Theorem adds to it for each ideology rank above 0. The rates shown here include it.
earth_tech.fringe_grows.text: This track grows only from Focus, its own project, and the Earth Tech you direct.
earth_tech.from_earth.text: Earth's scientists
space.strength_help.text: This is an estimate from each ship's fire and current hull, combined over the three colors.
timeline.summary_fleet_help.text: This is an estimate from each warship's hull and fire, combined over the fleet's three colors.
atlas.spike.text: {action} starts {when}: {size}{full}, and ends in {time}
battle.help_shipyards.text: Shipyard output: up to +{points} more from the Earth Tech upgrades you missed, if you had held them all timeline
battle.help_alert.text: Alert level: up to +{points} more if you had kept it full all timeline
talents.cannot_load.text: You can't load this talent setup: {why}
cortex_tip.draft_new_now.text: Draft: it starts when you resume.
[achievements]
set_in_stone.description: Keep a hands-free run going for 5 years.
long_haul.description: Keep a single run going for 15 years.
endless_run.description: Keep a single run going for 20 years.
arbitrageur.description: In one year of a run, earn 12,000 credits from launches while the speculators take under 6% of what those launches would pay.
sweet_dreams.description: Relieve 10,000 boredom with Dream in one run.
[panels]
nav.something_new.text: This page has something new.
