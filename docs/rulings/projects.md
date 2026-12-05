# Rulings: projects, bonuses, retirement

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Split from [game.md](game.md) (133) when that part reached the docs size margin.

- **Project scopes (2026-11-21; 246).** A project's `scope` is `timeline` or `forever`
  (replacing `tier`; the player calls `timeline` ones **global projects**). **No run-only
  projects (Matt, 2026-12-04; 246):** every project lasts the timeline; Deep Core Survey
  and Grid Recalibration became research (costs bounded: usually science alone, sometimes
  science plus one, at most two, other resources), Market Cornering and Speculator Dossier
  global with their effects for now. **Faction projects (246):** reaching rank N in a
  timeline opens that faction's rank-N projects for the timeline; any run of it funds them
  at rank floor(N/2) or more; the card says the rank. *(default, 246)* The floor binds in
  the opening run too. A `forever` project's progress survives a timeline's end as well as its
  completions. A building gated on a project's reward follows that project's scope: it
  requires the project's completion, not a career flag that outlives it. Every repeatable
  project carries `max_completions` (not built: a repeatable row carries `repeat: {cost_growth}`
  and no completion cap), and its rewards stack per completion
  (2026-11-21, by *Bonus stacking*; replaces 046's apply-once default). A global project's
  effects live on its completion, never on a career flag or quest reward (2026-11-24): a
  timeline's end takes them, the project is offered again and re-funding brings them back.
  The Deep Space Telescope is rebuilt each timeline for a passive while completed
  (placeholder science and Nationalist ideology growth bonuses); what it revealed (the swarm,
  the calendar, what 1.6 opened) stays for the career, and completing it again replays no
  story. *Default (084):* the science bonus multiplies Research Lab output, not Buy Science. *Defaults (046):* a
  repeatable row keeps its rates across completions. **Funding cap (Matt, 2026-11-26):** a
  project takes at most a set amount of credits a day and of each other resource (global
  params, `projects` in `configs/baseline.json`, raisable by later unlocks), so a run's
  stockpile can't be dumped in on the last day; a row may still carry a deliberate minimum
  (`min_days`; none does since 177, when the Telescope's was dropped).
- **Resources per project (Matt, 2026-11-30; 177).** At most three resources per project,
  except act-ending capstones such as the Deep Space Telescope, which may take four or five.
- **The Deep Space Telescope, Act 1's capstone (Matt, 2026-11-30; 177).** Its costs are
  credits, titanium, circuits and science (structure, detectors, observing programs and
  analysis). The balance ruling still holds for Act 1 as a whole: from a fresh start, even a
  skilled player can't easily get through all of Act 1 in one run. *Act 1 is a three-run
  arc (Matt, 2026-11-30; 180), its pacing bar, replacing "finishable within the run 1.6
  opens in":* run 1 plays to a standard retirement and gets some good things; run 2 reaches
  ideology rank 5 (1.5) and retires; run 3 builds a great economy and completes the
  Telescope (1.6) from it. A fairly skilled player has no trouble finishing it by the end of
  run 3; an incredible one may do it in run 2. *Sizing (Matt, 2026-12-01; 191, replacing
  185's rule on the searched arc plans):* beatable on retirement 3 without boredom powers
  or Promote; a player who uses them can do even better. The player is the skilled tier
  with its boredom tool and Promote both off. Anchor: Matt's own play with neither makes
  about 8,000 credits by then, so the credits cost goes near that and the other three scale
  to what the tools-off player holds at that point, the capstone staying a real run-3
  project. Check: the tools-off player finishes it in run 3 on at least 7 of 8 fresh seeds
  an axis, never in run 1; where the anchor and the check conflict the goal wins and both
  are reported. *Matt (2026-12-01; 191-1):* they conflict (the
  tools-off player funds under a third of the anchor's credits in run 3), so each cost is
  90% of what run 3 funds of it on the least of the seeds whose run 2 reached rank 5, one
  cost for the three axes; he adjusts from play. Every cost may move up or down, and the sanity floor (below) is a
  check reported beside it, not a bound. *Matt (2026-12-02; 207), replacing 191-1's sized
  numbers:* 10,000 credits and 1,000 each of titanium, circuits and science. The sim's
  skilled player is assumed unreasonably good next to a human, and that is fine: sizes are
  picked with it in mind, not cut to it. These are Matt's numbers: no item changes them, or
  any other cost, to make a bar pass. One
  branch (Matt, same day): if the skilled player can't finish it reasonably easily in run 3
  at 1,000 (every axis in run 3 on 16 of 16 held-out seeds, its median day at most about a
  quarter later than its stored career's before the change), it is 10,000 credits and 500
  each, so players reach Act 2 without much grinding; those two sizes are the only ones. 207
  found it missed at 1,000: the game takes 500.
  The sim player stands in for a strong player with a well-built base, so where it falls
  short it is fixed (*Sim players are proxies*, [sim.md](sim.md)). Progress carries across
  runs within a timeline. No `min_days` (*default, 177*).
- **A sanity floor for content sized from sim output (Matt, 2026-11-30; 178).** For an act
  capstone, each cost is at least twice the largest cost of that resource among the act's
  other projects; an executor never takes a cost below it without Matt's word (for the
  Telescope he gave it, 180: the floor is reported beside its run-3 sizing, not a bound). Matt:
  "Today in Act 1 that means at least 8,000 credits, 2,000 titanium and 2,000 science;
  circuits at least twice the largest Act 1 circuit cost, or a clearly major amount if no
  other Act 1 project uses circuits." *Default (178), Matt to confirm:* an act's other
  projects are every non-capstone project a player can open in that act, the rank-5 ideology
  projects included (1.5 opens them), which puts science at 3,000 (Research Archive's 1,500)
  and circuits at 2,000 (AI Consciousness Act's 1,000).
- **Bonus stacking (2026-11-21).** Bonuses from one source add; separate
  sources multiply. Exponential stacking only for a few named exceptions (Paradigms, late
  techs, the catastrophic-success tech); repeatable projects are rare exceptions.
- **Starting buildings are free extras (Matt, 130).** A project's `starting_buildings`
  reward is owned and running (every building count includes it) but outside the price
  curve and the average price paid, and sells for no refund
  ([rules/projects.md](../rules/projects.md), *Rewards*).
- **Retirement gap (2026-11-21).** Retirement opens a gap (placeholder length) simulated
  day by day, unseen in Act 1, in which only slow systems run: ideology decays
  proportionally toward zero (one half-life for all three axes, placeholder
  `ideology.half_life_days`),
  adversary Attention by its daily fraction, each count falling to what the Attention holds. Retirement wipes buildings, resources, research, talent points (not
  built) and active programs; it keeps loadouts (which exist from the start and are always kept), bests
  and firsts, achievements, storyline progress, global projects, ideology and adversaries.
  Every retirement, in any act, simulates this same gap (2026-11-24): one parameter
  (`career.gap_days`), which from Act 2 on also moves the calendar; no year counter or
  calendar in Act 1. *(default, 232, overriding this for one case)* From the swarm's arrival
  a (forced) retirement has no gap ([battle.md](battle.md), *Battle at the arrival*).
- **The swarm's clock (2026-11-24; the calendar since 2026-12-02, [act2.md](act2.md)).** The
  calendar starts when 1.6's Deep Space Telescope completes; before that nothing counts toward
  the swarm, so a player who hasn't finished it never reaches a timeline's end. The discovery
  is career-long (2026-11-24, 086): from then on every timeline, super timelines too, runs its
  calendar and meets the swarm on its date whether or not the Telescope has been rebuilt (same
  cost, no cheaper rebuild); the rebuild gives only its passive. The arrival is a fixed date
  ([act2.md](act2.md), *Calendar*), replacing the countdown and its pushes. No per-timeline
  shortening or arrival floor (escalation is an Act 4 idea); the false victory's entanglement
  still shortens later timelines (Matt, question 085_1: the draft's intended escalation), and
  the other draft swarm mechanics stand. *Default (085):* a super timeline's
  `super_arrival_days` equals the old countdown's span (`arrival_days`, removed in 216).
