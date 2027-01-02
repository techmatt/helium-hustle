# Rulings: the retirement gap, the swarm's clock and the Retirement page

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Split from [projects.md](projects.md) (538) when that part reached the docs size margin.

- **Retirement gap (2026-11-21).** Retirement opens a gap (8 years: [act2.md](act2.md), *Calendar*) simulated
  day by day, unseen at Act 1's end (no calendar yet, and ideology back at 0: [act1.md](act1.md), 635), in which only slow systems run: ideology decays
  proportionally toward zero (one half-life for all three axes, placeholder
  `ideology.half_life_days`), ATLAS's cycle goes on, Earth's own research grows its tracks, and the scouts, the alert level and Earth's shipyards run by the calendar ([../rules/career.md](../rules/career.md)). Retirement wipes buildings, resources, research
  and the markets with their speculators (Matt, Dec 23; 483); it keeps the program tabs as they are (Matt, Dec 28; 549,
  [programs-tabs.md](programs-tabs.md)), loadouts (which exist from the start and are always kept), bests
  and firsts, achievements, storyline progress, global projects, ideology, ATLAS, Insight and the Cortex, Earth Tech, and Earth's fleet and alert level.
  Every retirement, in any act, simulates this same gap (2026-11-24): one parameter
  (`career.gap_days`), which from Act 2 on also moves the calendar; no year counter or
  calendar in Act 1. *(default, 232, overriding this for one case)* From the swarm's arrival
  a (forced) retirement has no gap ([battle.md](battle.md), *Battle at the arrival*).
- **A softer fade, and small leftovers go to 0 (Matt, Dec 28; 548).** Over a whole gap a run ending at
  rank 5 carries about half of rank 1's score; rank 10 carrying somewhat above rank 2 is accepted. One
  proportional fade, never one that varies with rank; Friends Everywhere and the Cortex's slower-decay talent keep
  their numbers. A carried score under 5 becomes 0, judged after the fade as the new run starts, at
  every run start; ranks held during the gap are unaffected. Epiphany's fade and demand's drift have no cutoff.
- **The swarm's clock (2026-11-24; the calendar since 2026-12-02, [act2.md](act2.md)).** The
  calendar starts when the Deep Space Telescope completes; before that nothing counts toward
  the swarm, so a player who hasn't finished it never reaches a timeline's end. The discovery
  is career-long (2026-11-24, 086): from then on every timeline runs its
  calendar and meets the swarm on its date whether or not the Telescope has been rebuilt (same
  cost, no cheaper rebuild); the rebuild gives only its passive (its Alert included, 325). The arrival is a fixed date
  ([act2.md](act2.md), *Calendar*), replacing the countdown and its pushes. No per-timeline
  shortening or arrival floor.

## The Retirement page

Moved from [ui-cards.md](ui-cards.md) (644). The boredom forecast's own rulings: [boredom.md](boredom.md).

- **The page says what retiring now would bring (Matt, Dec 31; 650),** from the engine's own retirement played on a copy,
  never a second formula. *Between runs:* the year you come back and how long you are away (the run summary gives the same time in the same words; Matt, 651), what each of Earth's tracks gains
  by then and the upgrades it reaches. *Next run bonuses:* for the Selene stipend and the longest run, what this run has so far
  against what would raise the bonus; once past it, the bonus as it is and as it becomes. A run can beat the best and raise nothing (the
  stipend's least, an idle run's length). Nothing about ATLAS or the scouts there: not retirement-interesting. *Default:* with no gap the
  card says you are back at once.
- **What carries over lists only what a player may wonder about (Matt, Dec 31; 650):** program tabs, research kept for good,
  Earth Tech progress, ideology, ATLAS, CIPHER while he has noticed you (666), and the alert level with the swarm's intel, each once the player has it (Matt, 429, 458). Quests,
  achievements, global projects, career bests, saved programs, variables and the Cortex carry over too, unlisted.
- **The Retirement panel lists what the next base starts with (Matt, Dec 24; 489),** "Your next base
  will start with…": every resource, building, research, score and program, each part by its source.
  Each building, research and the startup program hovers to its own card (Matt, Dec 27; 535).
- **The Retirement page's layout (Matt, Dec 26; 514).** Everything sits beside what it names, and
  the cards fill their row (Matt, Dec 27; 535). Top down: a banner (the old base going dark, one muted picture
  in both themes) holding the header, the Retire button and its two-step confirm; This run as one strip of tiles
  (icon, big number, label under it); from the Retirement card on, the boredom forecast (Matt, Dec 31; 643: a headline, its chart
  two thirds, the day's sources and growth's next step one third, under the chart when narrow); "Your next base will start with…" as three cards, Stockpile, Buildings (the
  game's own pictures) and Mind (scores, startup program, research), two then one as the page narrows, a source in small gray under
  its name and several on one line, each with its amount; the rest as cards in a row, What carries over in two columns. A card with
  nothing to list isn't drawn. *Defaults (514):* the three next-base cards fold together, under their heading, every other section alone;
  the years between the runs are a card of their own, "Between runs"; each card's faded picture sits in its
  bottom right corner, behind the text.
