# Projects: rewards

Part of the `projects` module ([projects.md](projects.md): scope, unlock, funding, completion);
split from it in 440. What each row gives: [projects-rows.md](projects-rows.md).

## Rewards

**Rewards** (`rewards` on the row, a list), live while the project has completed at
least once in its scope (`timeline`: every later run of the timeline), and only then: a project's effects never outlive its completion, so after a
timeline's end a global project is offered again and re-funding it brings them back. A repeatable row's numeric rewards stack per completion, adding (the
bonus-stacking ruling): `n` completions of a ×`v` multiplier give `1 + (v − 1) × n` (floored
at 0), and `n` times each starting building; the two Earth Tech amounts and `focus_add` `n` times theirs; the others live once:

- `starting_buildings`: free bonus buildings at the start of every run, free extras (Matt,
  130): owned and running, so every building count (quest conditions, research shown at a
  count) includes them, but not counted in their price curve, outside the average price
  paid, and sold for no refund ([career.md](career.md), [buildings.md](buildings.md)). A
  scenario's completed projects grant them too.
- `modifier`: a modifier `key` multiplied by `value` ([Modifiers](README.md#modifiers)).
- `flag`: a flag held while live (not a career flag: a timeline's end takes it), read
  wherever a flag is (`flag_set` conditions, flag requirements, `logic_if`), and `text`,
  what the card says it gives.
- `career_flag` (328): a career flag set at the project's first completion and kept for
  good, whatever the project's scope (the Fringe Institute's `program_variables`:
  [programs-variables.md](programs-variables.md)), and `text`, as `flag`'s.
- `starting_research`: research items counted as bought at completion and from day 0 of
  every run while live ([research.md](research.md)).
- `earth_tech_per_day`: `amount` × completions a day to Earth Tech `track` while it is
  open, gap days too, not counted as made ([earth_tech.md](earth_tech.md); 248).
- `earth_research_per_day` (444): `amount` × completions a day more of Earth's own research in
  all, split evenly over the open tracks with passive growth: part of passive, so Focus
  redirects its share and it runs in the gaps ([earth_tech.md](earth_tech.md), *Passive*).
- `focus_add` (448): `amount` × completions added to Focus's share, the whole at most 1
  ([earth_tech.md](earth_tech.md), *Focus*).
- `ship`: one warship of type `ship` joins the timeline's fleet at Earth at each
  completion (a repeatable row's every one, 299), not rebuilt if lost ([scouts.md](scouts.md); 248, AEGIS).
- `boredom_modifiers`: `command_boredom` replaces the named commands' flat boredom per
  execution ([commands.md](commands.md)).
- (283) `command_costs`: each execution of `command` also costs `costs` while completed,
  added before the command's factors ([commands.md](commands.md)); `sell_excess`: at the
  day's clamp, `resource` past its cap sells for `credits` each, paid as income (the credit
  factors and Attention as any credit, [economy.md](economy.md)); `keep_research`: each run
  starts owning every research the career bought this timeline (`career.researched`,
  [research.md](research.md)).
- `research_discount`: research bought in an earlier run of this timeline (`career.researched`) costs `mult` of its
  price, only research of `category` (a research row's) when it names one, any when null
  ([research.md](research.md)).
- (386) `career_research_discount`: research bought in any run of the career, any timeline
  (`saga.researched_before` too), costs `mult` of its price ([research.md](research.md)).
- (271) `demand_mult`: `good`'s demand at launch × `value` ([shipments.md](shipments.md));
  `demand_nudge`: `amount` added to every good's promote a day ([demand.md](demand.md));
  `starting_resources`: `resources` added at every run's start ([career.md](career.md)).
