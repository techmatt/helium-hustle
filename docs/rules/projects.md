# Projects (module `projects`, variant `drain`)

Projects are large builds funded a little each day: the player sets, per project and
resource, how much the project takes per day, and it completes once every cost is paid.
A row's scope says how long its progress and completions last. Funding drains after
programs and buildings run, step 8 of [the day](README.md#the-day). The Ships group and
excess production funding projects: [projects-ships.md](projects-ships.md).

## Rules

**Scope** (`scope` on the row), where progress and completions live:

- No `run` scope (Matt, 246: every project lasts the timeline; run-long upgrades are
  research): a row naming it fails to load.
- `timeline` (*global projects* to the player): in the career, kept across retirements, cleared at a
  timeline's end unless a super timeline follows ([timeline.md](timeline.md)).
- `forever`: kept through every timeline end, progress and completions both (271: Fringe
  R9's "100 starting science" and R4's Bootstrap, each no longer offered once completed).

Funding rates always live in the run: every project's rates are zero at the start of each
run, so a `timeline` project must be funded again after a retirement (its progress stays).

**Unlocked** (fundable): its `unlock` holds, and it is not done (a repeatable project is
never done). `unlock` is an events condition ([events-conditions.md](events-conditions.md); `all_of`
is refused), so one set of conditions serves quests and projects. Today's rows use:

| `unlock` | Holds when |
|---|---|
| `project_enabled` | an event's `enable_project` enabled the project this run (seen events re-apply at run start) |
| `ideology_rank` | never in Act 1 (288: the three rank-5 projects open together from Act 2's first run; the Ideologies card's rank-5 milestone reads "Opens the X project in Act 2" meanwhile). Then opened and held (Matt, 246): this timeline's best rank on `axis` (the career's best, which a timeline's end clears; recorded at step 14, so the day after) reached `rank`, and the run's rank on it now is at least `rank / rank_fund_divisor` (2) rounded down. The faction projects open at 5 and fund at 2 or more in any run of the timeline, the opening run included; a new timeline must reach 5 again. The card says both ranks |
| `quest_active` | the quest is active now or completed in any run |
| `research_completed` | the item is bought this run ([research.md](research.md)) |
| `flag_set` | the flag holds: a career flag, or a live `flag` reward's (below) |
| `earth_tech` | the timeline holds the Earth Tech upgrade or picked part `tech` (every project a row opens: [earth_tech_rows.md](earth_tech_rows.md)) |
| `all_now` | the Ships group (299): Earth's Armada active or done, and `earth_builds` (Earth builds the class this timeline) or AEGIS's `earth_tech` |

**Cost and the most a day.** The first completion costs `costs`. A repeatable row
(`repeat: {cost_growth}`) multiplies every cost by `cost_growth` once per completion so
far (`Fx::pow_int`, no float). A titanium or science cost is ÷ the Cortex's
`project_titanium_mult` or `project_science_mult` ([cortex.md](cortex.md), *Effects*). **The funding cap:** a project takes at most
`credits_per_day` credits a day and at most `other_per_day` of each other resource (params;
raisable later by unlocks). A row with a deliberate `min_days` (none today) also caps each
rate at its current cost over those days, rounded up a step.
So a run's stockpile can't be dumped into a project on its last day.

**Drain** (each day, projects in file order). For each project with any rate set that is
unlocked, for each resource it has a rate on (in id order):

`take = max(0, min(rate, cost − progress, stock))`

where `stock` is the resource on hand at that moment (a hair below zero counts as zero).
The take is removed from stock (counted as the day's use, which [achievements.md](achievements.md)
reads) and added to progress. A short resource is taken partially; a met cost takes
nothing. A project that is locked keeps its rates but takes nothing. A take short of its
want is kept until the next drain (`project_short`): the **actual rate** the Projects panel
shows beside the set one, and the rate `days_to_done` ("Done in N days") counts.

**Completion.** After its drain, a project whose progress meets every cost completes: its
completion count in its scope rises by one, its progress starts over at zero, its
`starting_research` items count as bought at once, and the career log records it. A project done for good (no `repeat`)
drops its rates and is no longer unlocked; a repeatable one keeps its rates and goes on at
the grown cost.

**Rewards** (`rewards` on the row, a list), live while the project has completed at
least once in its scope (`timeline`: every later run of the timeline), and only then: a project's effects never outlive its completion, so after a
timeline's end a global project is offered again and re-funding it brings them back. A repeatable row's numeric rewards stack per completion, adding (the
bonus-stacking ruling): `n` completions of a ×`v` multiplier give `1 + (v − 1) × n` (floored
at 0), and `n` times each starting building; the others live once (no row repeats yet):

- `starting_buildings`: free bonus buildings at the start of every run, free extras (Matt,
  130): owned and running, so every building count (quest conditions, research shown at a
  count) includes them, but not counted in their price curve, outside the average price
  paid, and sold for no refund ([career.md](career.md), [buildings.md](buildings.md)). A
  scenario's completed projects grant them too.
- `modifier`: a modifier `key` multiplied by `value` ([Modifiers](README.md#modifiers)).
- `flag`: a flag held while live (not a career flag: a timeline's end takes it), read
  wherever a flag is (`flag_set` conditions, flag requirements, `logic_if`), and `text`,
  what the card says it gives.
- `starting_research`: research items counted as bought at completion and from day 0 of
  every run while live ([research.md](research.md)).
- `earth_tech_per_day`: `amount` × completions a day to Earth Tech `track` while it is
  open, gap days too, not counted as made ([earth_tech.md](earth_tech.md); 248).
- `ship`: one warship of type `ship` joins the timeline's fleet at Earth at each
  completion (a repeatable row's every one, 299), not rebuilt if lost ([scouts.md](scouts.md); 248, AEGIS).
- `boredom_modifiers`: `base_rate_mult` multiplies boredom growth (stacking as a
  multiplier, [boredom.md](boredom.md)); `command_boredom` replaces the named commands' flat
  boredom per execution ([commands.md](commands.md)).
- (283) `command_costs`: each execution of `command` also costs `costs` while completed,
  added before the command's factors ([commands.md](commands.md)); `sell_excess`: at the
  day's clamp, `resource` past its cap sells for `credits` each, paid as income (the credit
  factors and Attention as any credit, [economy.md](economy.md)); `keep_research`: each run
  starts owning every research the career bought this timeline (`career.researched`,
  [research.md](research.md)).
- `research_discount`: research bought in an earlier run (career-wide) costs `mult` of its
  price, only research of `category` (a research row's) when it names one, any when null
  ([research.md](research.md)).
- (271) `demand_mult`: `good`'s demand at launch × `value` ([shipments.md](shipments.md));
  `demand_nudge`: `amount` added to every good's promote a day ([demand.md](demand.md));
  `starting_resources`: `resources` added at every run's start ([career.md](career.md)).

A building gated on a project (`requires: {"type": "project"}`, [buildings.md](buildings.md))
follows the project's scope: it is buildable while the project counts as completed, so a
timeline's end takes it away with the completion. The Microwave Receiver is gated so, on
Earth Grid Expansion (Industry row 6's project; 283: Act 1 has no Buy Power). (Fuel Cell Array is gated on the `electrochemistry` flag,
an Industry Earth Tech row's since 248, a pick of it since 289.) Every Act 2 project is timeline-scoped (Matt, Dec 4).

**What the player sees.** Each project's view carries its unlock and its rewards as text,
written by the engine from the row (a gated building shows as "Opens ..."); the Projects
panel shows only projects that can be funded now (no locked or finished one-off cards,
docs/rulings/ui.md), and names no timeline before the swarm's reveal (its global section
reads "Global" until then). A funded one shows its days to
done: the most, over its costs still owed, of owed / rate rounded up (stock aside), none
while an owed cost has no rate. The Stats panel lists every live project reward. The view's
`project_done` lists this run's completions from the career log (day, which completion in
its scope, its rewards, and what that completion cost: the cost after the completions
before it); the UI pops each up and lists it in Events (rulings/story-ui.md, *Popups*).

## Actions

- **`set_project_rate`** `{"type": "set_project_rate", "project": <id>, "resource": <id>,
  "rate": <Fx>}`: sets how much of a resource the project takes per day; 0 removes the
  rate. Refused for an unknown project, one not unlocked (locked or done), a
  resource not among its costs, or a rate below 0 or above that resource's most a day.

A program's `fund <project> [N | all]` line sets the same rates, one N on every cost (each
capped at its resource's most); a project not open (or completed) makes it fail
([programs.md](programs.md)).

## Params

<!-- params:projects -->
| Param | Baseline | Range | Meaning |
|---|---|---|---|
| `credits_per_day` | 30 | 0.000001 to 1000000 | The most credits a project takes a day. |
| `other_per_day` | 10 | 0.000001 to 1000000 | The most of each other resource a project takes a day. |
| `rank_fund_divisor` | 2 | 1 to 100 | A project opened at ideology rank N funds at rank N over this, rounded down. |
<!-- /params -->

## Content

`content/projects.json`: 31 rows (eight Ships-group classes: [projects-ships.md](projects-ships.md); the Dyson Sphere: draft, [timeline.md](timeline.md)),
all `timeline` but three `forever`: Fringe's starting science, Bootstrap (293, Fringe R4 since 295; its `bootstrap` flag:
[programs-verbs.md](programs-verbs.md)) and, since 278, Conditional Logic
(program unlocks last a lifetime). Each has `scope`, `unlock`, `costs`,
`rewards` (only the Ships group's classes repeat; no row has `min_days`). Draft rows (049): Conditional Logic (1,000 credits and 500 science;
its reward the `logic_if` flag that opens `if`, [programs.md](programs.md)) and the
Deep Space Telescope, Act 1's capstone (offered once quest 1.7 is active; its first
completion completes 1.7 and ends Act 1's one run, [career.md](career.md); rebuilt each
timeline, at the same cost, for its placeholder passive, `science_output_mult` and
`nationalist_growth_mult` ×1.1, and only that: the calendar runs without it, and what 1.7
opened stays: [timeline.md](timeline.md)). **The Telescope's costs** (Matt's; a capstone may
take four or five resources, any other project at most three): 10,000 credits, 500
titanium, 500 circuits and 500 science; no minimum ([rulings/projects.md](../rulings/projects.md)).
In a rebuild its progress carries across a timeline's runs. **Artificial Cognition** (258, Act 2's economic goal, offered while Earth Tech's Society R1
is held, R1 since 289, R2 from 271: 25,000 credits, 1,000 titanium, 1,000 circuits, 2,000 science, about 2.5 Telescopes):
its first completion completes 2.2, whose `introspect` flag opens the Cortex for good
([cortex.md](cortex.md)); rebuilt each timeline for `insight_yield_mult` ×1.25. Blueprint Archive (draft: 2,000 credits and 300 science):
its `starting_research`
reward has Basic and Advanced Blueprints bought from the start of every run of the timeline,
and its `research_discount` (0.8, category Blueprints) makes every Blueprints item bought in
an earlier run cost 20% less while it counts as completed ([research.md](research.md)).
Placeholder costs (Matt, 130, raised in 146; each at most three resources): Lunar Cartography 1,000
credits, 500 science and 1,000 regolith; Foundation Grant 4,000 credits, 1,000 science and 1,000
titanium, for 2 Solar Panels, 2 Regolith Excavators and 1 Smelter at each run's start;
Lunar Power Exchange (283, the Microwave Power Initiative's price) 2,000 credits, 300 science
and 1,000 titanium; AI Consciousness Act 2,000 credits, 1,000 circuits and 1,000 He-3;
Universal Research Archive (283: a real investment from timeline 3 on, not calibrated on
timeline 1; 295: slightly cheaper) 25,000 credits, 1,250 science and 1,250 circuits. Funded at the caps, a project takes the longest of its costs
over their caps, in days (or its own minimum, where it has a longer one). **Where they open.** The Projects panel, where a player sees them, opens
at Friends in High Places' start (quest 1.6; the silent `a_voice_projects` event, a `quest_active`
condition) with Conditional Logic and Lunar Cartography (each `project_enabled`). Act 1 has
those and the Telescope only (288). The first retirement, Act 1's end (the silent
`first_retirement` event, fired at Act 1's end, [events.md](events.md)), opens the panel with
Blueprint Archive, Foundation Grant and Conditional Logic; the rank-5 projects open from Act 2.

## Port notes

- Conflict: Microwave Receiver gate: see [economy.md](economy.md#port-notes).
- Changed: the first retirement enables Foundation Grant, and Friends in High Places' start
  the Projects panel (the Godot data had Market Awareness, a quest no longer in the line).
- Changed (246): Grid Recalibration is a research item ([research.md](research.md)); Market Cornering Analysis and Speculator Dossier are global,
  with their Godot costs and effects kept (Matt judges their strength later).
- Candidate: a `quest_active` gate holds while the quest is active or after it is
  completed (the Deep Space Telescope stays fundable after 1.7 completes).
- Candidate: a project's `command_boredom` values replace the commands' own boredom per
  execution rather than adding to it; the AI Consciousness Act's only entry is Introspect's
  (283; it replaced Cloud Compute's ×1.5).
