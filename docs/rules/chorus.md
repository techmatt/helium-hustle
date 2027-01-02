# Chorus Tech (module `chorus`, variant `draft`)

A piece of Act 3 (664; [../arc.md](../arc.md)): each timeline the player spends **cores** on a few very
strong picks. It is a draft to play with: every name and number is a placeholder, in
`content/chorus_tech.json` (each row's `"draft": true`, which no rule reads), the sources' content rows and the
param below. Rulings: [../rulings/chorus.md](../rulings/chorus.md); the page: [../ui/chorus.md](../ui/chorus.md).

## When it opens

- The card The Chorus (`chorus_card`, condition `battle_won`) fires as the timeline after the career's first
  win over the Resonator opens, on its first day, and sets the career flag `chorus_open`. Chorus Tech is open from
  then on, in every later timeline. A game won before this was built opens it on the next day it plays.
- Until then the view sends no panel (`View.chorus` is none), the tile is sent as hidden, the research item and the
  project aren't sent, the Fringe row's slot is an empty one, and a program's line on any of it is locked, "not open yet", and draws no card; only an `if` on that project or research
  reads false, as on any not shown yet (Matt, 472; [programs-readings.md](programs-readings.md)).

## Cores

- **Every source gives one core a timeline, and none repeats** (Matt, Jan 1; 665). The content check holds a project that
  gives cores to one of the timeline's with no `repeat`, research to `lasts_timeline`.
- A timeline's cores are counted, never stored: `start_cores`, plus the `cores` reward of each project completed, plus each
  `cores` effect of the research bought and of the Earth Tech rows reached. The free ones are those less the cost of the
  picks taken.
- **Core Reconstruction** is a project of the timeline's ([projects.md](projects.md)), completed once.
- **Mind-Machine Interface and Grand Synthesis** (666, drafts) are the Humanist's and the Rationalist's rank 15 projects
  ([projects-rows.md](projects-rows.md)).
- **Dismantle CIPHER** (666, a draft) is listed among the sources once he has been met; it can be completed before Chorus Tech opens
  ([cipher.md](cipher.md)).
- **Fringe Core** (665, a draft) is an Earth Tech row, Fringe's, of the kind that exists only once Chorus Tech is open
  ([earth_tech_rows.md](earth_tech_rows.md), *Act 3's rows*).
- **Resonance Theory** (research) is the one item kept for a timeline (`lasts_timeline`): once bought it is
  granted to each later run of the timeline, and it is gone when the timeline ends
  ([research.md](research.md)). Each of its cards says so.
- Cores and picks last through retirements and end with the timeline, however it ends: the picks are in
  `Saga.timeline` (`chorus`, each with the day it was taken and its track), which the end wipes.

## Picks

`Action::ChorusPick {pick, track}`. Each is taken once a timeline and can't be given back. It works from the moment it is
taken; whatever it changes names it "<name> (Chorus Tech)" in its breakdown.

| Effect (`content/chorus_tech.json`) | What it does | Where |
|---|---|---|
| `earth_research_per_day` | Added to Earth's own research before its multipliers, as the Telescope's is | `earth_tech::research_added` |
| `track_rows` | The named open track gains the threshold of row `rows` in points at once and reaches what they come to. Nothing multiplies them and they don't count as Earth Tech made, so no record moves | `earth_tech::leap` |
| `both_sides` | A "Pick one" row reached this timeline, before or after, holds all its parts; there is nothing to choose | `earth_tech::reach` |
| `modifier` | Multiplies its key. `machine_output_mult` is on each building that makes something other than energy or science; `credit_income_mult` (Market Foresight, 666) is on every credit the rules pay but a fixed reward's | [modifiers.md](modifiers.md) |
| `talent_points` | Added to the points Insight and the quests gave | [cortex.md](cortex.md) |
| `building_growth_cut` | Off the price step of every building the flat cuts reach | [buildings.md](buildings.md) |
| `silence_atlas` | His effects, countdown, price and share end; he neither acts nor notices the player until the timeline ends. Insight paid isn't returned | [atlas.md](atlas.md) |

A leap on a track whose rows are all reached is allowed and reaches nothing; the question before it says so.

## Programs

`pick <pick>`, and for one that takes a track `pick leap ahead <track>`, goes as the `pick` line on an Earth Tech row does
([programs-verbs.md](programs-verbs.md)):

| The pick is | Result | Light | In `until done:` |
|---|---|---|---|
| free to take | taken; the line ran | green | the next pass finds it done |
| taken already (a leap: on any track) | done | green | done |
| short of cores | waits: "it waits for one more core" | green | not done: the block goes round |
| a leap on a track not open | waits: "the Fringe track isn't open yet" | green | not done: the block goes round |
| not open (no Chorus Tech) | locked: passed over free, the next line runs the same day | yellow | counts as done |

With the line written twice, or several processors, the first execution takes it and the rest find it done. `3x` is for
commands alone: `3x pick both ways` is red, as `3x pick heavy lift` is. `cores` reads the free cores
([programs-readings.md](programs-readings.md)). Taking a pick by hand ends a hands-free streak; a line's doesn't.

## Actions

- **`chorus_pick`** `{"pick", "track"}`: refused before Chorus Tech opens, for an unknown pick or one already taken, short of
  cores, with a track on a pick that takes none, or with no track or a locked one on a pick that does (`chorus::take`).

## Params

<!-- params:chorus -->
| Param | Baseline | Range | Meaning |
|---|---|---|---|
| `start_cores` | 1 | 0 to 1000 | Placeholder: the cores each timeline starts with, once Chorus Tech is open. |
<!-- /params -->

## Content

`content/chorus_tech.json` (the picks), `content/projects.json` (`core_reconstruction`, `mind_machine_interface`, `grand_synthesis`, `dismantle_cipher`), `content/research.json`
(`resonance_theory`), `content/earth_tech.json` (`fringe_core`), `content/events.json` (`chorus_card`), and `chorus.*` in `content/panels.json`.
