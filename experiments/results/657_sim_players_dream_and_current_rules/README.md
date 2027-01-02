# 657: the sim players learn the weaker Dream and the other recent rules

**The newest full read is [659's](../659_sim_players_plan_timelines/README.md)**: 658 changed the rules after this one (Warn Earth, a slower alert, flatter yards, ship prices in their
rows), so no number here compares with 659's. What still holds here is why the players play as they do: the parts read separately, and the check of each rule since 601.

Rules revision 291. The players: [generalist.md](../../../docs/generalist.md) and the pages it links. What each tier does differently since:

- **Every tier, on every axis, dreams 0.6 to 0.8 times a day and builds Meditation Gardens.** At most two processors run Dream, from a third of the
  boredom cap. Before, a Nationalist dreamed 1 to 2 times a day with no Garden, and a Humanist or Rationalist was held to one processor and dreamed under 0.5.
- **No tier begins a ship whose goods can't come in time.** It shows most in casual, whose credits stranded in unfinished ships fell from about 100,000 to between 18,000 and 35,000 a timeline from the second on.
- **Loads are estimated in whole units,** as they are taken. This reads level.

## What it gave

Old against new players on the same rules, paired on fresh seeds: 8975-9022 for the Nationalist (4 timelines), 8975-8998 for the other axes (3). Fleet strength, new less old, timelines 1 / 2 / 3 / 4:

| Axis | Skilled | Medium | Casual |
|---|---|---|---|
| Nationalist | +15 / +29 / +38 / +38 | +10 / +28 / +34 / +38 | +2 / +8 / +10 / +11 |
| Humanist | +8 / +43 / +37 | +4 / +21 / +20 | +10 / +18 / +17 |
| Rationalist | +14 / +39 / +42 | −2 / +39 / +47 | +10 / +18 / +17 |

SE 1 to 2.3 as a Nationalist (skilled's timeline 4: 3.0), 1.5 to 3.7 on the others. Skilled earned 27 to 42% more credits from timeline 2 on.

- **No tier is weaker, but for one cell:** casual Nationalist's credits in timeline 4, −11,900 of 669,000 (1.8%), while its fleet gains 10.7. On the tuning seeds the
  arm that added the ship rule alone took 14,000 to 15,000 credits from casual in timelines 2 and 3 (SE 6,000 and 9,000) and gave 5 and 7 fleet.
- **The tiers are in order** in every timeline, by 35 and 69 fleet or more from timeline 2 on.
- **Two Dreams at most is the best count for a skilled Humanist** in every timeline read. One fewer shortens runs by 750 to 860 days; one more lengthens them by up to 525, but costs
  more energy and work than the days earn.
- **Dream reads almost the same on each axis:** skilled dreams 0.68 to 0.81 times a day with 2.5 to 4.4 Gardens.
- **Longer runs still pay.** Retiring sooner lost fleet on both axes tried.

The full tables (play, credits and Insight, the fleet's three parts, every measure that moved): `git show aa182141:experiments/results/657_sim_players_dream_and_current_rules/README.md`, or
`read.py DIR` on the kept files (conductor's `kept/helium-hustle/657_sim_players_dream_and_current_rules/657/`).

## The parts, read separately

Seeds 7815-7838 (spent), 24 careers an arm, 3 timelines. Fleet strength against the row's other side, timelines 1 / 2 / 3; SE 1.5 to 3.5 for skilled, about 1.5 for casual.
Each row changes one thing, on the tree of its time.

| Part | Player | Fleet, timelines 1 / 2 / 3 | Kept |
|---|---|---|---|
| Dream for every axis, two at most, a Garden before a Dome, against the old player | skilled Nationalist | +10 / +31 / +43 | yes |
| the same | medium Nationalist | +9 / +28 / +41 | yes |
| the same | casual Nationalist | +3 / +3 / +2 | yes |
| At most two Dreams, against one | skilled Humanist | −1 / +46 / +37 | two |
| At most three, against two | skilled Nationalist | −4 / −13 / −27 | two |
| At most eight, against two | skilled Humanist | −6 / −33 / −47 | two |
| At most one, against two | casual Nationalist | −9 / −17 / −9 | two |
| Starting at 15% of the cap, against 33% | skilled Nationalist; Humanist | −4 / −11 / −14; +3 / −5 / −15 | 33% |
| Starting at 60% | skilled Nationalist; Humanist | +1 / −44 / −35; 0 / −35 / −38 | 33% |
| Retiring by hand at 75% of the cap | skilled Nationalist; Humanist | −23 / −23 / −15; −20 / +2 / −12 | never |
| Boredom priced at half | skilled Nationalist | −11 / −25 / −12 | as it was |
| Boredom priced half again dearer | skilled; casual | −7 / −19 / −18; −3 / +8 / +8 | as it was: with the next row it adds nothing to casual |
| No ship begun whose goods can't come in time | casual | +1 / +5 / +7 | yes |
| the same | medium; skilled | −2 / −1 / +2; +2 / +3 / 0 | yes |
| More makers of the good a paid ship waits on, and a higher daily rate | casual; medium; skilled | −1 / +2 / +1; +1 / −2 / 0; −3 / −2 / −3 | no: skilled earned 169,000 credits less in timeline 2 |
| Loads estimated in whole units | skilled Nationalist | −3 / +2 / −3 | yes, as the rule is |
| Casual given medium's daily energy; what a maker saves; rank 3 | casual | 0 / +1 / +1; −6 / −5 / −2; −3 / −6 / −6 | no |

## The other changes since 601

| Change | What the players do now | Right? | Changed |
|---|---|---|---|
| 635: stronger talents | Skilled takes War Footing second, then the Rhetoric and Logistics ends; medium and casual the plain order. Golden Words early, Lean Grid, Launch Day and the Humanist's Lucid Dreams were each moved forward for skilled: −8 / −28 / −34, 0 / −12 / −18, −7 / −18 / −22 and −7 / −11 / −35. Medium's two: within 1 to 2 SE. | yes | nothing |
| 635: what a talent point returns (`POINT_RETURNS`, 6%) | At 3% skilled loses 16 and 26 fleet in timelines 2 and 3; at 12% +5 and −11. Medium moves under 3 SE either way. | yes | nothing |
| 635: ideology starts Act 2 at 0 | No plan counts on a carried score: a run funds to its rank from what it has. The Humanist's rank 3 against none: −2 / −13 / +3 fleet, but 44,000 to 150,000 more credits; against rank 5: 0 / −8 / +3. The Rationalist's 5 against 3: 0 / +10 / +19. | yes; the Humanist's rank 3 is mixed (timeline 2's 13 is over 4 SE), kept for the credits | nothing |
| 625: own ships follow Earth Tech | The first class opens about 2165; until then credits go to the base. Skilled steers Aerospace to the Mass Driver, then Industry. Industry alone: −2 / +4 / −2; Industry and Aerospace: −1 / −2 / −5. But any open class was begun, whether or not its goods could come: casual ended 19 to 21 timelines in 24 with a Cutter paid in credits and short of propellant. | steering yes, choosing no | a class is begun only when its goods can come in time |
| 608, 634, 654: scouts stay, fly a table, finer ranks | Nothing reads a scout's flight, its leaving or a rank's size. The one intel number is the Swarm Jammer's worth (`FLAG_STRENGTH`), far along Fringe's track, of which no career reached even the first row. | yes | nothing |
| 613, 641: the Foundation Grant's energy, 6,000 | Funded first in every timeline (Matt, 538), and done in every career by 2125 (casual's timeline 1: 2134). | yes, as ruled | nothing |
| 613: the Laser Uplink's energy, 8,000 | Skilled completes it in 44 of 48 first timelines and in every later one, casual in nearly every later one, medium never. For skilled, never funding it reads −3 / −1 / +2 fleet and −33,000 / −24,000 / +26,000 credits, each about 2 SE or less. | level: nothing gained that shows | nothing |
| 627: no speculators before the third launch | No engine in any timeline's first run, in 576 timelines: an engine is priced by the crowd it meets, and there is none. | yes | nothing |
| 651: loads in whole units | Two estimates lost the fraction: the load lines counted part of a unit on hand as a load, and the load research's worth kept its fraction. | no | both round down |
| 606, 608, 612 to 645: the rest | Nothing else changes best play: Earth's science, no time limit, the Treaty's order, a program's energy reading, the ship price, text and saves. | yes | nothing |

## Balance suggestions

Suggestions only (Matt, Jan 1); [659](../659_sim_players_plan_timelines/README.md) read the first three again on newer rules, and its list replaces these.

1. **Own ships cheaper** (×1.5 → ×1.3): 659's first suggestion, with a price read.
2. **Alert for every axis:** withdrawn by 659, as Warn Earth closed the gap.
3. **A way for casual to grow,** each unbeaten wave 1 making the next timeline's about 5% weaker: still open, 659's fourth.
4. **The Laser Uplink worth its price: back to 2 Earth Tech a day (1 since 613).** Never building it cost skilled nothing that shows, at 6,000 credits, 400 circuits and 8,000 energy. Whether 2 is
   enough wasn't read.
