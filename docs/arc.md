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

Skill: from clicking commands to programs that run whole runs. The chain is 1.1 to 1.6 in order, each opening one mechanic at a time, and marks
only significant things; 1.a, 1.b and 1.d are side quests that complete beside it, never hold it up,
and give permanent rewards. A new game can build only Solar Panels and Data Centers. Each chain
quest's transition is a story modal in the UI (its `story` and `payoff` panels in
`content/events.json`, Matt's text; no doc copies them; [rules/events.md](rules/events.md),
*Story modals*). The Opens columns are the design's, by hand; `hh-sim gates` lists what each
quest opens as built (its unlocks, the `requires`, research and projects gated on it). The
conditions' and rewards' numbers are content's (`content/events.json`).

| Beat | Quest (id) | Trigger | Condition | Opens | Status |
|---|---|---|---|---|---|
| 1.1 First Light | `qpower_boot_sequence` | game start | Solar Panels owned | the Buy Science command and the research view (Basic Blueprints shows: the Excavator, Smelter, Launch Pad and Storage Depot; nothing asks for it); done, a launch's Propellant once a career (the first launch's) | aligned |
| 1.2 First shipment | `qfirst_shipment` | 1.1 | one launch carrying titanium | while it is active pads carry Titanium only, and a partial pad launches by hand from its card; done, Advanced Blueprints (Battery, Refinery, Fabricator, Research Lab) goes on sale | aligned |
| 1.3 Full load | `qfull_load` | 1.2 | one launch carrying a full pad of He-3 | (teaches He-3, the claim's real export); the Launch Full Pads command | aligned |
| 1.4 Supply Line | `qtrade` | 1.3 | credits from launches this run (from before the quest's start too) | nothing. Speculators arrive on their own (drawn by credits earned, [attention.md](rules/attention.md)) | draft |
| 1.5 Friends in High Places | `qa_voice` | 1.4 | rank 5 on any ideology axis this run | on start, Geopolitical Intelligence (Fund, the Ideologies panel) and Programming (research, bought once for the career: the Programs view, the full editor; programs, Add to Program and loadouts are open from day 1); done, Overclock Protocols | draft |
| 1.6 Deep Space Telescope | `qdeep_space_telescope` | 1.5 | the Deep Space Telescope global project (Act 1's capstone, four costs sized from the skilled player's run 3 with its boredom tool and Promote off; progress carries across runs) | Act 2: the `swarm_revealed` flag, the calendar (2120 in timeline 1), the Timeline view, Earth Tech, the rivals | draft |
| 1.a Big launch | `qbig_launch` (side) | the `speculators_seen` flag (beside 1.4) | one launch's pay past a threshold | for good: more launch pay (`shipment_credit_mult`) | draft |
| 1.b Full cluster | `qfull_cluster` (side) | the `research_lab` flag (beside 1.3) | 12 research items bought in one run (Matt) | for good: every run starts with some Science | draft |
| 1.d Three voices | `qthree_voices` (side) | 1.5 | career-best rank 5 on each axis, in any runs | for good: ideology decays slower in the retirement gap (`ideology_half_life_mult`) | draft |

**Silent unlocks** (one-off events, re-applied from day 0 of every later run once seen; the
research they reveal waits for each run's own firing):

| When | Event | Opens |
|---|---|---|
| the first Research Lab | `research_lab_built` (flag `research_lab`) | each run: the Self-Maintenance and Extraction research (Regolith Processing, Panel Efficiency, Liquid Cooling: opens Run Simulations) |
| Friends in High Places' start (1.5) | `a_voice_projects` (flag `a_voice`) | the Projects panel and the first global projects: Blueprint Archive, Conditional Logic (opens `if`), Lunar Cartography, Foundation Grant |
| the first retirement | `first_retirement` (flag `retired`) | the Projects panel with Blueprint Archive, Conditional Logic and Foundation Grant if Friends in High Places hasn't opened them, Daydreaming and the boredom research and Recreation Dome Blueprints (the Dome needs them) once each run's Lab is built, the Retirement panel (voluntary retirement) |
| speculators' arrival | `speculators_arrive` (flag `speculators_seen`) | the Adversaries panel; each run: the Market Analysis research group (Speculator Analysis opens Disrupt Speculators) |
| rivals' arrival (Act 2) | `rivals_arrive` (flag `contest_claims`) | Contest Claims |

**Burnout** is no quest: the first time boredom bites (its phase 2, once a career) the story
event `boredom_bites` is a modal, and every forced retirement's summary modal says why the AI
retired and that years passed. Boredom runs from day 1 with its meter shown. Act 1 has no
calendar.

Placeholder choices (049), all for Matt to keep or replace:

- **Major ranks (rank 5).** Nationalist: none (open, Matt's; 162 removed burst cancellation). Humanist: Dream costs
  only its energy (no He-3). Rationalist: none for now (130). The ranks
  between raise the axis's modifier `m` ([rules/ideology.md](rules/ideology.md)).
- **Techniques.** Speculator disruption: *Disrupt Speculators*, open once Speculator Analysis
  is researched, drives out one speculator per execution.
  Anti-rival (Act 2): *Contest Claims* clears the rivals' Attention and crews (the neutralize stub).
- **Retirement.** A gap of `career.gap_days`, simulated day by day, the same in every act and
  unseen in Act 1 (no calendar): ideology scores decay by a half-life (`ideology.half_life_days`,
  longer with 1.d) far shorter than the gap, so a run starts with a small share of the last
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
  condition, `quiet_days`: [rules/events.md](rules/events.md)).

## Act 2: the arrival (phase 1 built, draft)

Act 2 starts when the Telescope (1.6) is finished. The design doc's beats are in
[storyline.md](storyline.md); phase 1 (216) builds the loop's spine, and the beats with no
mechanic yet are unbuilt. Quest numbers come from the chain, not the beats.

**The calendar** ([rules/timeline.md](rules/timeline.md)). Finishing the Telescope starts
it: timeline 1 runs from 2120 (Act 1, uncounted, spans 2100 to 2120), every later timeline
from 2100. A day is a tick and each retirement's gap moves it five years (placeholder). The
swarm arrives on a fixed date, the first day of 2200, the same every timeline: nothing
pushes it. Nothing counts before the Telescope, so a player who never finishes it never
reaches a timeline's end; the discovery is career-long, so every later timeline runs its
calendar whether or not the Telescope (which a timeline's end takes) is rebuilt. From 2160
the swarm's scouts come in waves and Earth builds warships to hunt them (beat 2.5), its types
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
| 2.2 Artificial Cognition `qartificial_cognition` | the Artificial Cognition global project (an economic goal, about 2.5 Telescopes) | for good: Introspect, Insight and the Cortex ([rules/cortex.md](rules/cortex.md)); the project returns every timeline, +25% Insight while built | draft |
| 2.3 Earth's Armada `qearths_armada` | Earth's fleet strength at half of wave 1's (at today's intel) | | draft |
| 2.4 First Encounter `qfirst_encounter` | wave 1 beaten; opens only after Earth's first fall (timeline 1's is certain), so a later timeline's goal; until then no main quest is open | | draft |
| 2.5 Silence the Resonator `qsilenced` | destroy the mothership (`battle_won`: a timeline ended `won`, the Act 2 ending scene) | Act 3, from the next timeline | draft |

The design doc's beats (numbered as in [storyline.md](storyline.md), not as quests) as built: 2.2 Pressure valve, 2.6 Rules, not orders and 2.9 Packing
light are unbuilt (no boredom sink; the control program and compression ruled Act 3 or
later). 2.4 Know thyself is 2.2's project. 2.5 Scouts: from 2160 ([rules/scouts.md](rules/scouts.md)),
First Contact's slides in timeline 1, a modal at every later wave. 2.7 Drones: the arrival
(2200, flag `swarm_arrived`), no retirement from then on. 2.8 First fall: Dr. Quinn's scene,
then the timeline summary. 2.10 The mothership: wave 3, down 3 vectors.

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
| Rules for Building | 3.2 `qrules_for_building`: 1,000 Earth Tech made in a timeline | the Meta view (reset plan) | unaligned |
| False Victory | 3.3 `qfalse_victory`: repel the swarm once | a stronger, sooner swarm | unaligned |
| The Vault | 4.1 `qthe_vault`: 2,000 Earth Tech made in a timeline | the Vault view, the Tachyon Condenser | unaligned |
| Filling the Vault | 4.2 `qfilling_vault`: tachyon in the vault | | unaligned |
| Super Timeline | 4.3 `qsuper_timeline`: spend the vault | the Dyson view, Neodymium Mine, Dyson Foundry, the Dyson Sphere | unaligned |
| Dyson Sphere | 5.1 `qdyson_sphere`: complete the Dyson Sphere | | unaligned |
| Overload | 5.2 `qoverload`: the swarm meets the finished sphere | the ending | unaligned |
| Epilogue | 5.3 `qepilogue`, never completed | the game runs on | unaligned |
