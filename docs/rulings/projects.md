# Rulings: projects, bonuses, retirement

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Split from [game.md](game.md) (133) when that part reached the docs size margin.

- **Project scopes (2026-11-21; 246).** A project's `scope` is `timeline` or `forever`
  (replacing `tier`; the player calls `timeline` ones **global projects**). **No run-only
  projects (Matt, 2026-12-04; 246):** every project lasts the timeline; Deep Core Survey
  (gone since 289) and Grid Recalibration became research (costs bounded: usually science alone, sometimes
  science plus one, at most two, other resources), Market Cornering and Speculator Dossier
  global with their effects for now. **Faction projects (246):** reaching rank N in a
  timeline opens that faction's rank-N projects for the timeline; any run of it funds them
  at rank floor(N/2) or more; the card says the rank. *(default, 246)* The floor binds in
  the opening run too. A `forever` project's progress survives a timeline's end as well as its
  completions. What a project's `flag` reward opens follows that project's
  scope: the flag is live while the completion is, never a career flag that outlives it. A repeatable project has no completion cap (the Ships group's classes; the Science Institute
  Grant, Matt, 448): its row carries `repeat: {cost_growth}`, and its rewards stack per completion
  (2026-11-21, by *Bonus stacking*; replaces 046's apply-once default). A global project's
  effects live on its completion, never on a career flag or quest reward (2026-11-24): a
  timeline's end takes them, the project is offered again and re-funding brings them back.
  The Deep Space Telescope is rebuilt each timeline for a passive while completed
  (placeholder science bonus, and since 325 Earth's Alert level rising a day,
  [scouts.md](scouts.md), *Alert level*); what it revealed (the swarm,
  the calendar, what 1.7 opened) stays for the career, and completing it again replays no
  story. Its science bonus multiplies all the science made (499, *Made, never bought* below). *Defaults (046):* a
  repeatable row keeps its rates across completions (but a `fund ... up to N` line's, Matt, 466). **Funding cap (Matt, 2026-11-26):** a
  project takes at most a set amount of credits a day and of each other resource (global
  params, `projects` in `configs/baseline.json`; Matt, Dec 26, 499: another resource's is a third of the
  credits', and War Footing's +50% raises both), so a run's
  stockpile can't be dumped in on the last day.
- **A funded cost line (Matt, Dec 19; 409).** A cost line paid in full shows a plain green
  "✓ Funded" in place of its rate and −/+/Max buttons, draws nothing, and excess skips it; its
  set rate is kept, so a repeatable project's next completion fills at it without re-funding.
  A `fund` line or Max on a full line still stores the rate. "Not every cost is funded" counts
  only lines still filling.
- **Resources per project (Matt, 2026-11-30; 177).** At most three resources per project,
  except act-ending capstones such as the Deep Space Telescope, which may take four or five, and three more by name (Matt, Dec 27; 521): Artificial Cognition, the
  Dreadnought and AEGIS, at four each.
  *Matt, 2026-12-08 (300):* energy doesn't count toward the three.
- **Power as a price (Matt, 2026-12-08; 300).** Making more power than you use is worth
  something to projects. A project may take up to 50 energy a day (`energy_per_day`; the credit and other limits unchanged), and energy works like any other
  project resource: set rates, `fund <project> max`, and excess sending (the 50 a day covers
  set rates and excess together). Over-cap energy goes to projects first; the Power Export
  Treaty sells what is left (299's default, agreed). He gave the Power Export Treaty an energy
  cost for half its titanium, and the Laser Uplink and the Broadcast Tower one for all of theirs,
  the Swarm Jammer one for its Helium-3; AEGIS's was added.
- **Funding a project is never easy or automatic (Matt, Dec 27; 537).** Each is a clear, interesting
  tradeoff, sometimes worth it and sometimes not, and funding them all is out of reach until very late,
  very successful Act 2 timelines. Lunar Cartography too, in Act 1 as well: something a player obviously
  always gets is bad design. Most energy costs are meant to be 4,000 to 8,000: 16 spare energy a day is a
  real cost to a base that uses its power well.
- **Projects use the resources they ignored (Matt, Dec 23; 462).** Science had become most
  projects' default second cost; six rows took energy, propellant, Helium-3 or ice in its place, or
  in circuits' or titanium's. Matt sets project costs (the rows:
  [rules/costs.md](../rules/costs.md), *Projects*); no item tunes them from sim reads.
- **Buy Power and the Microwave Receiver (Matt, Dec 26; 513).** Earth Grid Expansion, Aerospace's row 2, opens Buy
  Power (30 credits for 20 energy; Matt, Dec 27; 521) and offers the Microwave Receiver project (20,000
  credits, 2,000 titanium, 1,000 circuits, for the timeline), which replaces it with 40 for 40. The card says
  so: "Replaces Buy Power: 40 credits for 40 energy." The Cortex's Energy talent applies to both. *Why
  these numbers (521):* a processor buying power all day should be worth a few Solar Panels, not double a
  mid Act 2 base's energy the day it opens. **No scaling with earlier runs' peak energy (Matt, Dec 27; 521):** it came
  from the old build, made the price depend on an earlier run, and sold a new run far more energy than
  it can store. Peak energy stays a figure on the Retirement and Stats pages.
- **The Deep Space Telescope, Act 1's capstone (Matt, 2026-11-30; 177).** Its costs are
  credits, titanium, circuits and science (structure, detectors, observing programs and
  analysis). **Act 1 is one run (Matt, 2026-12-07; 288, replacing the three-run arc of 180,
  its "not in one run" bar and its run-3 sizing checks; [act1.md](act1.md)):** the
  Telescope's quest completing ends the run at once and Act 2 starts on a fresh base.
  **Its cost** (Matt, Dec 10; 324; its credits doubled in every act, Dec 26; 514) is one for the three axes; Matt adjusts it from play. No item changes it, or any other cost, to make a bar pass. The sim
  player stands in for a strong player with a well-built base, so where it falls short it
  is fixed (*Sim players are proxies*, [sim.md](sim.md)). In a later timeline's rebuild,
  progress carries across its runs.
- **A sanity floor for content sized from sim output (Matt, 2026-11-30; 178).** For an act
  capstone, each cost is at least twice the largest cost of that resource among the act's
  other projects; an executor never takes a cost below it without Matt's word (for the
  Telescope he gave it, 180: the floor is reported beside its cost, not a bound). Matt:
  "Today in Act 1 that means at least 8,000 credits, 2,000 titanium and 2,000 science;
  circuits at least twice the largest Act 1 circuit cost, or a clearly major amount if no
  other Act 1 project uses circuits." *Default (178), Matt to confirm:* an act's other
  projects are every non-capstone project a player can open in that act, the rank-5 ideology
  projects included when the act opens them (since 288 they, Blueprint Archive and
  Foundation Grant open only from Act 2, so Act 1's is Lunar Cartography).
- **What a project makes a day is production (Matt, Dec 24; 486; general).** A resource a project
  produces each day gets every production modifier that a building producing that resource gets,
  multipliers and percentage bonuses alike, wherever they come from; no project is a special case
  (`produce_per_day`: [rules/projects-rewards.md](../rules/projects-rewards.md)). *Default (486):* it covers
  resources the base makes; projects' Earth Tech and Earth-research grants keep their own rules,
  and a flat addition to one building's rate stays that building's.
- **Made, never bought (Matt, Dec 26; 499; standing).** A production or output bonus applies to
  everything the player **makes**; a **Buy** command gives exactly its amount, whatever the bonuses.
  So every "Science gain" bonus is on all the science made, from Research Labs, projects, Theorize,
  Introspect's talent and the Cortex's daily science, and never on Buy Science. Buy Power's
  talent is its own term and stays. *Defaults (499):* Scout Study's science is made
  too; Epiphany, on all production, follows the same rule on science.
- **Bonus stacking (2026-11-21).** Bonuses from one source add; separate
  sources multiply. Exponential stacking only for a few named exceptions (Paradigms, late
  techs, the catastrophic-success tech); repeatable projects are rare exceptions.
- **Starting buildings are free extras (Matt, 130).** A project's `starting_buildings`
  reward is owned and running (every building count includes it) but outside the price
  curve and the average price paid, and sells for no refund
  ([rules/projects-rewards.md](../rules/projects-rewards.md), *Rewards*).
- **Foundation Grant starts the base (Matt, Dec 18; 401).** A "get the base started" purchase
  worth the investment: its starting buildings are 3 Solar Panels, 2 Excavators, a Smelter
  and a Launch Pad. Its text (Matt, Dec 23; 474): the trust is for newcomers to the Moon in
  general, not a gift to the player's next self.
- **Player-built ships (Matt, Dec 8; 299).** One repeatable project per warship class in a
  collapsible Ships group: a flat price (no growth), each completion one ship of that class in
  the timeline's fleet, offered while Earth can build the class this timeline. Built on the
  Moon, no building needed, apart from Shipyard output. The group opens when Earth's Armada
  starts and stays open for good (every later timeline from day 0); progress, counts and ships
  are the timeline's. AEGIS moves into it, still once a timeline and the
  dearest project. Costs are placeholders, about proportional to strength: a strong run
  builds about one (Matt, 2026-12-08; 300: 299's generalist built about three a run, so the
  eight classes cost three times 299's, the Carrier and Dreadnought twice, AEGIS unchanged;
  one common factor at most if a fresh read is clearly off one a run, the win timeline
  reported, not tuned to). *(defaults, 299)* AEGIS needs both Armada's start and its Earth Tech row;
  funding caps unchanged (how long a ship takes at them: [rules/projects-ships.md](../rules/projects-ships.md)).
- **Projects share a short resource evenly (Matt, Dec 26; 504).** When the stock can't cover what
  the funded projects ask for in a day, every one gets the same percentage of its rate, at most what it owes (516),
  ships included, each resource on its own; the rates set the priorities and no project comes before
  another. It replaced draining in the content file's order, a hidden mechanic: the actual rate's
  hover now says why it is short and by how much. Excess production is shared by the same percentage too, funded projects before the rest (next). A sim player that
  wants one project first funds that one alone. *Default (504):* a rounding remainder never leaves a line
  one step short of paid, and goes by project id otherwise.
- **Excess production funds projects (Matt, Dec 8; 299).** One global checkbox, "Send excess
  production to projects", on by default and kept through retirements and falls. What the cap
  would cut goes to the projects the player is funding first (a rate set on any cost), and only what
  they can't take that day to the other open ones, ships included; each group shares it by the same
  percentage of the most each may still take that day, up to what it owes (516) (Matt, Dec 26; 506, overruling 504's default of one group);
  never below the cap; the daily limit covers set rates and excess together; credits and
  science (no cap) only by set rates. The card shows it and counts it in "Done in N days".
  *(default, 299)* Projects take the excess before the Power Export Treaty sells it.
- **Retirement gap (2026-11-21).** Retirement opens a gap (placeholder length) simulated
  day by day, unseen at Act 1's end (no calendar yet), in which only slow systems run: ideology decays
  proportionally toward zero (one half-life for all three axes, placeholder
  `ideology.half_life_days`) and ATLAS's cycle goes on. Retirement wipes buildings, resources, research,
  active programs and the markets with their speculators (Matt, Dec 23; 483); it keeps loadouts (which exist from the start and are always kept), bests
  and firsts, achievements, storyline progress, global projects, ideology and ATLAS.
  Every retirement, in any act, simulates this same gap (2026-11-24): one parameter
  (`career.gap_days`), which from Act 2 on also moves the calendar; no year counter or
  calendar in Act 1. *(default, 232, overriding this for one case)* From the swarm's arrival
  a (forced) retirement has no gap ([battle.md](battle.md), *Battle at the arrival*).
- **The swarm's clock (2026-11-24; the calendar since 2026-12-02, [act2.md](act2.md)).** The
  calendar starts when 1.7's Deep Space Telescope completes; before that nothing counts toward
  the swarm, so a player who hasn't finished it never reaches a timeline's end. The discovery
  is career-long (2026-11-24, 086): from then on every timeline, super timelines too, runs its
  calendar and meets the swarm on its date whether or not the Telescope has been rebuilt (same
  cost, no cheaper rebuild); the rebuild gives only its passive (its Alert included, 325). The arrival is a fixed date
  ([act2.md](act2.md), *Calendar*), replacing the countdown and its pushes. No per-timeline
  shortening or arrival floor (escalation is an Act 4 idea); the false victory's entanglement
  still shortens later timelines (Matt, question 085_1: the draft's intended escalation), and
  the other draft swarm mechanics stand. *Default (085):* a super timeline's
  `super_arrival_days` equals the old countdown's span (`arrival_days`, removed in 216).
