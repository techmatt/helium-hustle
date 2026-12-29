# Rulings: the retirement gap and the swarm's clock

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Split from [projects.md](projects.md) (538) when that part reached the docs size margin.

- **Retirement gap (2026-11-21).** Retirement opens a gap (placeholder length) simulated
  day by day, unseen at Act 1's end (no calendar yet), in which only slow systems run: ideology decays
  proportionally toward zero (one half-life for all three axes, placeholder
  `ideology.half_life_days`) and ATLAS's cycle goes on. Retirement wipes buildings, resources, research
  and the markets with their speculators (Matt, Dec 23; 483); it keeps the program tabs as they are (Matt, Dec 28; 549,
  [programs-tabs.md](programs-tabs.md)), loadouts (which exist from the start and are always kept), bests
  and firsts, achievements, storyline progress, global projects, ideology and ATLAS.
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
