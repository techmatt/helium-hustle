# Rulings: projects and bonuses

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
  the opening run too. **No project is funded across timelines (Matt, Dec 29;
  558):** a timeline's end takes a `forever` project's unfinished progress and keeps its completions; its card
  warns of it, without a hover, until it is finished. What a project's `flag` reward opens follows that project's
  scope: the flag is live while the completion is, never a career flag that outlives it. A repeatable project has no completion cap (the Ships group's classes; the Science Institute
  Grant, Matt, 448; the Orbital Drydock, Matt, 550): its row carries `repeat: {cost_growth}`, and its rewards stack per completion
  (2026-11-21, by *Bonus stacking*; replaces 046's apply-once default). A global project's
  effects live on its completion, never on a career flag or quest reward (2026-11-24): a
  timeline's end takes them, the project is offered again and re-funding brings them back.
  The Deep Space Telescope is rebuilt each timeline for a passive while completed
  (placeholder science bonus, and since 325 Earth's Alert level rising a day,
  [scouts.md](scouts.md), *Alert level*); what it revealed (the swarm,
  the calendar, what its quest opened) stays for the career, and completing it again replays no
  story. Its science bonus multiplies all the science made (499, *Made, never bought* below). *Defaults (046):* a
  repeatable row keeps its rates across completions (but a `fund ... up to N` line's, Matt, 466). **Funding cap (Matt, 2026-11-26):** a
  project takes at most a set amount of credits a day and of each other resource (global
  params, `projects` in `configs/baseline.json`; Matt, Dec 26, 499: another resource's is a third of the
  credits', and War Footing's +50% raises both; 550: a ship or an Orbital Drydock copy its price ÷ `fund_days`, and a rate left at Max follows it), so a run's
  stockpile can't be dumped in on the last day.
- **A funded cost line (Matt, Dec 19; 409).** A cost line paid in full shows a plain green
  "✓ Funded" in place of its rate and −/+/Max buttons, draws nothing, and excess skips it; its
  set rate is kept, so a repeatable project's next completion fills at it without re-funding.
  A `fund` line or Max on a full line still stores the rate. "Not every cost is funded" counts
  only lines still filling.
- **Resources per project (Matt, 2026-11-30; 177).** At most three resources per project,
  except act-ending capstones such as the Deep Space Telescope, which may take four or five, and two more by name (Matt, Dec 27; 521): Artificial Cognition
  and AEGIS, at four each (the Dreadnought asks for two since 542).
  *Matt, 2026-12-08 (300):* energy doesn't count toward the three.
- **Power as a price (Matt, 2026-12-08; 300).** Making more power than you use is worth
  something to projects. A project may take up to 50 energy a day (`energy_per_day`; AEGIS more, in step with its credits, 550; the credit and other limits unchanged), and energy works like any other
  project resource: set rates, `fund <project> max`, and excess sending (the limit covers
  set rates and excess together). **A completed Power Export Treaty sells over-cap energy before projects get
  any** (Matt, Dec 30; 613, reversing 299's default); before it, overflow may pay for the Treaty itself. **The Laser Uplink and the
  Foundation Grant cost 8,000 energy (Matt, Dec 30; 613).** *Why both:* overflow paid the Uplink's price unasked; an energy
  cost should be something the player sets out to pay. He gave the Treaty an energy
  cost for half its titanium, and the Laser Uplink and the Broadcast Tower one for all of theirs,
  the Swarm Jammer one for its Helium-3; AEGIS's was added.
- **Funding a project is never easy or automatic (Matt, Dec 27; 537).** Each is a clear, interesting
  tradeoff, sometimes worth it and sometimes not, and funding them all is out of reach until very late,
  very successful Act 2 timelines. Lunar Cartography too, in Act 1 as well: something a player obviously
  always gets is bad design (the two starters excepted, below). Most energy costs are meant to be 4,000 to 8,000: 16 spare energy a day is a
  real cost to a base that uses its power well.
- **Projects use the resources they ignored (Matt, Dec 23; 462).** Science had become most
  projects' default second cost; six rows took energy, propellant, Helium-3 or ice in its place, or
  in circuits' or titanium's. Matt sets project costs (the rows:
  [rules/costs.md](../rules/costs.md), *Projects*); no item tunes them from sim reads.
- **Buy Energy and the Microwave Receiver (Matt, Dec 26; 513).** Earth Grid Expansion, Aerospace's row 2, opens Buy
  Energy (30 credits for 20 energy; Matt, Dec 27; 521) and offers the Microwave Receiver project (20,000
  credits, 2,000 titanium, 1,000 circuits, for the timeline), which replaces it with 40 for 40. The card says
  so: "Replaces Buy Energy: 40 credits for 40 energy." The Cortex's Energy talent applies to both. *Why
  these numbers (521):* a processor buying energy all day should be worth a few Solar Panels, not double a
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
  Introspect's talent and the Cortex's daily science, and never on Buy Science. Buy Energy's
  talent is its own term and stays. *Defaults (499):* Scout Study's science is made
  too; Epiphany, on all production, follows the same rule on science.
- **Bonus stacking (2026-11-21).** Bonuses from one source add; separate
  sources multiply. Exponential stacking only for a few named exceptions (Paradigms, late
  techs); repeatable projects are rare exceptions.
- **Starting buildings are free extras (Matt, 130).** A project's `starting_buildings`
  reward is owned and running (every building count includes it) but outside the price
  curve and the average price paid, and sells for no refund
  ([rules/projects-rewards.md](../rules/projects-rewards.md), *Rewards*).
- **Foundation Grant starts the base (Matt, Dec 18; 401; Dec 28; 538).** A "get the base started" purchase
  worth the investment: its starting buildings are 2 Solar Panels (3 before 538), 2 Excavators, a Smelter
  and a Launch Pad. It is a starter (next line). Beside its credits it takes
  3,000 Regolith, 8,000 energy (above) and 500 titanium, not 1,000, which stopped a casual player. **Its free panels keep a run's first day energy
  positive with everything it gives running:** 2 leave +8 a day, 1 would leave +1 (+5 and -1 before a panel made 7; Matt keeps 2, 544). A change to those buildings' upkeep
  or output rechecks this (the test `foundation_grant_starts_the_base`). Its text (Matt, Dec 23; 474): the trust is for newcomers to the Moon in
  general, not a gift to the player's next self.
- **The two starters are fine for everyone to always take, and priced to come early (Matt, Dec 28; 538-540).** The
  Foundation Grant and the Blueprint Archive, and no other project. The Grant makes the game much more playable, and
  the game may be balanced around players having it early. Each costs 6,000 credits: a high price there mostly
  delays the game. The hard tradeoffs belong in the later, dearer projects.
- **Lunar Cartography is cheap on purpose (Matt, Dec 28; 538),** with the Regolith doing most of the work: land
  20% cheaper, and Excavators make 15% more Regolith, on what they dig and never on Regolith bought.
- **Projects left as they were on purpose (Matt, Dec 28; 538):** the late Earth Tech rows' (Fusion Accord,
  Broadcast Tower, Mining Charter, Swarm Jammer), for now.
- **Player-built ships (Matt, Dec 8; 299).** One repeatable project per colored ship in a
  collapsible Ships group: a flat price (no growth), each completion one ship of that class in
  the timeline's fleet; every light ship from timeline 2 on, a heavy once Earth can build it, no Picket (Matt, 542). Built on the
  Moon, no building needed, apart from Shipyard output. The group opens on timeline
  2's first day and stays open for good (Matt, Dec 30; 602; was at Busy Skies' start), whatever quest is open. One card tells it; until then
  nothing points at a ship the player can't build. Progress, counts and ships
  are the timeline's. AEGIS moves into it, still once a timeline and the
  dearest project. **Prices (Matt, Dec 28; 542, message #19889):** a light is 40,500 credits plus one
  good worth today's Tender's titanium: 4,500 titanium, 1,800 circuits or 6,750 propellant for Industry,
  Aerospace and Society, before `ship_price_mult` (1.5, so 60,750 credits a light; Matt, Dec 30; 608, [battle.md](battle.md)); a heavy three times that. *(defaults, 299)* AEGIS needs both the open group and its Earth Tech row;
  how long a ship takes at its cap (550: the cap rises with the price, so about two years for a light, as before): [rules/projects-ships.md](../rules/projects-ships.md).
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
  A completed Power Export Treaty's energy never reaches them (613, *Power as a price*).
- **The retirement gap and the swarm's clock:** [retirement.md](retirement.md) (split in 538).
