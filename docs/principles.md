# Principles: targets and measures

What the game should feel like, as numbers the simulator can check. The targets come from the
design doc (quoted below); the rest is this repo's: the milestones and human models are data in
`configs/sim/`, the players are code (`crates/hh-sim/src/agents/`) with their specs in
`experiments/*.json`, and the judge's cells are `experiments/balance.json`'s. The simulator that
reads them: [simulator.md](simulator.md); its players: [agents.md](agents.md).

## Design principles

- **No benefit tied to the last timeline alone (Matt, Dec 4; 248).** No node, talent, project
  or action gives a benefit that depends only on the immediately preceding timeline without
  carrying into later ones as well; any exception is deliberate. (The timeline records pass
  the best of any timeline, not the last one's.)

## Targets (design doc)

> The first run should take about 30 minutes of real time at mixed speeds: about 800–1,100 ticks
> played well, about 1,500 played casually (1 tick = 1 in-game day; 1x speed = 1 tick a second).
>
> M5–M7 land together, M8–M10 overlap, M11/M12 converge, then M13, then M14. Each run ideally
> reaches one major milestone, with 2–3 real strategy branches open at any point.

Objective design rules (carried from the Godot optimizer): building existence for capability
milestones, events for pipeline outputs, cumulative counters for volume, production-rate
thresholds for scaling, stockpile thresholds only for uncapped resources, and never a stockpile
threshold for a capped, flowing resource. `Milestones::from_json` refuses a stockpile threshold
on a capped resource.

## Milestones

`configs/sim/milestones.json`. Run *n* is the run after *n − 1* retirements; a milestone is met
the first tick its condition holds (checked after every tick and every look), and reported as
its career tick, its run and the run's day (real minutes under a human model). A milestone first seen
in the step that ended a run (a retirement, or what the run's last tick did) counts in the run
it ended, on its last day. What a run's last tick reached and the new run reset (a pile of
credits, a building count) is not seen.

| Id | Name (design) | Measurable definition | Rule | Target |
|---|---|---|---|---|
| M1 | First Light: self-sustaining energy | 2 Solar Panels owned (the quest First Light) | capability | run 1, day 0–350 |
| M2 | First Shipment: full pipeline working | first shipment launched | event | run 1, day 250–700 |
| M3 | Program Awakening: first meaningful automation | 2 Data Centers owned: a second processor (the quest Double Duty asks for it) | capability | runs 1–2 |
| M4 | First Retirement | first retirement (since 288 always Act 1's end, at the Telescope) | event | end of run 1 (its day: run 1's length bands, below) |
| M5 | Positive Credit Flow | credits earned in the run over the last 100 days ≥ 25 a day | rate | runs 2–4 |
| M6 | Speed Becomes Useful: automation + speed synergy | 3 Data Centers owned and credits earned ≥ 100 a day over 100 days | capability + rate | runs 3–5 |
| M7 | Boredom Management: Dream and research extend runs | Dream run once in the career and Class D Theorems bought in the run | event + capability | runs 4–8 |
| M8 | Diversified Trade | 3 different goods launched in one run | event | runs 5–8 |
| M9 | Credit Surplus | 20,000 credits held | stockpile (credits are uncapped) | runs 5–10 |
| M10 | Market Manipulation: Promote active | a Promote run once in the career (310: Disrupt Speculators removed) | event | runs 6–10 |
| M11 | First Major Project (persistent) | a global (`timeline`) project completed | event | run 1 (Act 1 is one run) |
| M12 | Adversary Subverted: speculators managed | an Arbitrage Engine owned | capability | runs 8–15 (design doc; not re-set) |
| M13 | Ideology Influence: rank 3+ in an axis | the career's best rank on any axis ≥ 3 | counter | run 1 (Act 1 is one run) |
| M14 | Timeline Unlocked: Arc 1 → Arc 2 | the quest Deep Space Telescope completed (the swarm's reveal) | event | end of run 1 (Act 1 is one run) |

M11, M13 and M14's targets follow Act 1 as one run (rulings/act1.md, 288: the Telescope's
completion retires run 1, so M4 and M14 fall on the same day), which replaced the three-run
arc and, before it, the design doc's runs 8–20 for Act 1's end. M5–M10's run bands are the
design doc's and predate it. The config's bands for them are still the design doc's; all are
paused (*The judge*), so nothing reads them until the judge is rebased.

**Judgment calls** (candidates; the data may move them):

- **M1** reads "self-sustaining" as the quest First Light's two panels, not an energy-rate
  threshold: at two panels a run's energy runs positive with the opening buildings.
- **M3** reads "meaningful automation" as the second processor, not as a
  program of a given shape: a program is the agent's choice, a processor is the game's.
- **M5** and **M6**'s thresholds (25 and 100 credits a day over 100 days) are guesses at
  "positive" and "useful": M5's is above what one Cloud Compute processor earns, so it needs
  shipping or several processors. Credits earned can't be split between shipments and commands without a
  state change, so the rate counts both.
- **M7** asks for Dream used and Class D bought ("Dream and research"), not for a run
  that actually lasted longer.
- **M8**'s "diversified" is three goods of the four; a launch is seen as its good's market
  revenue rising over a tick, or a ready pad returning after it.
- **M9**'s threshold is set well above what one idle Cloud Compute processor earns in a
  forced-length run, so idling can't meet it.
- **M10** counts use in the career, not both in the same run.
- **M12** reads "speculators managed" as owning the building that removes them; Speculator
  Dossier (a global project since 246) is the other candidate.

## Players and human models

**Sim players play in game time** (Matt's ruling): a player acts whenever a decision is useful
and skips stretches that need none ([agents.md](agents.md#when-it-looks)), so results are ticks
and **decisions** (looks that applied an action), never speed-dependent. The ladder's players:
`random`, `greedy`, `author` and `casual` (labels for the generalist as medium and as
casual: `agents::medium`, `agents::casual`; 221, 433),
`handsoff` (the expert's first runs, then the best known loadout at each reset: how far
automation alone carries a run, [experiments.md](experiments.md#measures)). The skilled
player (the generalist knowing everything, [agents.md](agents.md)) is read apart from the ladder,
not by the judge.

**Human models** (`configs/sim/humans.json`) are a separate, occasional projection of a career
to real minutes: each decision takes `decide_s` seconds, and the gap to the next look plays its
first `burst_after` ticks at `play` speed and the rest at `burst`. Human play is decisions at
1-3x with brief bursts to 5-20x (200x comes later, once programs automate more): `careful`,
`mixed` and `brisk` span that range, slowest to fastest (their speeds: `humans.json`). A
model changes no game;
a human's play log has its own clock (`hh-sim playlog`, `vs-human`), against which a model can
be checked.

## The judge

The balance warnings (`python scripts/warning_checks.py`, `balance:` lines) read the `author`
and `casual` players ([agents.md](agents.md)), on the spec's seeds and career length, real
time under the `mixed` model (`experiments/balance.json`, the judge's one home: its first `humans`
entry is the model; the bands and thresholds are `configs/sim/milestones.json`'s). A check
named in `judge.paused` writes no line: now M2-M14 and `run1` (both run-1 bands), until the
balance work rebases them from Matt's play records (rulings/sim.md, *Judge paused*). A line is
written for:

- a milestone whose median run falls outside its window, or that half or fewer of the seeds
  reached (`judge.late_percent`), or that no seed reached in a career long enough to reach it;
- a run-1 milestone (M1, M2) whose median day falls outside its day window;
- run 1's median length outside its player's band (`run1.ticks` in the milestones file, one
  band for `author` and one for `casual`). The bands were set when boredom ended run 1; since
  288 run 1 ends at the Telescope, so they no longer describe it, and the check stays paused
  (above) until the balance work sets new ones;
- the author's run 1 outside the file's real-minutes band (`run1.minutes`) under `mixed`, or
  not judged because the spec names no human model: paused with the length bands.

The run-1 bands are keyed by the spec's labels: "played well" is `author` (the generalist as
medium), "played casually" `casual`. The real-minutes band is read for the author only: the `mixed` model bursts through every
quiet stretch, so the casual player's long gaps take only a few real minutes a run there,
which says how the model treats a player who leaves the game alone, not how long casual play
takes.

## What limits income

Found by the oracle, a rollout player since removed (rev 3, [011's findings](../experiments/results/011_oracle_planner/README.md#findings-for-the-balance-work));
a balance item starts here:

- **Energy is the late wall.** Every source but Solar Panel opens in Act 2, by an Earth Tech
  row (Fuel Cell Array, Fusion Plant; Buy Energy, a better one with the Microwave Receiver project), and Solar Panel's titanium price soon passes the titanium cap. With
  energy at 0, income topped out short of M6's rate. Programs, Dream and Promote all draw on
  it.
- **Demand stopped binding under Promote.** One processor promoting what ships held He-3 and
  circuits at the demand ceiling; the oracle researched Trade Promotion first in most
  runs. No longer so: each Promote closes only a share of a good's gap to the ceiling, each launch
  lowers it, and speculators divide what is left ([rules/demand.md](rules/demand.md), *Closed
  forms*).
- **Dream stretches a run but no longer holds it:** flat relief is strong in the early
  phases and is outgrown by the escalation ([scaffold.md](scaffold.md), *Flat relief*), so
  even a strong run ends by force.

## Measures

Every game reports (`hh-sim ladder`, [experiments.md](experiments.md#measures)): time to each
milestone in ticks and runs (in real minutes under a human model); run length, decisions and
boredom's share; the share of ticks with nothing to buy; resources sitting at cap and the
production lost to caps; buildings never bought and commands never used; and simulation speed,
native and wasm.
