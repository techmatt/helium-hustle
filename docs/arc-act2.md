# The arc: Act 2

Act 2's part of [the arc](arc.md) (statuses, chain numbering and the acts there): its
beats, quests and what its first run opens. Split from arc.md in 345.

## Act 2: the arrival (phase 1 built, draft)

Act 2 starts when the Telescope (1.8) is finished, on a fresh base: Act 1's run retires at
once. Its story as the game tells it: [storyline.md](storyline.md). The beats themselves are in the
design doc's Storyline tab (linked there); phase 1 (216) builds the loop's spine, and the beats with
no mechanic yet are unbuilt (named at the end of this page).

**The calendar** ([rules/timeline.md](rules/timeline.md)). Finishing the Telescope starts
it: every timeline runs from 2120 (Act 1, uncounted, spans 2100 to 2120). A day is a tick and each retirement's gap moves it eight years (Matt, 358). The
swarm arrives on a fixed date, the first day of 2200, the same every timeline: nothing
pushes it. Nothing counts before the Telescope, so a player who never finishes it never
reaches a timeline's end; the discovery is career-long, so every later timeline runs its
calendar whether or not the Telescope (which a timeline's end takes) is rebuilt. From 2160
the swarm's scouts come in flights and Earth builds warships to hunt them, its types
opened by Earth Tech. At the arrival the battle comes in three waves a year apart
([rules/arrival.md](rules/arrival.md); placeholders): Earth falls when its fleet is wiped out
(the temporal reset, after which the timeline records pass down), and the mothership in the
third wave destroyed ends the timeline too (Matt, message 7409).

**The main quest line holds only what the player must achieve** (Matt, Dec 5; 258;
[rulings/act2.md](rulings/act2.md)): beats that come with time (the countdown, scouts, the
arrival, Dr. Quinn's scenes) are scenes and banners, never quests. The Countdown is Act 2's
objective modal (its text has no date; the date is a UI line under it); The Swarm, on the
fleet in sight, is a modal beat in 2199 (timeline 1). Fleet strength is an estimate
([rules/arrival.md](rules/arrival.md), *Fleet strength*).

| Quest (id) | Condition | Opens | Status |
|---|---|---|---|
| 2.1 The Lunar Frontier `qexperiments_service` | a Proving Grounds (its research, about 250 science) | once: 400 boredom off that run (Matt, 548). (Earth Tech runs from Act 2's start: [rules/earth_tech.md](rules/earth_tech.md)) | draft |
| 2.2 Artificial Cognition `qartificial_cognition` | the Artificial Cognition global project (an economic goal; opened by its Earth Tech row) | for good: Introspect, Insight and the Cortex ([rules/cortex.md](rules/cortex.md)); the project returns every timeline, +25% Insight while built | draft |
| 2.3 Parallel Processing `qparallel_processing` (564) | five programs each run a line that takes a day, on one day | once: 500 Insight (582) | draft |
| 2.4 Letting Go `qletting_go` (564) | in one hands-free run, started after the quest opens (595) and on the startup program: 1,000 credits made, 10 buildings owned | once: 5,000 credits (582) | draft |
| 2.5 Feed the Shipyards `qfeed_the_yards` (299) | 30 full pads launched while it is open (363; earlier launches don't count) | for good: launches raise shipyard output; the Orbital Drydock | draft |
| 2.6 The Base Runs Itself `qbase_runs_itself` (564) | in one such run, started after this quest opens: 10 full pads launched, 25 buildings owned, 5 research items completed. Opens in timeline 1 | once: 1,000 Science (582) | draft |
| 2.7 Busy Skies `qearths_armada` (once a timeline has ended, 602) | Earth's fleet strength at wave 1's (at today's intel; an even fight, 281) | | draft |
| 2.8 First Encounter `qfirst_encounter` | wave 1 beaten, in timeline 1 too by an exceptional fleet (625; its wave 2 always wins); met early, it skips what is left before it, told in one popup | | draft |
| 2.9 Silence the Resonator `qsilenced` | destroy the mothership (`battle_won`: a timeline ended `won`) | nothing: its completion popup, then the ending scene, closing on the card "To be continued", and play goes on (609, 623) | draft |
| 2.a Full cluster `qfull_cluster` (side, beside 2.1 on flag `act2`) | 12 research items bought in one run (Matt) | for good: every run starts with some Science | draft |
| 2.b Friends Everywhere `qthree_voices` (side, beside 2.1 on flag `later_timeline`: from timeline 2) | rank 5 on each axis in one timeline, in any of its runs (489) | for good: ideology decays slower in the retirement gap (`ideology_half_life_mult`) | draft |
| 2.c Know Thyself `qknow_thyself` (side, after 2.2) | 3 talent points spent | for good: one more talent point | draft |
| 2.d A Ship of Your Own `qship_of_your_own` (side, beside 2.1 on flag `ships_opened`, as Earth Tech's first warship class opens the Ships group, in any timeline, 625: [rules/projects-ships.md](rules/projects-ships.md)) | one Ships project completed | once: 2,000 Science (608) | draft |
| 2.e Known on Earth `qknown_on_earth` (side, beside 2.1 on flag `later_timeline`; 501) | rank 5 on all three axes on one day (2.b takes each at its best) | for good: Geopolitical Intelligence owned from day 0 | draft |
| 2.f Early Warning `qearly_warning` (side, beside 2.1 on flag `atlas_met`; 501) | 250 land owned, free and built on (Matt) | for good: Threat Forecasting owned from day 0 | draft |
| 2.g Charged Start `qcharged_start` (side, beside 2.1 on flag `act2`; 501) | 600 Energy held at once (Matt) | for good: every run starts with 100 Energy | draft |
| 2.h Big Launch `qbig_launch` (side, beside 2.1 on flag `act2`; 513) | a full launch, by pad or Mass Driver, at 110% demand or more (586), after the speculators' cut (Matt) | for good: each run's first full launch sells at 125% demand | draft |
| 2.i Electric Sheep `qelectric_sheep` (side, beside 2.1 on flag `retired_in_act2`: from the first retirement within Act 2; 564) | 1,000 boredom relieved in one run, by anything repeatable (Matt) | for good: boredom cap +100 | draft |

**With no main quest open** (609) one line stands in its place, in the quest box and Story: after The Base
Runs Itself in timeline 1, how long until the swarm reaches Earth; after Silence the Resonator, that the
story is to be continued ([rules/events-display.md](rules/events-display.md), *No main quest*).

**Act 2's first run opens** (288, what Act 1 no longer has): the first retirement's
`first_retirement` (flag `retired`): the Retirement panel (voluntary retirement), Blueprint
Archive and Foundation Grant, and Daydreaming, Thought Experiments (Theorize) and
Recreation Dome Blueprints (the Dome needs them) once each run's Lab is built; `act2_opened`
(flag `act2`, once the calendar runs): the side quests 2.a, 2.g and 2.h; Running on Fumes (309,
by the boredom cap Act 2 has); and the three rank-5 ideology projects, together.

The design doc's story beats as built: Pressure valve, Rules, not orders
and Packing light are unbuilt (no boredom sink, control program, or compression). Know thyself is Artificial Cognition's project and 2.c. Scouts: from 2160
([rules/scouts.md](rules/scouts.md)), First Contact's slides at timeline 1's first flight,
a modal at each later timeline's first flight and once a career at a second flight; other
flights only an activity line. The arrival (2200, flag `swarm_arrived`): no retirement from then on.
Timeline 1 falls to wave 2 at the latest (625). First fall: Dr. Quinn's scene, then the timeline summary. The mothership: wave 3, down 3
vectors.
