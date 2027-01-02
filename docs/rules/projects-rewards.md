# Projects: rewards

Part of the `projects` module ([projects.md](projects.md): scope, unlock, funding, completion);
split from it in 440. What each row gives: [projects-rows.md](projects-rows.md).

## Rewards

**Rewards** (`rewards` on the row, a list), live while the project has completed at
least once in its scope (`timeline`: every later run of the timeline), and only then: a project's effects never outlive its completion, so after a
timeline's end a global project is offered again and re-funding it brings them back. A repeatable row's numeric rewards stack per completion, adding (the
bonus-stacking ruling): `n` completions of a ×`v` multiplier give `1 + (v − 1) × n` (floored
at 0), and `n` times each starting building; the two Earth Tech amounts, `focus_add` and `produce_per_day` `n` times theirs; the others live once:

- `starting_buildings`: free bonus buildings at the start of every run, free extras (Matt,
  130): owned and running, so every building count (quest conditions, research shown at a
  count) includes them, but not counted in their price curve, outside the average price
  paid, and sold for no refund ([career.md](career.md), [buildings.md](buildings.md)). A
  scenario's completed projects grant them too.
- `modifier`: a modifier `key` multiplied by `value` ([Modifiers](README.md#modifiers)).
- `flag`: a flag held while live (not a career flag: a timeline's end takes it), read
  wherever a flag is (`flag_set` conditions, flag requirements), and `text`,
  what the card says it gives.
- `starting_research`: research items counted as bought at completion and from day 0 of
  every run while live ([research.md](research.md)).
- `earth_tech_per_day`: `amount` × completions a day to Earth Tech `track` while it is
  open, gap days too, not counted as made ([earth_tech.md](earth_tech.md); 248).
- `cores` (664): `amount` of Chorus Tech's cores this timeline, from a project done once in it ([chorus.md](chorus.md)).
- **Fixed rewards** (666, Matt): each is the amount its row gives, and nothing multiplies it: no talent, rank, pick, record or
  Theorem. None moves a record, and each card says it as one plain number (`projects::grant_fixed`).
  - `give_once`: `amount` of `resource` at the completion, added to the stock and counted as nothing made.
  - `earth_tech_once`: `amount` points of Earth Tech at the completion, `to` the `ticked` tracks, split evenly (every open one
    with none ticked), or `each_open` track, that much on each; not counted as made.
  - `fixed_credits_per_day`: `amount` credits each day of a run while complete, from the day after. They count as credits
    earned, so toward speculators and CIPHER, but not in the credit record or the career's best run; ATLAS's Land tax doesn't touch them.
- `weaken_cipher` (666): CIPHER holds `part`/`of` less, at once ([cipher.md](cipher.md)).
- `earth_research_per_day` (444): `amount` × completions a day more of Earth's own research in
  all, split evenly over the open tracks with passive growth: part of passive, so Focus
  redirects its share and it runs in the gaps ([earth_tech.md](earth_tech.md), *Passive*).
- `land_owned_add` (515): at each completion, `share` of the land owned that day
  (`economy::land_owned`: free plus built on), rounded down, as free land; nothing after (the
  Mining Charter's, beside its `land_gain_mult`; `projects::grant_land`).
- `focus_add` (448): `amount` × completions added to Focus's share, the whole at most 1
  ([earth_tech.md](earth_tech.md), *Focus*).
- `ship`: one warship of type `ship` joins the timeline's fleet at Earth at each
  completion (a repeatable row's every one, 299), not rebuilt if lost ([scouts.md](scouts.md); 248, AEGIS).
- `boredom_modifiers`: `command_boredom` replaces the named commands' flat boredom per
  execution ([commands.md](commands.md)).
- (283) `command_costs`: each execution of `command` also costs `costs` while completed,
  added before the command's factors ([commands.md](commands.md)); `sell_excess`: at the
  day's clamp, `resource` past its cap sells for `credits` each, before projects get any (613), paid as income (the credit
  factors as any credit, in the day's credit rate since 489, and counting toward the speculators' waves,
  [economy.md](economy.md)); what sold is no overflow.
- `research_discount`: research bought in an earlier run of this timeline (`career.researched`) costs `mult` of its
  price, only research of `category` (a research row's) when it names one, any when null
  ([research.md](research.md)).
- (486) `produce_per_day`: `amount` × completions of `resource` made each day of a run, after the
  buildings (so from the day after the completion, and none in a retirement's gap), under the
  project's name in the breakdown. **What a project makes a day takes every multiplier a building
  making that resource takes** (Matt, Dec 24): the building's `output_modifiers` and its category's
  overclock, the resource's own `output_modifiers`, ATLAS's Lunar fracking and Grid disruption, and
  what all production passes (the credit factors, the count Earth Tech's funnel reads); not a flat addition to a
  building's rate or a `building_scale`, which are that building's alone (`economy::as_produced`).
  The resource must be one buildings make, every maker with the same category and modifiers (a
  content check).
- (513) `replace_command`: while completed, `command`'s row costs `costs` and makes `produces`
  instead of its own (`projects::replaced_command`); a talent on the command
  applies as before. The card: "Replaces Buy Energy: 40 credits for 40 energy." (the Microwave Receiver), at what it
  would cost and give now.
- (271) `demand_mult`: `good`'s demand at launch × `value` ([shipments.md](shipments.md));
  `demand_nudge`: `amount` added to every good's demand level a day, up to 1 ([demand.md](demand.md));
  `starting_resources`: `resources` added at every run's start ([career.md](career.md)).
