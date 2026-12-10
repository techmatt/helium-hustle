# The arc

A map from the design doc's beats (Acts 1-2 copied in [storyline.md](storyline.md)) to the quests that carry them (`story` and `side` rows in
`content/events.json`; a side quest carries its `beat` id, a chain quest's number comes from its
place in the chain) and their status. It records the current state
only. Status: **aligned** (matches the design), **draft** (the beat's trigger and opens are
in, every mechanic in its simplest form, placeholder numbers and text), **unaligned** (the 042
scaffolding, not yet aligned with the design doc). The rules are in [rules/](rules/README.md):
[events.md](rules/events.md) for quests, [attention.md](rules/attention.md) for the
adversaries, [career.md](rules/career.md) for retirement, [timeline.md](rules/timeline.md) for
Acts 2-5. A chain quest's number (`act.k`, the `k`th quest of its act) is derived at load
(`Content::number_chain`), so a reorder or deletion touches only the chain; numbers are still
written out in docs, code comments, tests and web/scripts: a renumbering greps each moved
number (`git grep -n '\b1\.5\b'`).

The acts are the design doc's five, by name (`content/acts.json`, display only: Story's
chapter bands and the scene cards): Act 1 First Light (1.1), Act 2 The Arrival (2.1 The
Lunar Frontier), Act 3 Convergence (3.1 Catastrophic Success), Act 4 The Vault (4.1 The Vault),
Act 5 Daybreak (5.1 Dyson Sphere). Act 2 follows the design doc's beats as far as phase 1
(216) builds them; past it only the names do: the 042 quests are split across Acts 3-5 as
placeholders (174).

## Act 1: the lunar operation (draft-playable)

Skill: from clicking commands to programs that run a whole run. **Act 1 is one run** (Matt,
288; [rulings/act1.md](rulings/act1.md)): boredom has no cap, no retirement is possible, and
1.7's completion retires the run at once ([rules/career.md](rules/career.md), *Act 1's
end*). The chain is 1.1 to 1.7 in order, each opening one mechanic at a time, and marks
only significant things; 1.a is a side quest that completes beside it, never holds it up,
and gives a permanent reward. A new game can build only Solar Panels and Data Centers. Each chain
quest's transition is a story modal in the UI (its `story` and `payoff` panels in
`content/events.json`, Matt's text; no doc copies them; [rules/events-display.md](rules/events-display.md)). The Opens columns are the design's, by hand; `hh-sim gates` lists what each
quest opens as built (its unlocks, the `requires`, research and projects gated on it). The
conditions' and rewards' numbers are content's (`content/events.json`).

| Beat | Quest (id) | Trigger | Condition | Opens | Status |
|---|---|---|---|---|---|
| 1.1 First Light | `qpower_boot_sequence` | game start | Solar Panels owned | the Buy Science command and the research view (Basic Blueprints shows: the Excavator, Smelter, Launch Pad and Storage Depot; nothing asks for it); done, a launch's Propellant once a career (the first launch's) | aligned |
| 1.2 Smelting | `qsmelting` | 1.1 | a Smelter owned | (pads carry Titanium only while it is active; no reward) | draft |
| 1.3 First shipment | `qfirst_shipment` | 1.2 | one launch carrying titanium | while it is active pads carry Titanium only, and a partial pad launches by hand from its card; done, Advanced Blueprints (Battery, Refinery, Fabricator, Research Lab) goes on sale | aligned |
| 1.4 Full load | `qfull_load` | 1.3 | one launch carrying a full pad of He-3 | (teaches He-3, the claim's real export); the Launch Full Pads command | aligned |
| 1.5 Supply Line | `qtrade` | 1.4 | credits from launches this run (from before the quest's start too) | nothing. Speculators arrive on their own (drawn by credits earned, [attention.md](rules/attention.md)) | draft |
| 1.6 Friends in High Places | `qa_voice` | 1.5 | rank 5 on any ideology axis this run | on start, Geopolitical Intelligence (Fund, the Ideologies panel) and Programming (research, bought once for the career: the Programs view, the full editor; programs, Add to Program and loadouts are open from day 1); done, Overclock Protocols | draft |
| 1.7 Deep Space Telescope | `qdeep_space_telescope` | 1.6 | the Deep Space Telescope global project (Act 1's capstone, four costs: Matt's numbers) | the run retires at once (`act1_end`); Act 2 on a fresh base: the `swarm_revealed` flag, the calendar (2120 in timeline 1), the Timeline view, Earth Tech, ATLAS | draft |
| 1.a Big launch | `qbig_launch` (side) | the `speculators_seen` flag (beside 1.5) | one launch's pay past a threshold | for good: more launch pay (`shipment_credit_mult`) | draft |

**Silent unlocks** (one-off events, re-applied from day 0 of every later run once seen; the
research they reveal waits for each run's own firing):

| When | Event | Opens |
|---|---|---|
| the first Research Lab | `research_lab_built` (flag `research_lab`) | each run: the Self-Maintenance and Extraction research (Regolith Processing, Panel Efficiency, Liquid Cooling: opens Run Simulations) |
| Friends in High Places' start (1.6) | `a_voice_projects` (flag `a_voice`) | the Projects panel and Act 1's global projects: Conditional Logic (opens `if`) and Lunar Cartography |
| speculators' arrival | `speculators_arrive` (flag `speculators_seen`) | the Adversaries panel; each run: the Market Analysis research group (Speculator Analysis softens how much speculators weaken Promote, and opens Speculator Dossier) |
| ATLAS met (Act 2, flag `atlas_met`) | `atlas_arrives` | the Adversaries panel; each run: Threat Forecasting |

**Burnout** is no quest: the first time boredom bites (its phase 2, once a career) the story
event `boredom_bites` is a modal (one paragraph). In Act 1 boredom shows as a plain number
with its daily rate (no cap, no bar), and Running on Fumes doesn't fire. Act 1 has no
calendar. Its end is Act 2's scene (`content/scenes.json` `act2`: the Act 1 ending slides,
the retirement and waking slides, the Act 2 card, then the Countdown), in place of the run
summary.

Placeholder choices (049), all for Matt to keep or replace:

- **Milestones (Matt, Dec 7; 283, replacing the rank-5 major ranks).** 5 / 10 / 15 / 20 per
  axis, one thing each: a rank-5 project, a rank-10 passive, 15 and 20 undesigned. The ranks
  between raise the axis's modifier `m` ([rules/ideology.md](rules/ideology.md), *Milestones*).
- **Techniques.** Speculators: Arbitrage Engines drain every pool a day, and Promote wins back
  demand, weaker the more speculators are here (Speculator Analysis softens that; 310 removed
  Disrupt Speculators). ATLAS (Act 2): appeasement, a daily Insight rate;
  neutralizing him is Act 3+.
- **Retirement.** None in Act 1 but its end's. A gap of `career.gap_days`, simulated day by
  day, the same in every act and unseen at Act 1's end (no calendar yet): ideology scores
  decay by a half-life (`ideology.half_life_days`, longer with 2.b) far shorter than the gap, so a run starts with a small share of the last
  one's scores; adversary Attention decays and their counts fall with it. Retirement
  keeps loadouts, bests and firsts, achievements, quests, global projects, ideology and
  adversaries.
- **Mapped onto what existed.** Self-Maintenance (the lesser boredom measure) is Stress
  Tolerance, in the research category of that name; Daydreaming is the renamed Dream
  Protocols. Market Awareness is a research item, not a quest.

**Achievement candidates** (performance tests, out of the quest line; achievements for them
aren't built yet):

- *Open Horizons*: rank 5 on any axis, a global project, ten years in one run and 100,000
  credits in one run.
- *Signal Detected*: a run of 300 days with no order from the player, only programs (its
  condition, `quiet_days`: [rules/events-conditions.md](rules/events-conditions.md)).

## Act 2: the arrival (phase 1 built, draft)

Act 2 starts when the Telescope (1.7) is finished, on a fresh base: Act 1's run retires at
once. Its story beats are in
[storyline.md](storyline.md); phase 1 (216) builds the loop's spine, and the beats with no
mechanic yet are unbuilt.

**The calendar** ([rules/timeline.md](rules/timeline.md)). Finishing the Telescope starts
it: timeline 1 runs from 2120 (Act 1, uncounted, spans 2100 to 2120), every later timeline
from 2100. A day is a tick and each retirement's gap moves it five years (placeholder). The
swarm arrives on a fixed date, the first day of 2200, the same every timeline: nothing
pushes it. Nothing counts before the Telescope, so a player who never finishes it never
reaches a timeline's end; the discovery is career-long, so every later timeline runs its
calendar whether or not the Telescope (which a timeline's end takes) is rebuilt. From 2160
the swarm's scouts come in waves and Earth builds warships to hunt them, its types
opened by Earth Tech. At the arrival the battle comes in three waves a year apart
([rules/arrival.md](rules/arrival.md); placeholders): Earth falls when its fleet is wiped out
(the temporal reset, after which the timeline records pass down), and the mothership in the
third wave destroyed ends the timeline too, the next one in Act 3 (Matt, message 7409).

**The main quest line holds only what the player must achieve** (Matt, Dec 5; 258;
[rulings/act2.md](rulings/act2.md)): beats that come with time (the countdown, scouts, the
arrival, Dr. Quinn's scenes) are scenes and banners, never quests. The Countdown is Act 2's
objective modal (its text has no date; the date is a UI line under it); the arrival's Drones
text is a modal beat in 2199 (timeline 1). Fleet strength is an estimate
([rules/arrival.md](rules/arrival.md), *Fleet strength*).

| Quest (id) | Condition | Opens | Status |
|---|---|---|---|
| 2.1 The Lunar Frontier `qexperiments_service` | a Proving Grounds (its research, about 250 science) | (Earth Tech runs from Act 2's start: [rules/earth_tech.md](rules/earth_tech.md)) | draft |
| 2.2 Artificial Cognition `qartificial_cognition` | the Artificial Cognition global project (an economic goal, about 2.5 Telescopes; opened by Earth Tech's Society R1 since 289, R2 from 271) | for good: Introspect, Insight and the Cortex ([rules/cortex.md](rules/cortex.md)); the project returns every timeline, +25% Insight while built | draft |
| 2.3 Feed the Yards `qfeed_the_yards` (299) | 50 full pads launched in one timeline (earlier launches count) | for good: launches raise shipyard output | draft |
| 2.4 Earth's Armada `qearths_armada` | Earth's fleet strength at wave 1's (at today's intel; an even fight, 281) | the Ships group (player-built warships, [rules/projects-ships.md](rules/projects-ships.md)) | draft |
| 2.5 First Encounter `qfirst_encounter` | wave 1 beaten (timeline 1's fall is certain, so a later timeline's goal); met early, it skips Armada silently | | draft |
| 2.6 Silence the Resonator `qsilenced` | destroy the mothership (`battle_won`: a timeline ended `won`, the Act 2 ending scene) | Act 3, from the next timeline | draft |
| 2.a Full cluster `qfull_cluster` (side, beside 2.1 on flag `act2`) | 12 research items bought in one run (Matt) | for good: every run starts with some Science | draft |
| 2.b Friends Everywhere `qthree_voices` (side, beside 2.1 on flag `act2`) | career-best rank 5 on each axis, in any runs | for good: ideology decays slower in the retirement gap (`ideology_half_life_mult`) | draft |
| 2.c Know Thyself `qknow_thyself` (side, after 2.2) | 3 talent points spent | for good: one more talent point | draft |
| 2.d A Ship of Your Own `qship_of_your_own` (side, beside 2.4) | one Ships project completed | once: a second ship of that class | draft |

**Act 2's first run opens** (288, what Act 1 no longer has): the first retirement's
`first_retirement` (flag `retired`): the Retirement panel (voluntary retirement), Blueprint
Archive, Foundation Grant and Conditional Logic, and Daydreaming, the boredom research and
Recreation Dome Blueprints (the Dome needs them) once each run's Lab is built; `act2_opened`
(flag `act2`, once the calendar runs): the side quests 2.a and 2.b; Running on Fumes (309,
by the boredom cap Act 2 has); and the three rank-5 ideology projects, together.

The story's beats ([storyline.md](storyline.md)) as built: Pressure valve, Rules, not orders
and Packing light are unbuilt (no boredom sink; the control program and compression ruled
Act 3 or later). Know thyself is Artificial Cognition's project and 2.c. Scouts: from 2160
([rules/scouts.md](rules/scouts.md)), First Contact's slides in timeline 1, a modal at every
later wave. Drones: the arrival (2200, flag `swarm_arrived`), no retirement from then on.
First fall: Dr. Quinn's scene, then the timeline summary. The mothership: wave 3, down 3
vectors.

## Acts 3-5: unaligned with the design doc

The 042 scaffolding: rough mechanics, placeholder numbers and art, and working-draft text
(plain and short, in the story voice of rulings/story-ui.md), kept running so the
autopilot reaches the ending. **Unaligned with the design doc.** Act 3 opens after 2.5
Silence the Resonator: the next timeline after the mothership falls. The false victory's entangled swarm comes
sooner in later timelines (by `entangle_mult`); a super timeline's is its own
`super_arrival_days`.

| Story step | Quest | Opens | Status |
|---|---|---|---|
| Catastrophic Success | 3.1 `qcatastrophic_success`: 400 Earth Tech made in a timeline | | unaligned |
| Rules for Building | 3.2 `qrules_for_building`: 1,000 Earth Tech made in a timeline | none until Act 3 is designed (293: the Meta view and reset plan deleted) | unaligned |
| False Victory | 3.3 `qfalse_victory`: repel the swarm once | a stronger, sooner swarm | unaligned |
| The Vault | 4.1 `qthe_vault`: 2,000 Earth Tech made in a timeline | the Vault view, the Tachyon Condenser | unaligned |
| Filling the Vault | 4.2 `qfilling_vault`: tachyon in the vault | | unaligned |
| Super Timeline | 4.3 `qsuper_timeline`: spend the vault | the Dyson view, Neodymium Mine, Dyson Foundry, the Dyson Sphere | unaligned |
| Dyson Sphere | 5.1 `qdyson_sphere`: complete the Dyson Sphere | | unaligned |
| Overload | 5.2 `qoverload`: the swarm meets the finished sphere | the ending | unaligned |
| Epilogue | 5.3 `qepilogue`, never completed | the game runs on | unaligned |
