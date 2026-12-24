# The arc

A map from the design doc's beats (Acts 1-2 copied in [storyline-beats.md](storyline-beats.md)) to the quests that carry them (`story` and `side` rows in
`content/events.json`; a side quest carries its `beat` id, a chain quest's number comes from its
place in the chain) and their status. It records the current state
only. Status: **aligned** (matches the design), **draft** (the beat's trigger and opens are
in, every mechanic in its simplest form, placeholder numbers and text), **unaligned** (the 042
scaffolding, not yet aligned with the design doc). The rules are in [rules/](rules/README.md):
[events.md](rules/events.md) for quests, [speculators.md](rules/speculators.md) and
[atlas.md](rules/atlas.md) for the adversaries, [career.md](rules/career.md) for retirement, [timeline.md](rules/timeline.md) for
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
| 1.4 Full load | `qfull_load` | 1.3 | one launch carrying a full pad of He-3 | (teaches He-3, the claim's real export); the Launch Pads command | aligned |
| 1.5 Supply Line | `qtrade` | 1.4 | credits from launches this run (from before the quest's start too) | nothing. Speculators come on their own (in waves sized by credits earned, [speculators.md](rules/speculators.md)) | draft |
| 1.6 Friends in High Places | `qa_voice` | 1.5 | rank 5 on any ideology axis this run | on start, Geopolitical Intelligence (Fund, the Ideologies panel) and Programming (research, bought once for the career: the Programs view, the full editor; programs, Add to Program and loadouts are open from day 1) | draft |
| 1.7 Deep Space Telescope | `qdeep_space_telescope` | 1.6 | the Deep Space Telescope global project (Act 1's capstone, four costs: Matt's numbers) | the run retires at once (`act1_end`); Act 2 on a fresh base: the `swarm_revealed` flag, the calendar (2120 in timeline 1), the Timeline view, Earth Tech, ATLAS | draft |
| 1.a Big launch | `qbig_launch` (side) | the `speculators_seen` flag (beside 1.5) | one launch's pay past a threshold | permanent: launch pads hold 20% more cargo (`pad_capacity_mult`, 357) | draft |

**Silent unlocks** (one-off events, re-applied from day 0 of every later run once seen; the
research they reveal waits for each run's own firing):

| When | Event | Opens |
|---|---|---|
| the first Research Lab | `research_lab_built` (flag `research_lab`) | each run: the Self-Maintenance and Extraction research (Regolith Processing, Panel Efficiency, Liquid Cooling: opens Run Simulations) |
| Friends in High Places' start (1.6) | `a_voice_projects` (flag `a_voice`) | the Projects panel and Lunar Cartography |
| Programming owned | none (its flag) | the Conditional Logic research (opens `if`; 348: never before the Programs view) |
| the first speculator wave | `speculators_arrive` (flag `speculators_seen`) | the Adversaries panel; each run: the Market Analysis research group (Speculator Analysis makes each Arbitrage Engine remove more speculators, and opens Speculator Dossier) |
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
- **Techniques.** Speculators: Arbitrage Engines remove some from every market a day (more with
  Speculator Analysis), Speculator Dossier spaces their waves out, and Promote answers
  your own launches: it raises a good's demand level and leaves its speculators. ATLAS (Act 2):
  appeasement, an Insight price per action;
  neutralizing him is Act 3+.
- **Retirement.** None in Act 1 but its end's. A gap of `career.gap_days`, simulated day by
  day, the same in every act and unseen at Act 1's end (no calendar yet): ideology scores
  decay by a half-life (`ideology.half_life_days`, longer with 2.b) far shorter than the gap, so a run starts with a small share of the last
  one's scores; ATLAS's cycle runs on. Retirement
  keeps loadouts, bests and firsts, achievements, quests, global projects, ideology and
  ATLAS; the markets and their speculators start fresh.
- **Mapped onto what existed.** Self-Maintenance is a research category (Daydreaming, the
  renamed Dream Protocols, and Thought Experiments among it; its lesser boredom measure,
  Stress Tolerance, went in 361). Market Awareness is a research item, not a quest.

**Achievement candidates** (performance tests, out of the quest line; achievements for them
aren't built yet):

- *Open Horizons*: rank 5 on any axis, a global project, ten years in one run and 100,000
  credits in one run.
- *Signal Detected*: a run of 300 days with no order from the player, only programs (its
  condition, `quiet_days`: [rules/events-conditions.md](rules/events-conditions.md)).

## Act 2: the arrival (phase 1 built, draft)

The calendar, the main quest line (2.1-2.6) and side quests (2.a-2.d), what Act 2's first run
opens and the story's beats as built: [arc-act2.md](arc-act2.md).

## Acts 3-5: unaligned with the design doc

The 042 scaffolding: rough mechanics, placeholder numbers and art, and working-draft text
(plain and short, in the story voice of rulings/story-ui.md), kept running so the
autopilot reaches the ending. **Unaligned with the design doc.** Act 3 opens after 2.6
Silence the Resonator: the next timeline after the mothership falls. The false victory's entangled swarm comes
sooner in later timelines (by `entangle_mult`); a super timeline's is its own
`super_arrival_days`.

| Story step | Quest | Opens | Status |
|---|---|---|---|
| Catastrophic Success | 3.1 `qcatastrophic_success`: 400 Earth Tech made in a timeline (a threshold from before 255/258's track rescale, waiting on Act 3's design) | | unaligned |
| Rules for Building | 3.2 `qrules_for_building`: 1,000 Earth Tech made in a timeline (threshold predates 255/258's rescale) | none until Act 3 is designed (293: the Meta view and reset plan deleted) | unaligned |
| False Victory | 3.3 `qfalse_victory`: repel the swarm once | a stronger, sooner swarm | unaligned |
| The Vault | 4.1 `qthe_vault`: 2,000 Earth Tech made in a timeline (threshold predates 255/258's rescale; waits on Act 3's design) | the Vault view, the Tachyon Condenser | unaligned |
| Filling the Vault | 4.2 `qfilling_vault`: tachyon in the vault | | unaligned |
| Super Timeline | 4.3 `qsuper_timeline`: spend the vault | the Dyson view, Neodymium Mine, Dyson Foundry, the Dyson Sphere | unaligned |
| Dyson Sphere | 5.1 `qdyson_sphere`: complete the Dyson Sphere | | unaligned |
| Overload | 5.2 `qoverload`: the swarm meets the finished sphere | the ending | unaligned |
| Epilogue | 5.3 `qepilogue`, never completed | the game runs on | unaligned |
