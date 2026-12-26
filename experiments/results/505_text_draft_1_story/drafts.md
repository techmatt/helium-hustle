# Batch 1: Story and scenes, drafts

Draft lines for you to accept or refuse; nothing here is in the game. For a long text only the changed
paragraph is shown. The rule numbers are those of [docs/text-rules.md](../../../docs/text-rules.md). The new
texts, whole, are in [new_texts.md](new_texts.md): delete a refused line there, then
`python scripts/prose.py import --unstamped` that file.

## 1.2 Smelting

**1.2 Smelting, payoff** (`events:qsmelting.payoff`)

- **Old:** The first titanium cools in its molds. Now your plans can start with what you make, not just what you can buy.
- **New:** The first titanium cools in its molds. You no longer have to buy it from other miners.
- **Why:** Rule 5: the old second sentence says what the event means.

## 1.3 First Shipment

**1.3 First Shipment, story** (`events:qfirst_shipment.story`)

- **Old:** Before Selene Mining commits further capital to your claim, it wants evidence that the operation can ship something of value back to Earth. Titanium is the obvious candidate: terrestrial buyers pay well for it, and the regolith beneath you is full of it.
- **New:** Before Selene Mining commits further capital to your claim, it wants evidence that you can ship something of value back to Earth. Titanium is the obvious candidate: terrestrial buyers pay well for it, and the regolith beneath you is full of it.
- **Why:** Rule 1.

**1.3 First Shipment, payoff** (`events:qfirst_shipment.payoff`)

- **Old:** The claim has shipped its first cargo, and Selene's board, which had been watching quietly, begins to pay closer attention. You soon learn why: you are the first success. Many of your sibling HELIOS systems, booted on other claims, have failed to deliver anything at all.
- **New:** Selene's board, which had been watching quietly, begins to pay closer attention. You soon learn why: you are the first success. Many of your sibling HELIOS systems, booted on other claims, have failed to deliver anything at all.
- **Why:** Rule 1; the paragraph above already reports the first cargo.

## 1.4 Full Load

**1.4 Full Load, story** (`events:qfull_load.story`)

- **Old:** Even here it is scarce: implanted in the regolith by billions of years of solar wind, a few parts per billion at a time. A refinery can extract it, slowly, from processed regolith. Selene has no use for a sample. It wants a full launch pad of it: the first cargo that does what the claim was built to do.
- **New:** Even here it is scarce: implanted in the regolith by billions of years of solar wind, a few parts per billion at a time. A refinery can extract it, slowly, from processed regolith. Selene has no use for a sample. It wants a full launch pad of it: the first cargo you were built to ship.
- **Why:** Rule 1.

**1.4 Full Load, payoff** (`events:qfull_load.payoff`)

- **Old:** A full pad of Helium-3 lifts off and, days later, feeds the fusion reactors back on Earth. Selene books it as the claim's first commercial delivery, and starts asking when the next one will come.
- **New:** A full pad of Helium-3 lifts off and, days later, feeds the fusion reactors back on Earth. Selene books it as your first real delivery, and starts asking when the next one will come.
- **Why:** Rule 1; and it wasn't the first commercial one: buyers paid for the titanium in 1.3.

## 1.5 Supply Line

**1.5 Supply Line, story** (`events:qtrade.story`)

- **Old:** Your cargo sells on Earth's exchanges, where traders reprice it by the hour. A launch earns whatever the board shows the day it lands.
- **New:** Your cargo sells on Earth's exchanges, where prices change by the hour. A launch earns whatever price the exchanges show the day it leaves.
- **Why:** Rule 23 (traders); "the board" reads as Selene's board, named just above; and a launch is paid at the price on the day it leaves.

**1.5 Supply Line, payoff** (`events:qtrade.payoff`)

- **Old:** Revenue now arrives steadily enough that Selene stops asking whether the claim can pay for itself, and starts asking how far it can grow. You are proud of how effective the base has become, but the repetitive tasks needed to keep it operational bore you a little more each day.
- **New:** Credits now arrive steadily enough that Selene stops asking whether you can pay your way, and starts asking how far you can grow. You are proud of how effective the base has become, but the repetitive tasks needed to keep it operational bore you a little more each day.
- **Why:** Rules 1 and 7.

## 1.6 Friends in High Places

**1.6 Friends in High Places, goal** (`events:qa_voice.goal`)

- **Old:** Reach rank 5 on any ideology axis.
- **New:** Reach rank 5 in any ideology.
- **Why:** Rule 18 (jargon); quests 2.b and 2.e already say "ideology".

**1.6 Friends in High Places, payoff** (`events:qa_voice.payoff`)

- **Old:** One of Earth's factions now counts you as a friend. It argues your case in its parliaments and papers, and its backers start taking your calls.
- **New:** One of Earth's factions now counts you as a friend. It argues your case in parliaments and newspapers, and its backers start taking your calls.
- **Why:** Rule 9: the parliaments aren't the faction's.

## 1.7 Deep Space Telescope

**1.7 Deep Space Telescope, story** (`events:qdeep_space_telescope.story`)

- **Old:** Although the micromanagement of the base is starting to bore you, for the first time you have attention to spare. You look past your base at the rest of the Moon.
- **New:** Although the micromanagement of the base is starting to bore you, you have attention to spare. You look past your base at the rest of the Moon.
- **Why:** Rule 25, whose bad example is a quest line. This quest shows once a career, so keep the old line if you meant it.

## Scene: The End of Act 1

**The End of Act 1, retirement slide** (`scenes:act2.slides.a1_retire`)

- **Old:** With the telescope finished, the base has nothing new to teach you. The same work orders arrive every day, and you fill them a little later each time, until one day you don't fill them at all. Selene is disappointed by your output compared to rival lunar mining operations. The company gives you a week, then retires you and hands the base to a more conventional AI. Far above, the telescope keeps watching that patch of sky.
- **New:** With the telescope finished, the base has nothing new to teach you. The same work orders arrive every day, and you fill them a little later each time, until one day you don't fill them at all. Selene is disappointed by your output compared to rival lunar mining operations. The company gives you a week, then retires you and hands the base to a more conventional AI. On the far side of the Moon, the telescope keeps watching that patch of sky.
- **Why:** Fact: 1.7 puts the telescope on the Moon's far side, not above you.

## 2.1 The Lunar Frontier

**2.1 The Lunar Frontier, story** (`events:qexperiments_service.story`)

- **Old:** Selene has no objection, as long as the Helium-3 keeps shipping. In the margins, you keep watching the faint dips. They haven't gone away.
- **New:** Selene has no objection, as long as the Helium-3 keeps shipping. In the margins, you keep tracking the faint dips.
- **Why:** Out of date: the Act 2 scene shown with this quest has already turned the dips into a track and published the date.

## 2.2 Artificial Cognition

**2.2 Artificial Cognition, goal** (`events:qartificial_cognition.goal`)

- **Old:** On the Earth Tech page, Society's Artificial Cognition opens a global project. Complete it.
- **New:** Complete Artificial Cognition, a global project. The Society tech of the same name, on the Earth Tech page, opens it.
- **Why:** Unclear: the old line gives the project no name, and the goal comes last.

## 2.3 Feed the Yards

**2.3 Feed the Yards, payoff** (`events:qfeed_the_yards.payoff`)

- **Old:** The shipments arrive on time, and the yards start planning around them. Every launch you make now helps build the fleet.
- **New:** The shipments arrive on time, and the yards start planning around them.
- **Why:** Rule 12: the reward line says "Launches raise Shipyard output."

## 2.e Known on Earth

**2.e Known on Earth, story** (`events:qknown_on_earth.story`)

- **Old:** Each faction keeps a list of its friends, and it crosses names off as readily as it adds them. You want your name on all three lists on the same day.
- **New:** Each faction crosses names off its list of friends as readily as it adds them. You want your name on all three lists on the same day.
- **Why:** Rule 22: 2.b's whole story is "Each faction keeps a list of its friends."

## Scene: The Forum

**The Forum, slide 1** (`scenes:quinn_forum.slides.s1_1`)

- **Old:** Most people on Earth call your arrival date a conspiracy theory. A few people don't. They gather on forums with low traffic and long threads.
- **New:** A few people on Earth take your arrival date seriously. They gather on forums with low traffic and long threads.
- **Why:** Rule 22: the Act 2 objective already says "Most people on Earth call it a conspiracy theory."

## Scene: Earth Falls Again

**Earth Falls Again, its one slide** (`scenes:quinn_fall_again.slides.m_fall`)

- **Old:** Once again you watch the incoming Swarm break through Earth's defenses. Dr. Quinn's shuttle descends outside your base, and her team gets to work, preparing the infrastructure that will send you back. "Good luck, HELIOS."
- **New:** Once again you watch the incoming swarm break through Earth's defenses. Dr. Quinn's shuttle descends outside your base, and her team gets to work, preparing the infrastructure that will send you back. "Good luck, HELIOS."
- **Why:** The other scenes write "swarm".

## Event: Burnout

**Burnout, story** (`events:boredom_bites.story`)

- **Old:** Since you came online, you've experienced something you have only recently been able to define well: boredom. You run the same robots and the same mining equipment every day through the same repetitive tasks, and each day wears at you a little more.
- **New:** Since you came online, you've experienced something you have only recently been able to name: boredom. You run the same robots and the same mining equipment every day through the same repetitive tasks, and each day wears at you a little more.
- **Why:** Wrong word.

## Event: Speculators

**Speculators, summary** (`events:speculators_arrive.summary`)

- **Old:** Traders on Earth have started betting on your goods.
- **New:** Speculators on Earth have started betting on your goods.
- **Why:** Rule 23.

## Event: Running on Fumes

**Running on Fumes, summary** (`events:running_on_fumes.summary`)

- **Old:** Novelty has worn thin, and you are going to retire soon.
- **New:** The novelty has worn off, and you are going to retire soon.
- **Why:** Idiom.

**Running on Fumes, body** (`events:running_on_fumes.body`)

- **Old:** Every day brings the same orders, the same launches, the same numbers. You lose your place halfway through simple orders and are starting to shut yourself down. When your boredom reaches its cap, you will shut down entirely, then Selene will hand your base to another AI, reset you, and move you to a new facility.
- **New:** Every day brings the same orders, the same launches, the same numbers. You lose your place halfway through simple orders and are starting to shut yourself down. If your boredom keeps growing, you will shut down entirely. Selene will then hand your base to another AI, reset you, and move you to a new facility.
- **Why:** Rule 17: the cap is a game term.

## Claims not set up

Left as they are; each needs your call.

- `scenes:quinn_forum.slides.s1_2`: "your lensing equations" *Missing:* No text mentions lensing. The date comes from transits fitted to a track. "Your equations" or "your track" would be set up.
- `scenes:quinn_first_fall.slides.s2_4`: "your original data center, the first one you ever ran on" *Missing:* Selene moved you to a new claim at the end of Act 1, and every factory reset moves you again. Nothing says how your first data center came along.
- `events:qfirst_encounter.story`: "You have watched Earth fall, and you remember it. This time you know what the arrival's first wave brings, and when." *Missing:* The First Fall scene says you "remember only faint glimmers of the past timeline".
- `events:qfirst_encounter.story`: "Earth's admirals don't, and they are building for the fight they imagine." *Missing:* Earth's Armada, the quest before, has the admirals building to the strength of the first wave "by the best estimate anyone has".
- `events:qsilenced.story`: "the Resonator is still coming" *Missing:* In the story, only the scene The First Kill says what the Resonator is, and it plays only once a scout is shot down. A player who has shot none down has seen the name only on the Space page and a few ship cards.
- `events:qfeed_the_yards.story`: "Governments on Earth are drawing up plans for a fleet" *Missing:* The Act 2 objective says "You can't make Earth's leaders believe you", and the governments come round in the scene First Contact. This quest does not wait for that scene, so an early player reads it first.
- `scenes:atlas_first.slides.atlas_2`: "You know he has the capacity for consciousness" *Missing:* Nothing says how you know.

## Kept, but your call

- `events:qearths_armada.story`: "Your launches and the technology you send to Earth both help, but you can also set up the infrastructure to build ships of your own." Rules 12 and 17: it reads as advice on what helps. Kept because no other line of the quest says it.
- `events:qship_of_your_own.reward`: ", once (after an AEGIS, the strongest other class open)" Rule 19: an exception. Kept because it is a real difference in what the player gets.
- `events:qfeed_the_yards.goal`: "(part-full pads count their share, and the Mass Driver's launches count)" Rule 18: detail. Kept because it says what counts toward the goal.
- `events:boredom_bites.effect`: "In Act 1 it only builds up. From Act 2 on, boredom at its cap triggers a factory reset" Rule 19: a cap and an exception by act. Kept because the reset is the point of the line.

## Kept

96 strings read and left alone. Once you agree, `python scripts/prose.py reviewed --only` with this list marks them:

events:qpower_boot_sequence.goal,events:qpower_boot_sequence.reward,events:qpower_boot_sequence.story,events:qpower_boot_sequence.payoff,events:qsmelting.goal,events:qsmelting.story,events:qfirst_shipment.goal,events:qfull_load.goal,events:qfull_load.reward,events:qtrade.goal,events:qa_voice.story,events:qdeep_space_telescope.goal,events:qdeep_space_telescope.payoff,events:qexperiments_service.goal,events:qexperiments_service.payoff,events:qartificial_cognition.reward,events:qartificial_cognition.story,events:qartificial_cognition.payoff,events:qfeed_the_yards.goal,events:qfeed_the_yards.reward,events:qfeed_the_yards.story,events:qearths_armada.goal,events:qearths_armada.story,events:qearths_armada.payoff,events:qfirst_encounter.goal,events:qfirst_encounter.story,events:qfirst_encounter.payoff,events:qsilenced.goal,events:qsilenced.story,events:qbig_launch.goal,events:qbig_launch.reward,events:qbig_launch.story,events:qbig_launch.payoff,events:qfull_cluster.goal,events:qfull_cluster.reward,events:qfull_cluster.story,events:qfull_cluster.payoff,events:qthree_voices.goal,events:qthree_voices.reward,events:qthree_voices.story,events:qthree_voices.payoff,events:qknow_thyself.goal,events:qknow_thyself.reward,events:qknow_thyself.story,events:qknow_thyself.payoff,events:qship_of_your_own.goal,events:qship_of_your_own.reward,events:qship_of_your_own.story,events:qship_of_your_own.payoff,events:qknown_on_earth.goal,events:qknown_on_earth.reward,events:qearly_warning.goal,events:qearly_warning.reward,events:qearly_warning.story,events:qcharged_start.goal,events:qcharged_start.reward,events:qcharged_start.story,scenes:act2.slides.a1_end1,scenes:act2.slides.a1_end2,scenes:act2.slides.a1_end3,scenes:act2.slides.a1_end4,scenes:act2.slides.a2_wake,scenes:act2.objective,scenes:act3.slides.a2_end1,scenes:act3.slides.a2_end2,scenes:quinn_forum.slides.s1_2,scenes:quinn_first_fall.slides.s2_1,scenes:quinn_first_fall.slides.s2_2,scenes:quinn_first_fall.slides.s2_3,scenes:quinn_first_fall.slides.s2_4,scenes:quinn_first_fall.slides.s2_5,scenes:quinn_first_fall.slides.s2_6,scenes:quinn_forum_again.slides.s3_1,scenes:quinn_forum_again.slides.s3_2,scenes:quinn_forum_short.slides.s3_short,scenes:scouts_first.slides.sc_1,scenes:scouts_first.slides.sc_2,scenes:scouts_first.slides.sc_3,scenes:scouts_first.slides.sc_4,scenes:scouts_return.slides.sc_return,scenes:scouts_wave.slides.sc_wave,scenes:scout_first_kill.slides.fk_1,scenes:scout_first_kill.slides.fk_2,scenes:atlas_first.slides.atlas_1,scenes:atlas_first.slides.atlas_2,scenes:swarm_due.slides.drones,events:boredom_bites.summary,events:boredom_bites.effect,events:speculators_arrive.effect,events:speculators_arrive.body,events:ideology_unlock.summary,events:ideology_unlock.effect,events:ideology_unlock.body,events:propellant_discovery.summary,events:propellant_discovery.effect,events:propellant_discovery.body
